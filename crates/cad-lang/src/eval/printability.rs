//! `printability(part, nozzle=0.4, max_overhang=45, bed=[x, y, z], up=[0, 0, 1])`: the
//! 3D-print check of a part, and `expect(report, support_area=...)` on it.
//!
//! The part is turned so that `up` is +z (the print frame); the bed is the plane at its
//! lowest z. A surface point with outward normal n overhangs by α = asin(−n·z) from
//! vertical and needs support when α > max_overhang. Planar faces are measured exactly;
//! curved faces through a fine mesh per face, clipped at the limit angle.

use std::rc::Rc;

use cad_core::observe::{fixed, num};
use cad_kernel::{BBox, Concavity, DistPart, GeomKind, Kernel, KernelError, Mesh, SubShape};

use super::checks::{tolerance, Bare};
use super::{err, kernel_err, suggest, Args, Ev, Value};
use crate::{
    BedFit, BestOrientation, Check, LangError, OrientationCandidate, Overhang, Pos, Printability,
    SmallFeature, ThinWall,
};

/// Angle slack in degrees: a face exactly at the limit passes.
const DEG_EPS: f64 = 1e-6;
/// A planar face with −n·z above this faces straight down.
const FLAT_DOWN: f64 = 1.0 - 1e-9;
/// Mesh deflection relative to the part's bbox diagonal.
const MESH_REL: f64 = 2e-4;
/// Pieces per edge of a mesh triangle on a sphere, cylinder or cone (`mesh_overhang`).
const SPLIT: usize = 4;
/// Most overhang, wall and small-feature lines in the report; the rest are counted.
const MAX_LINES: usize = 5;

/// Keywords of `expect` on a printability report.
const KEYS: &[&str] = &[
    "support_area",
    "overhang_area",
    "bridge_area",
    "thin_walls",
    "small_holes",
    "small_pins",
    "fits_bed",
    "tol",
];

const USAGE: &str = "Usage: `printability(part, nozzle=0.4, max_overhang=45, bed=[220, 220, \
                     250], up=[0, 0, 1])`; nozzle and bed in mm, max_overhang in degrees from \
                     vertical (0 < angle < 90).";

const ORIENT_USAGE: &str = "Usage: `best_orientation(part, nozzle=0.4, max_overhang=45, bed=[220, \
                            220, 250])` gives the `up` direction for `printability(part, \
                            up=...)`.";

const EXPECT_USAGE: &str = "Usage: `expect(printability(part, ...), support_area=0, \
                            overhang_area=A, bridge_area=A, thin_walls=0, small_holes=0, \
                            small_pins=0, fits_bed=true, tol=0.001)`.";

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

fn scaled(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// The angle from vertical in degrees of a surface with downward component `c` = −n·z.
fn angle(c: f64) -> f64 {
    c.clamp(-1.0, 1.0).asin().to_degrees()
}

/// "x 0..10 y 0..20 z=30", with 6 significant digits of the box size.
fn location(b: &BBox) -> String {
    let scale = (0..3).fold(0.0_f64, |m, i| {
        m.max(b.max[i] - b.min[i])
            .max(b.min[i].abs())
            .max(b.max[i].abs())
    });
    ["x", "y", "z"]
        .iter()
        .enumerate()
        .map(|(i, axis)| {
            let (lo, hi) = (fixed(b.min[i], scale), fixed(b.max[i], scale));
            if lo == hi {
                format!("{axis}={lo}")
            } else {
                format!("{axis} {lo}..{hi}")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn union_box(a: &BBox, b: &BBox) -> BBox {
    BBox {
        min: [0, 1, 2].map(|i| a.min[i].min(b.min[i])),
        max: [0, 1, 2].map(|i| a.max[i].max(b.max[i])),
    }
}

/// A cylinder face's axis and radius.
#[derive(Clone, Copy)]
struct Cyl {
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
}

impl Cyl {
    fn of(f: &SubShape) -> Option<Cyl> {
        (f.kind == GeomKind::Cylinder).then_some(())?;
        Some(Cyl {
            origin: f.origin?,
            axis: f.axis?,
            radius: f.radius?,
        })
    }

    /// Both axes are the same line.
    fn coaxial(&self, other: &Cyl) -> bool {
        let v = sub(other.origin, self.origin);
        dot(self.axis, other.axis).abs() > 1.0 - 1e-9
            && norm(sub(v, scaled(self.axis, dot(v, self.axis)))) <= 1e-6 * self.radius.max(1.0)
    }
}

/// The surface of a curved face, as far as its normal can be computed exactly.
#[derive(Clone, Copy)]
enum Surf {
    Sphere {
        centre: [f64; 3],
        radius: f64,
    },
    /// Cylinder (`slope` 0) or cone: the radius is `r0` at `origin` and grows by `slope`
    /// per unit along `axis`.
    Axial {
        origin: [f64; 3],
        axis: [f64; 3],
        slope: f64,
        r0: f64,
    },
    Other,
}

/// The surface of the face `f` with the mesh `m` (radii and a cone's slope are fitted to
/// the mesh points, which lie on the surface).
fn surf(f: &SubShape, m: &Mesh) -> Surf {
    let (Some(origin), axis) = (f.origin, f.axis) else {
        return Surf::Other;
    };
    let n = m.positions.len() as f64;
    if n < 1.0 {
        return Surf::Other;
    }
    match (f.kind, axis) {
        (GeomKind::Sphere, _) => Surf::Sphere {
            centre: origin,
            radius: m
                .positions
                .iter()
                .map(|p| norm(sub(*p, origin)))
                .sum::<f64>()
                / n,
        },
        (GeomKind::Cylinder, Some(axis)) => Surf::Axial {
            origin,
            axis,
            slope: 0.0,
            r0: m
                .positions
                .iter()
                .map(|p| {
                    let v = sub(*p, origin);
                    norm(sub(v, scaled(axis, dot(v, axis))))
                })
                .sum::<f64>()
                / n,
        },
        (GeomKind::Cone, Some(axis)) => {
            // Least squares of the radius ρ against the axial position h: ρ = ρ0 + slope·h.
            let n = m.positions.len() as f64;
            let (mut sh, mut sr, mut shh, mut shr) = (0.0, 0.0, 0.0, 0.0);
            for p in &m.positions {
                let v = sub(*p, origin);
                let h = dot(v, axis);
                let r = norm(sub(v, scaled(axis, h)));
                sh += h;
                sr += r;
                shh += h * h;
                shr += h * r;
            }
            let den = n * shh - sh * sh;
            if n < 2.0 || den.abs() < 1e-12 {
                return Surf::Other;
            }
            let slope = (n * shr - sh * sr) / den;
            Surf::Axial {
                origin,
                axis,
                slope,
                r0: (sr - slope * sh) / n,
            }
        }
        _ => Surf::Other,
    }
}

/// `p` moved onto the surface `s` (radially from the centre or the axis); other surfaces
/// and points on the axis stay.
fn onto(s: Surf, p: [f64; 3]) -> [f64; 3] {
    match s {
        Surf::Sphere { centre, radius } => {
            let v = sub(p, centre);
            let l = norm(v);
            if l <= 1e-12 {
                return p;
            }
            [0, 1, 2].map(|i| centre[i] + v[i] * radius / l)
        }
        Surf::Axial {
            origin,
            axis,
            slope,
            r0,
        } => {
            let v = sub(p, origin);
            let h = dot(v, axis);
            let rad = sub(v, scaled(axis, h));
            let l = norm(rad);
            let r = r0 + slope * h;
            if l <= 1e-12 || r <= 0.0 {
                return p;
            }
            [0, 1, 2].map(|i| origin[i] + axis[i] * h + rad[i] * r / l)
        }
        Surf::Other => p,
    }
}

/// The outward normal of `s` at the surface point `p` (its radial direction taken at `near`
/// when `p` is on the axis, e.g. a cone tip), or `None` for other surfaces. `sign` is +1
/// when the face bulges out (a ball, a pin), −1 for a cavity.
fn exact_normal(s: Surf, p: [f64; 3], near: [f64; 3], sign: f64) -> Option<[f64; 3]> {
    let r = match s {
        Surf::Sphere { centre, .. } => sub(p, centre),
        Surf::Axial {
            origin,
            axis,
            slope,
            ..
        } => {
            let radial = |q: [f64; 3]| {
                let v = sub(q, origin);
                sub(v, scaled(axis, dot(v, axis)))
            };
            let mut r = radial(p);
            if norm(r) <= 1e-9 {
                r = radial(near);
            }
            let l = norm(r);
            if l <= 1e-12 {
                return None;
            }
            sub(scaled(r, 1.0 / l), scaled(axis, slope))
        }
        Surf::Other => return None,
    };
    let l = norm(r);
    (l > 1e-12).then(|| scaled(r, sign / l))
}

/// +1 when the mesh normals of a sphere, cylinder or cone face point away from its centre
/// or axis (the face bulges out), −1 when they point to it (a hole or cavity).
fn bulge(s: Surf, m: &Mesh) -> f64 {
    let mut sum = 0.0;
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.positions[i as usize]);
        let w = cross(sub(b, a), sub(c, a));
        let centre = [0, 1, 2].map(|i| (a[i] + b[i] + c[i]) / 3.0);
        if let Some(r) = exact_normal(s, centre, centre, 1.0) {
            sum += dot(w, r);
        }
    }
    if sum < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// The overhang of one curved face from its mesh: (area, shadow, largest −n·z) of the
/// region where −n·z > `c0`. Vertex normals are exact on spheres, cylinders and cones, so
/// −n·z is interpolated over each triangle and the triangle is clipped at `c0`; there each
/// mesh triangle is first split into `SPLIT`² pieces with corners on the exact surface, so
/// the chord error falls by `SPLIT`². Other surfaces use the triangle normal.
fn mesh_overhang(f: &SubShape, m: &Mesh, c0: f64) -> (f64, f64, f64) {
    let s = surf(f, m);
    let sign = bulge(s, m);
    let (mut area, mut shadow, mut worst) = (0.0, 0.0, f64::NEG_INFINITY);
    let split = if matches!(s, Surf::Other) { 1 } else { SPLIT };
    let mut pieces: Vec<[[f64; 3]; 3]> = Vec::new();
    for t in &m.triangles {
        let corners = t.map(|i| m.positions[i as usize]);
        pieces.clear();
        if split == 1 {
            pieces.push(corners);
        } else {
            // Grid node (i, j) at barycentric (i, j, n − i − j) / n, moved onto the surface.
            let n = split;
            let node = |i: usize, j: usize| {
                let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
                let w = 1.0 - u - v;
                onto(
                    s,
                    [0, 1, 2].map(|k| u * corners[0][k] + v * corners[1][k] + w * corners[2][k]),
                )
            };
            for i in 0..n {
                for j in 0..n - i {
                    pieces.push([node(i + 1, j), node(i, j + 1), node(i, j)]);
                    if i + j + 2 <= n {
                        pieces.push([node(i + 1, j), node(i + 1, j + 1), node(i, j + 1)]);
                    }
                }
            }
        }
        for p in &pieces {
            let p = *p;
            let w = cross(sub(p[1], p[0]), sub(p[2], p[0]));
            let wl = norm(w);
            if wl <= 1e-15 {
                continue;
            }
            let flat = -w[2] / wl;
            let centre = [0, 1, 2].map(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0);
            let c = p.map(|q| exact_normal(s, q, centre, sign).map_or(flat, |n| -n[2]));
            // Clip the triangle to c > c0 (one linear constraint: at most a quadrilateral).
            let mut poly: Vec<([f64; 3], f64)> = Vec::new();
            for i in 0..3 {
                let (a, ca) = (p[i], c[i]);
                let (b, cb) = (p[(i + 1) % 3], c[(i + 1) % 3]);
                if ca > c0 {
                    poly.push((a, ca));
                }
                if (ca > c0) != (cb > c0) {
                    let s = (c0 - ca) / (cb - ca);
                    poly.push(([0, 1, 2].map(|k| a[k] + s * (b[k] - a[k])), c0));
                }
            }
            for j in 1..poly.len().saturating_sub(1) {
                let (a, b, q) = (poly[0], poly[j], poly[j + 1]);
                let piece = norm(cross(sub(b.0, a.0), sub(q.0, a.0))) / 2.0;
                area += piece;
                shadow += piece * (a.1 + b.1 + q.1) / 3.0;
            }
            for (_, cv) in &poly {
                worst = worst.max(*cv);
            }
        }
    }
    (area, shadow, worst)
}

impl<K: Kernel> Ev<'_, K> {
    /// `printability(...)`: measures the part and records the report for the observation.
    pub(super) fn printability(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let part = a.shape(0)?;
        let (nozzle, max_overhang, bed) = print_params(a, "printability", USAGE)?;
        let up = a.vec3(4)?;
        let up_len = norm(up);
        if !(up_len.is_finite() && up_len > 1e-12) {
            return Err(err(
                a.arg_pos(4),
                "`printability` up = [0, 0, 0] has no direction.",
                format!("Give the print direction, e.g. up=[0, 0, 1] or up=[0, 0, -1]. {USAGE}"),
            ));
        }
        let up = scaled(up, 1.0 / up_len);
        let kernel = |e: KernelError| kernel_err(a.call, "`printability`", e);
        let shape = self.print_frame(&part, up).map_err(kernel)?;
        let faces = k.faces(&shape).map_err(kernel)?;
        let bbox = k.metrics(&shape).map_err(kernel)?.bbox;
        let size = [0, 1, 2].map(|i| bbox.max[i] - bbox.min[i]);
        let diag = norm(size);
        let ztol = 1e-6 * diag.max(1.0);
        let curved = faces.iter().any(|f| f.kind != GeomKind::Plane);
        let meshes = if curved {
            k.face_meshes(&shape, (diag * MESH_REL).max(1e-4))
                .map_err(kernel)?
        } else {
            Vec::new()
        };
        let overhangs = self
            .overhangs(&shape, &faces, &meshes, max_overhang, bbox.min[2] + ztol)
            .map_err(kernel)?;

        let thin_walls = self
            .thin_walls(&shape, &faces, &meshes, 2.0 * nozzle)
            .map_err(kernel)?;
        let small_features = small_features(&faces, &meshes, nozzle);
        let (support_area, overhang_area, bridge_area) = totals(&overhangs);
        let mut report = Printability {
            pos: a.call,
            overhangs,
            thin_walls,
            small_features,
            bed: bed.map(|bed| BedFit { size, bed }),
            support_area,
            overhang_area,
            bridge_area,
            text: String::new(),
        };
        report.text = report_text(
            &report,
            &self.name_of(&part),
            nozzle,
            max_overhang,
            up,
            a.call,
        );
        let report = Rc::new(report);
        self.prints.borrow_mut().push(Rc::clone(&report));
        Ok(Value::Printability(report))
    }

    /// `best_orientation(...)`: the stable flat-face orientation with the least support.
    /// Each planar face direction is a candidate: the part turned so that the face's outward
    /// normal points down. It is stable when that face plane is the lowest (the face is on
    /// the convex hull) and the centre of mass lies above the faces on the bed.
    pub(super) fn best_orientation(
        &self,
        a: &Args<K::Shape>,
    ) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let part = a.shape(0)?;
        let (nozzle, max_overhang, bed) = print_params(a, "best_orientation", ORIENT_USAGE)?;
        let kernel = |e: KernelError| kernel_err(a.call, "`best_orientation`", e);
        let name = self.name_of(&part);
        let mut dirs: Vec<[f64; 3]> = Vec::new();
        for f in k.faces(&part).map_err(kernel)? {
            let Some(n) = f.normal.filter(|_| f.kind == GeomKind::Plane) else {
                continue;
            };
            if !dirs.iter().any(|d| dot(*d, n) > 1.0 - 1e-9) {
                dirs.push(n);
            }
        }
        if dirs.is_empty() {
            return Err(err(
                a.call,
                format!(
                    "`best_orientation`: {name} has no flat face, so it cannot rest on the bed \
                     on a face."
                ),
                "Choose the print direction yourself and check it: \
                 `printability(part, up=[0, 0, 1])`. Or cut a flat base into the part \
                 (e.g. `part - box(...)`) and call `best_orientation` again.",
            ));
        }
        let mut candidates = Vec::new();
        // One mesh deflection for every candidate, so that turned copies of the part are
        // measured alike.
        let part_box = k.metrics(&part).map_err(kernel)?.bbox;
        let diag = norm([0, 1, 2].map(|i| part_box.max[i] - part_box.min[i]));
        let ztol = 1e-6 * diag.max(1.0);
        for n in &dirs {
            let up = scaled(*n, -1.0);
            let shape = self.print_frame(&part, up).map_err(kernel)?;
            let faces = k.faces(&shape).map_err(kernel)?;
            let bbox = k.metrics(&shape).map_err(kernel)?.bbox;
            let size = [0, 1, 2].map(|i| bbox.max[i] - bbox.min[i]);
            let z_bed = bbox.min[2] + ztol;
            let contact: Vec<usize> = faces
                .iter()
                .enumerate()
                .filter(|(_, f)| {
                    f.kind == GeomKind::Plane
                        && f.normal.is_some_and(|n| -n[2] > FLAT_DOWN)
                        && f.bbox.max[2] <= z_bed
                })
                .map(|(i, _)| i)
                .collect();
            if contact.is_empty() {
                continue; // another part of the solid goes lower
            }
            let meshes = k
                .face_meshes(&shape, (diag * MESH_REL).max(1e-4))
                .map_err(kernel)?;
            let Some(com) = centre_of_mass(&meshes, &bbox) else {
                continue;
            };
            let footprint: Vec<[f64; 2]> = contact
                .iter()
                .filter_map(|i| meshes.get(*i))
                .flat_map(|m| m.positions.iter().map(|p| [p[0], p[1]]))
                .collect();
            if !inside_hull(&convex_hull(footprint), [com[0], com[1]], ztol) {
                continue;
            }
            let overhangs = self
                .overhangs(&shape, &faces, &meshes, max_overhang, z_bed)
                .map_err(kernel)?;
            let (support_area, overhang_area, _) = totals(&overhangs);
            let mut tags: Vec<String> = Vec::new();
            for i in &contact {
                for t in &faces[*i].tags {
                    if !tags.contains(t) {
                        tags.push(t.clone());
                    }
                }
            }
            candidates.push(OrientationCandidate {
                up,
                support_area,
                overhang_area,
                height: size[2],
                fits_bed: bed.map(|b| {
                    size[2] <= b[2] + 1e-9
                        && ((size[0] <= b[0] + 1e-9 && size[1] <= b[1] + 1e-9)
                            || (size[0] <= b[1] + 1e-9 && size[1] <= b[0] + 1e-9))
                }),
                tags,
            });
        }
        if candidates.is_empty() {
            return Err(err(
                a.call,
                format!(
                    "`best_orientation`: {name} has no stable flat-face orientation: it \
                     rests on none of its flat faces ({} directions checked). Each one is \
                     not the lowest face, or the centre of mass is not above it.",
                    dirs.len()
                ),
                "The part would tip over on each flat face. Choose the print direction \
                 yourself and check it: `printability(part, up=[0, 0, 1])`. Or add a flat \
                 base under the centre of mass and call `best_orientation` again.",
            ));
        }
        let tie = 1e-9 * diag * diag;
        let mut best = 0;
        for (i, c) in candidates.iter().enumerate().skip(1) {
            if better(c, &candidates[best], tie, 1e-9 * diag.max(1.0)) {
                best = i;
            }
        }
        let up = candidates[best].up;
        let mut result = BestOrientation {
            pos: a.call,
            candidates,
            best,
            text: String::new(),
        };
        result.text = orientation_text(&result, &name, nozzle, max_overhang, bed);
        self.orientations.borrow_mut().push(Rc::new(result));
        Ok(Value::Vector(up.to_vec()))
    }

    /// The faces of `shape` (in the print frame) that overhang more than `max_overhang`
    /// degrees, and the bridges; largest area first. A downward face at or below `z_bed`
    /// lies on the bed. `meshes` holds one mesh per face, or none when all faces are planar.
    fn overhangs(
        &self,
        shape: &K::Shape,
        faces: &[SubShape],
        meshes: &[Mesh],
        max_overhang: f64,
        z_bed: f64,
    ) -> Result<Vec<Overhang>, KernelError> {
        let c0 = (max_overhang + DEG_EPS).to_radians().sin();
        let mut concavity = None;
        let mut overhangs = Vec::new();
        for (i, f) in faces.iter().enumerate() {
            let o = match (f.kind, f.normal) {
                (GeomKind::Plane, Some(n)) => {
                    let c = -n[2];
                    if angle(c) <= max_overhang + DEG_EPS {
                        continue;
                    }
                    let down = c > FLAT_DOWN;
                    if down && f.bbox.max[2] <= z_bed {
                        continue; // on the bed
                    }
                    let bridge = down && {
                        if concavity.is_none() {
                            concavity = Some(self.k.edge_concavity(shape)?);
                        }
                        self.is_bridge(shape, faces, i, concavity.as_deref().unwrap_or(&[]))?
                    };
                    Overhang {
                        bridge,
                        area: f.size,
                        support: f.size * c,
                        worst_angle: angle(c),
                        bbox: f.bbox,
                        tags: f.tags.clone(),
                    }
                }
                _ => {
                    let Some(m) = meshes.get(i) else { continue };
                    let (area, support, worst) = mesh_overhang(f, m, c0);
                    if area <= 0.0 {
                        continue;
                    }
                    Overhang {
                        bridge: false,
                        area,
                        support,
                        worst_angle: angle(worst),
                        bbox: f.bbox,
                        tags: f.tags.clone(),
                    }
                }
            };
            overhangs.push(o);
        }
        overhangs.sort_by(|x, y| y.area.total_cmp(&x.area));
        Ok(overhangs)
    }

    /// `part` turned so that the unit vector `up` points along +z.
    fn print_frame(&self, part: &Rc<K::Shape>, up: [f64; 3]) -> Result<K::Shape, KernelError> {
        let z = [0.0, 0.0, 1.0];
        let axis = cross(up, z);
        let s = norm(axis);
        let (axis, deg) = if s < 1e-12 {
            if up[2] > 0.0 {
                return self.k.translate(part, [0.0; 3]);
            }
            ([1.0, 0.0, 0.0], 180.0)
        } else {
            (axis, s.atan2(up[2]).to_degrees())
        };
        self.k.rotate(part, [0.0; 3], axis, deg)
    }

    /// The horizontal downward face `face` spans between two vertical planar walls that go
    /// down from it (concave edges) and face each other: the face lies between the two
    /// walls, and each wall edge runs along the whole face width across the span.
    fn is_bridge(
        &self,
        shape: &K::Shape,
        faces: &[SubShape],
        face: usize,
        concavity: &[Option<Concavity>],
    ) -> Result<bool, KernelError> {
        let k = self.k;
        let edges = k.face_edges(shape, face)?;
        let mut points = Vec::new();
        for e in &edges {
            points.extend(k.edge_ends(shape, *e)?.map(|end| end.point));
        }
        let neighbours = k.face_neighbours(shape, face)?;
        // Each anchored edge: its ends and the outward normal of the wall below it.
        let mut walls: Vec<([[f64; 3]; 2], [f64; 3])> = Vec::new();
        for e in &edges {
            if concavity.get(*e) != Some(&Some(Concavity::Concave)) {
                continue;
            }
            for j in &neighbours {
                let f = &faces[*j];
                let Some(w) = f
                    .normal
                    .filter(|w| f.kind == GeomKind::Plane && w[2].abs() < 1e-6)
                else {
                    continue;
                };
                if k.face_edges(shape, *j)?.contains(e) {
                    walls.push((k.edge_ends(shape, *e)?.map(|end| end.point), w));
                }
            }
        }
        let extent = |dir: [f64; 3]| {
            points
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(dot(*p, dir)), hi.max(dot(*p, dir)))
                })
        };
        let tol = 1e-6;
        for (i, (e1, w1)) in walls.iter().enumerate() {
            for (e2, w2) in &walls[i + 1..] {
                if dot(*w1, *w2) > -1.0 + 1e-6 {
                    continue;
                }
                let s1 = dot(e1[0], *w1);
                let s2 = dot(e2[0], *w1);
                // The walls face each other across the open space under the face.
                if s2 <= s1 + tol {
                    continue;
                }
                let (lo, hi) = extent(*w1);
                if lo < s1 - tol || hi > s2 + tol {
                    continue;
                }
                let across = cross(*w1, [0.0, 0.0, 1.0]);
                let (alo, ahi) = extent(across);
                let covers = |e: &[[f64; 3]; 2]| {
                    let (a, b) = (dot(e[0], across), dot(e[1], across));
                    a.min(b) <= alo + tol && a.max(b) >= ahi - tol
                };
                if covers(e1) && covers(e2) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Walls thinner than `limit`: pairs of planar faces with opposite normals and material
    /// between them whose projections overlap (their distance is the plane distance), and
    /// coaxial cylinder pairs (a hole inside an outer wall) whose radii differ by less.
    fn thin_walls(
        &self,
        shape: &K::Shape,
        faces: &[SubShape],
        meshes: &[Mesh],
        limit: f64,
    ) -> Result<Vec<ThinWall>, KernelError> {
        let mut out = Vec::new();
        let cylinders: Vec<(usize, Cyl, f64)> = faces
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let c = Cyl::of(f)?;
                let m = meshes.get(i)?;
                Some((i, c, bulge(surf(f, m), m)))
            })
            .collect();
        for (i, ci, bi) in &cylinders {
            for (j, cj, bj) in &cylinders {
                // Face j is the hole, face i the outer wall around it.
                if !(*bi > 0.0 && *bj < 0.0 && ci.radius > cj.radius) || !ci.coaxial(cj) {
                    continue;
                }
                let d = ci.radius - cj.radius;
                if d >= limit - 1e-9 {
                    continue;
                }
                let md =
                    self.k
                        .min_distance(shape, DistPart::Face(*i), shape, DistPart::Face(*j))?;
                if (md - d).abs() <= 1e-6 * d.max(1.0) {
                    out.push(ThinWall {
                        thickness: d,
                        bbox: union_box(&faces[*i].bbox, &faces[*j].bbox),
                    });
                }
            }
        }
        for (i, fi) in faces.iter().enumerate() {
            let Some(ni) = fi.normal.filter(|_| fi.kind == GeomKind::Plane) else {
                continue;
            };
            for (j, fj) in faces.iter().enumerate().skip(i + 1) {
                let Some(nj) = fj.normal.filter(|_| fj.kind == GeomKind::Plane) else {
                    continue;
                };
                if dot(ni, nj) > -1.0 + 1e-9 {
                    continue;
                }
                // Distance from face i inward (against its normal) to the plane of face j.
                let d = dot(sub(fj.center, fi.center), scaled(ni, -1.0));
                if !(d > 1e-9 && d < limit - 1e-9) {
                    continue;
                }
                let md = self
                    .k
                    .min_distance(shape, DistPart::Face(i), shape, DistPart::Face(j))?;
                if (md - d).abs() <= 1e-6 * d.max(1.0) {
                    out.push(ThinWall {
                        thickness: d,
                        bbox: union_box(&fi.bbox, &fj.bbox),
                    });
                }
            }
        }
        Ok(out)
    }
}

/// Checks the `nozzle`, `max_overhang` and `bed` arguments (positions 1–3) of the call
/// `what`.
fn print_params<S>(
    a: &Args<S>,
    what: &str,
    usage: &str,
) -> Result<(f64, f64, Option<[f64; 3]>), LangError> {
    let nozzle = a.num(1)?;
    if !(nozzle.is_finite() && nozzle > 0.0) {
        return Err(err(
            a.arg_pos(1),
            format!("`{what}` nozzle = {nozzle} must be greater than 0."),
            format!("Give the nozzle diameter in mm, e.g. nozzle=0.4. {usage}"),
        ));
    }
    let max_overhang = a.num(2)?;
    if !(max_overhang > 0.0 && max_overhang < 90.0) {
        return Err(err(
            a.arg_pos(2),
            format!(
                "`{what}` max_overhang = {max_overhang} must be between 0 and 90 degrees \
                 (exclusive)."
            ),
            format!(
                "It is the steepest overhang from vertical that prints without support; 45 is \
                 common. {usage}"
            ),
        ));
    }
    let bed = a.opt_vec3(3)?;
    if let Some(b) = bed {
        if !b.iter().all(|x| x.is_finite() && *x > 0.0) {
            return Err(err(
                a.arg_pos(3),
                format!(
                    "`{what}` bed = [{}, {}, {}] must have 3 sizes greater than 0.",
                    num(b[0]),
                    num(b[1]),
                    num(b[2])
                ),
                format!("Give the build volume in mm: bed=[220, 220, 250]. {usage}"),
            ));
        }
    }
    Ok((nozzle, max_overhang, bed))
}

/// (support area, overhang area, bridge area) of `overhangs`.
fn totals(overhangs: &[Overhang]) -> (f64, f64, f64) {
    let sum = |bridge: bool, f: fn(&Overhang) -> f64| {
        overhangs
            .iter()
            .filter(|o| o.bridge == bridge)
            .map(f)
            .sum::<f64>()
    };
    (
        sum(false, |o| o.support),
        sum(false, |o| o.area),
        sum(true, |o| o.area),
    )
}

/// The centre of mass of the solid bounded by the closed outward face meshes (divergence
/// theorem: signed tetrahedra from a point inside `bbox`), or `None` without volume.
fn centre_of_mass(meshes: &[Mesh], bbox: &BBox) -> Option<[f64; 3]> {
    let o = [0, 1, 2].map(|i| (bbox.min[i] + bbox.max[i]) / 2.0);
    let (mut volume, mut moment) = (0.0, [0.0; 3]);
    for m in meshes {
        for t in &m.triangles {
            let [a, b, c] = t.map(|i| sub(m.positions[i as usize], o));
            let v = dot(a, cross(b, c)) / 6.0;
            volume += v;
            for k in 0..3 {
                moment[k] += v * (a[k] + b[k] + c[k]) / 4.0;
            }
        }
    }
    (volume > 1e-12).then(|| [0, 1, 2].map(|k| o[k] + moment[k] / volume))
}

/// The convex hull of `points`, counter-clockwise (Andrew's monotone chain).
fn convex_hull(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    points.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let turn = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut hull: Vec<[f64; 2]> = Vec::with_capacity(2 * points.len());
    for pass in 0..2 {
        let start = hull.len();
        let ordered: Box<dyn Iterator<Item = &[f64; 2]>> = if pass == 0 {
            Box::new(points.iter())
        } else {
            Box::new(points.iter().rev())
        };
        for p in ordered {
            while hull.len() >= start + 2
                && turn(hull[hull.len() - 2], hull[hull.len() - 1], *p) <= 0.0
            {
                hull.pop();
            }
            hull.push(*p);
        }
        hull.pop();
    }
    hull
}

/// `p` lies in the counter-clockwise convex polygon `hull`, or within `tol` of it.
fn inside_hull(hull: &[[f64; 2]], p: [f64; 2], tol: f64) -> bool {
    if hull.len() < 3 {
        return false;
    }
    (0..hull.len()).all(|i| {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        let e = [b[0] - a[0], b[1] - a[1]];
        let len = (e[0] * e[0] + e[1] * e[1]).sqrt();
        len <= 0.0 || (e[0] * (p[1] - a[1]) - e[1] * (p[0] - a[0])) / len >= -tol
    })
}

/// `c` beats `best`: it fits the bed when `best` does not; else less support area (equal
/// within 0.1 % plus `tie` mm², the mesh noise of curved faces); else lower by `dz`.
fn better(c: &OrientationCandidate, best: &OrientationCandidate, tie: f64, dz: f64) -> bool {
    match (c.fits_bed, best.fits_bed) {
        (Some(true), Some(false)) => return true,
        (Some(false), Some(true)) => return false,
        _ => {}
    }
    let gap = 1e-3 * c.support_area.max(best.support_area) + tie;
    if (c.support_area - best.support_area).abs() > gap {
        return c.support_area < best.support_area;
    }
    c.height < best.height - dz
}

/// The observation lines of a `best_orientation` result.
fn orientation_text(
    r: &BestOrientation,
    name: &str,
    nozzle: f64,
    max_overhang: f64,
    bed: Option<[f64; 3]>,
) -> String {
    let up = |u: [f64; 3]| format!("up [{}, {}, {}]", num(u[0]), num(u[1]), num(u[2]));
    let line = |c: &OrientationCandidate| {
        let mut s = format!(
            "{}: support {} mm², overhang {} mm², height {} mm",
            up(c.up),
            num(c.support_area),
            num(c.overhang_area),
            num(c.height)
        );
        if c.fits_bed == Some(false) {
            s.push_str(", exceeds the bed");
        }
        if !c.tags.is_empty() {
            let tags: Vec<String> = c.tags.iter().map(|t| format!("`{t}`")).collect();
            s.push_str(&format!(", on {}", tags.join(" ")));
        }
        s
    };
    let bed = bed.map_or(String::new(), |b| {
        format!(", bed {} × {} × {}", num(b[0]), num(b[1]), num(b[2]))
    });
    let best = &r.candidates[r.best];
    let mut lines = vec![format!(
        "best_orientation line {} {name} (nozzle {}, max overhang {}°{bed}): {}; {} stable \
         flat-face orientations:",
        r.pos.line,
        num(nozzle),
        num(max_overhang),
        line(best),
        r.candidates.len()
    )];
    let max = 2 * MAX_LINES;
    for (i, c) in r.candidates.iter().enumerate().take(max) {
        let pick = if i == r.best { " (pick)" } else { "" };
        lines.push(format!("  {}{pick}", line(c)));
    }
    if r.candidates.len() > max {
        lines.push(format!("  +{} more", r.candidates.len() - max));
    }
    lines.join("\n")
}

/// Full cylindrical holes and pins with a diameter below `nozzle`. Coaxial faces of one
/// radius (a cylinder split along seams) are one feature; it counts only when its mesh
/// points go all around the axis (no angular gap above 60°), so a fillet is not a pin.
fn small_features(faces: &[SubShape], meshes: &[Mesh], nozzle: f64) -> Vec<SmallFeature> {
    let mut groups: Vec<(Vec<usize>, Cyl)> = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        let Some(c) = Cyl::of(f) else { continue };
        if 2.0 * c.radius >= nozzle - 1e-9 || meshes.get(i).is_none() {
            continue;
        }
        match groups
            .iter_mut()
            .find(|(_, g)| (g.radius - c.radius).abs() < 1e-9 && g.coaxial(&c))
        {
            Some(g) => g.0.push(i),
            None => groups.push((vec![i], c)),
        }
    }
    let mut out = Vec::new();
    for (members, c) in groups {
        let (o, a, r) = (c.origin, c.axis, c.radius);
        // A basis across the axis.
        let helper = if a[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = cross(a, helper);
        let u = scaled(u, 1.0 / norm(u));
        let v = cross(a, u);
        let mut angles: Vec<f64> = members
            .iter()
            .flat_map(|i| meshes[*i].positions.iter())
            .map(|p| {
                let d = sub(*p, o);
                dot(d, v).atan2(dot(d, u))
            })
            .collect();
        angles.sort_by(f64::total_cmp);
        let Some(first) = angles.first().copied() else {
            continue;
        };
        let last = *angles.last().expect("not empty");
        let gap = angles
            .windows(2)
            .map(|w| w[1] - w[0])
            .fold(first + std::f64::consts::TAU - last, f64::max);
        if gap > 60f64.to_radians() {
            continue;
        }
        let f = &faces[members[0]];
        let bbox = members
            .iter()
            .skip(1)
            .fold(f.bbox, |b, i| union_box(&b, &faces[*i].bbox));
        out.push(SmallFeature {
            hole: bulge(surf(f, &meshes[members[0]]), &meshes[members[0]]) < 0.0,
            diameter: 2.0 * r,
            bbox,
        });
    }
    out
}

/// The observation lines of `r`.
fn report_text(
    r: &Printability,
    name: &str,
    nozzle: f64,
    max_overhang: f64,
    up: [f64; 3],
    at: Pos,
) -> String {
    let mut lines = vec![format!(
        "printability line {} {name} (nozzle {}, max overhang {}°, up [{}, {}, {}]): support \
         {} mm², overhang {} mm², bridges {} mm²",
        at.line,
        num(nozzle),
        num(max_overhang),
        num(up[0]),
        num(up[1]),
        num(up[2]),
        num(r.support_area),
        num(r.overhang_area),
        num(r.bridge_area),
    )];
    let tags = |t: &[String]| {
        if t.is_empty() {
            String::new()
        } else {
            format!(
                " {}",
                t.iter()
                    .map(|s| format!("`{s}`"))
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        }
    };
    for o in r.overhangs.iter().take(MAX_LINES) {
        if o.bridge {
            lines.push(format!(
                "  bridge{} {} mm², walls on two sides, no support: {}",
                tags(&o.tags),
                num(o.area),
                location(&o.bbox)
            ));
        } else {
            lines.push(format!(
                "  overhang{} {} mm², worst {}°, support {} mm²: {}",
                tags(&o.tags),
                num(o.area),
                num(o.worst_angle),
                num(o.support),
                location(&o.bbox)
            ));
        }
    }
    if r.overhangs.len() > MAX_LINES {
        lines.push(format!(
            "  +{} smaller overhangs",
            r.overhangs.len() - MAX_LINES
        ));
    }
    for w in r.thin_walls.iter().take(MAX_LINES) {
        lines.push(format!(
            "  thin wall {} mm (< 2 × nozzle {}): {}",
            num(w.thickness),
            num(2.0 * nozzle),
            location(&w.bbox)
        ));
    }
    if r.thin_walls.len() > MAX_LINES {
        lines.push(format!(
            "  +{} more thin walls",
            r.thin_walls.len() - MAX_LINES
        ));
    }
    for s in r.small_features.iter().take(MAX_LINES) {
        lines.push(format!(
            "  small {} d{} (< nozzle {}): {}",
            if s.hole { "hole" } else { "pin" },
            num(s.diameter),
            num(nozzle),
            location(&s.bbox)
        ));
    }
    if r.small_features.len() > MAX_LINES {
        lines.push(format!(
            "  +{} more small holes/pins",
            r.small_features.len() - MAX_LINES
        ));
    }
    if let Some(b) = &r.bed {
        let dims = |v: [f64; 3]| format!("{} × {} × {}", num(v[0]), num(v[1]), num(v[2]));
        if b.fits() {
            lines.push(format!("  bed: fits, {} in {}", dims(b.size), dims(b.bed)));
        } else {
            let over: Vec<String> = ["x", "y", "z"]
                .iter()
                .enumerate()
                .filter(|(i, _)| b.size[*i] > b.bed[*i] + 1e-9)
                .map(|(i, axis)| format!("{axis} by {}", num(b.size[i] - b.bed[i])))
                .collect();
            lines.push(format!(
                "  bed: exceeds {} ({} in {})",
                over.join(", "),
                dims(b.size),
                dims(b.bed)
            ));
        }
    }
    lines.join("\n")
}

/// `expect(report, support_area=..., ...)` on a printability report.
pub(super) fn expect_printability<S>(
    at: Pos,
    report: &Printability,
    rest: Vec<(Value<S>, Pos)>,
    keywords: &[(&str, Value<S>, Pos)],
) -> Result<Bare, LangError> {
    if let Some((_, p)) = rest.first() {
        return Err(err(
            *p,
            "`expect` on a printability report takes only keywords after the report.",
            EXPECT_USAGE,
        ));
    }
    let mut tol = None;
    let mut wanted: Vec<(&str, f64)> = Vec::new();
    for (k, v, p) in keywords {
        if !KEYS.contains(k) {
            let hint = match suggest(k, KEYS.iter().copied()) {
                Some(s) => format!("Did you mean `{s}=`? {EXPECT_USAGE}"),
                None => EXPECT_USAGE.to_string(),
            };
            return Err(err(
                *p,
                format!("`expect` on a printability report has no keyword `{k}=`."),
                hint,
            ));
        }
        let value = match (*k, v) {
            ("fits_bed", Value::Bool(b)) => f64::from(u8::from(*b)),
            ("fits_bed", Value::Num(n)) if *n == 0.0 || *n == 1.0 => *n,
            (k, Value::Num(n)) if k != "fits_bed" && n.is_finite() => *n,
            _ => {
                return Err(err(
                    *p,
                    format!(
                        "`{k}=` must be {}, but it is {}.",
                        if *k == "fits_bed" {
                            "true or false"
                        } else {
                            "a number"
                        },
                        v.type_name()
                    ),
                    EXPECT_USAGE,
                ))
            }
        };
        if *k == "tol" {
            tol = Some((value, *p));
            continue;
        }
        if *k == "fits_bed" && report.bed.is_none() {
            return Err(err(
                *p,
                "`fits_bed=` needs the bed size, but this printability report has no `bed=`.",
                "Give the bed: `printability(part, bed=[220, 220, 250])`.",
            ));
        }
        wanted.push((k, value));
    }
    if wanted.is_empty() {
        return Err(err(
            at,
            "`expect` names no printability quantity to check.",
            EXPECT_USAGE,
        ));
    }
    let tol = tolerance(tol)?;
    let count = |hole: bool| {
        report
            .small_features
            .iter()
            .filter(|s| s.hole == hole)
            .count() as f64
    };
    let checks = wanted
        .into_iter()
        .map(|(k, expected)| {
            let measured = match k {
                "support_area" => report.support_area,
                "overhang_area" => report.overhang_area,
                "bridge_area" => report.bridge_area,
                "thin_walls" => report.thin_walls.len() as f64,
                "small_holes" => count(true),
                "small_pins" => count(false),
                _ => f64::from(u8::from(report.bed.is_some_and(|b| b.fits()))),
            };
            Check {
                pos: at,
                quantity: k.to_string(),
                measured,
                expected,
                tol,
            }
        })
        .collect();
    Ok(Bare::Expect { checks, mass: None })
}
