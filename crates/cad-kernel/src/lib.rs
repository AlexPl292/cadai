//! Geometry kernel: the `Kernel` trait and its OCCT implementation.

use std::fmt;

mod ffi;

/// A failed kernel operation. The message is written for an LLM reader.
#[derive(Debug, Clone, PartialEq)]
pub struct KernelError {
    /// The kernel operation that failed, with its arguments.
    pub op: String,
    /// What went wrong and what to try.
    pub message: String,
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} failed: {}", self.op, self.message)
    }
}

impl std::error::Error for KernelError {}

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// Number of faces per underlying surface type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaceTypeCounts {
    pub plane: usize,
    pub cylinder: usize,
    pub cone: usize,
    pub sphere: usize,
    pub torus: usize,
    /// Bezier and B-spline surfaces.
    pub spline: usize,
    /// Surfaces of revolution and extrusion, offset and other surfaces.
    pub other: usize,
}

/// Measured properties of a shape. Topology counts are of distinct sub-shapes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub valid: bool,
    pub volume: f64,
    pub area: f64,
    pub bbox: BBox,
    pub solids: usize,
    pub faces: usize,
    pub edges: usize,
    pub vertices: usize,
    pub face_types: FaceTypeCounts,
}

/// Geometry type of a face (surface) or an edge (curve).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GeomKind {
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Torus,
    Line,
    Circle,
    Ellipse,
    /// Bezier and B-spline surfaces or curves.
    Spline,
    /// Any other surface or curve.
    Other,
}

impl GeomKind {
    /// Lowercase name, as used by selectors (`type="circle"`).
    pub fn name(self) -> &'static str {
        match self {
            GeomKind::Plane => "plane",
            GeomKind::Cylinder => "cylinder",
            GeomKind::Cone => "cone",
            GeomKind::Sphere => "sphere",
            GeomKind::Torus => "torus",
            GeomKind::Line => "line",
            GeomKind::Circle => "circle",
            GeomKind::Ellipse => "ellipse",
            GeomKind::Spline => "spline",
            GeomKind::Other => "other",
        }
    }
}

/// Description of one face or edge of a shape.
#[derive(Debug, Clone, PartialEq)]
pub struct SubShape {
    pub kind: GeomKind,
    /// Tags of the features that created this face or edge, sorted, without duplicates.
    pub tags: Vec<String>,
    /// Centre of mass (of the face area or the edge length).
    pub center: [f64; 3],
    /// Area of a face, length of an edge.
    pub size: f64,
    /// Radius of a cylinder, sphere or circle.
    pub radius: Option<f64>,
    /// Outward unit normal of a planar face.
    pub normal: Option<[f64; 3]>,
    /// Unit direction of a line edge (its sign is arbitrary).
    pub direction: Option<[f64; 3]>,
    /// Unit axis of a cylinder, cone or circle (its sign is arbitrary).
    pub axis: Option<[f64; 3]>,
    pub bbox: BBox,
}

/// A sketch plane. Local 2D point `[u, v]` is `origin + u·x_dir + v·(normal × x_dir)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub origin: [f64; 3],
    /// Unit local x axis, perpendicular to `normal`.
    pub x_dir: [f64; 3],
    /// Unit normal; extrusions with a positive distance go this way.
    pub normal: [f64; 3],
}

/// One piece of a profile path, in plane coordinates. Each piece starts where the previous
/// one ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Segment {
    /// Straight line to the point.
    Line([f64; 2]),
    /// Circular arc through `through` to `to`.
    Arc { through: [f64; 2], to: [f64; 2] },
}

/// Operations a geometry kernel provides. Every constructive operation validates its result.
///
/// Placement: a box has one corner at the origin; a cylinder and a cone stand on the plane
/// z = 0 with the Z axis as their axis; a sphere is centered at the origin.
///
/// Tags: faces and edges carry tags (see [`Kernel::tagged`]). Transforms and booleans pass
/// them on to the faces and edges that come from them (kernel history). After a transform or
/// boolean, an edge also carries the tags of the faces it bounds, so an edge where two
/// features meet carries the tags of both.
pub trait Kernel {
    type Shape;

    /// Axis-aligned box with one corner at the origin and size `dx × dy × dz`.
    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<Self::Shape, KernelError>;

    /// Cylinder of `radius` from z = 0 to z = `height`.
    fn make_cylinder(&self, radius: f64, height: f64) -> Result<Self::Shape, KernelError>;

    /// Sphere of `radius` centered at the origin.
    fn make_sphere(&self, radius: f64) -> Result<Self::Shape, KernelError>;

    /// Cone (or frustum) with `radius_bottom` at z = 0 and `radius_top` at z = `height`.
    /// One radius may be 0 (pointed cone); equal radii are a cylinder and are rejected.
    fn make_cone(
        &self,
        radius_bottom: f64,
        radius_top: f64,
        height: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Copy of `shape` moved by `offset`.
    fn translate(&self, shape: &Self::Shape, offset: [f64; 3]) -> Result<Self::Shape, KernelError>;

    /// Copy of `shape` rotated by `angle_deg` degrees (right-hand rule) about the axis
    /// through `origin` with direction `axis`.
    fn rotate(
        &self,
        shape: &Self::Shape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// `a ∪ b`.
    fn union(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// `a − b`. An empty result is an error.
    fn difference(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// `a ∩ b`. An empty result is an error.
    fn intersection(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// Volume, area, bounding box, topology counts and validity.
    fn metrics(&self, shape: &Self::Shape) -> Result<Metrics, KernelError>;

    /// Volume of the shape (mass properties).
    fn volume(&self, shape: &Self::Shape) -> Result<f64, KernelError>;

    /// `true` if the shape passes the kernel's topology and geometry check.
    fn is_valid(&self, shape: &Self::Shape) -> Result<bool, KernelError>;

    /// Copy of `shape` whose every face and edge also carries `tag`.
    fn tagged(&self, shape: &Self::Shape, tag: &str) -> Result<Self::Shape, KernelError>;

    /// Faces of the shape, in a fixed order for a given shape.
    fn faces(&self, shape: &Self::Shape) -> Result<Vec<SubShape>, KernelError>;

    /// Edges of the shape without degenerated edges (sphere poles, cone apex), in a fixed
    /// order for a given shape.
    fn edges(&self, shape: &Self::Shape) -> Result<Vec<SubShape>, KernelError>;

    /// Copy of `shape` with the edges `edges` (indices into [`Kernel::edges`]) rounded with
    /// `radius`. The new faces and their edges carry `tag` (none if `tag` is empty); the other
    /// faces and edges keep their tags.
    fn fillet(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        radius: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError>;

    /// Copy of `shape` with the edges `edges` (indices into [`Kernel::edges`]) bevelled by
    /// `distance` on both adjacent faces. Tags as for [`Kernel::fillet`].
    fn chamfer(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        distance: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError>;

    /// Planar face bounded by the closed path that starts at `start` and follows `segments`
    /// on `plane`. The last segment must end at `start`. An open, self-intersecting or
    /// zero-area path is an error.
    fn make_profile(
        &self,
        plane: &Plane,
        start: [f64; 2],
        segments: &[Segment],
    ) -> Result<Self::Shape, KernelError>;

    /// Planar disk of `radius` centered at `center` on `plane`.
    fn make_circle_profile(
        &self,
        plane: &Plane,
        center: [f64; 2],
        radius: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Solid swept by the planar face `profile` along `vector`.
    fn extrude(&self, profile: &Self::Shape, vector: [f64; 3]) -> Result<Self::Shape, KernelError>;
}

/// Kernel backed by OpenCASCADE.
#[derive(Debug, Default, Clone, Copy)]
pub struct OcctKernel;

/// A shape owned by the OCCT kernel. Never null.
pub struct OcctShape(cxx::UniquePtr<ffi::bridge::Shape>);

impl OcctShape {
    fn inner(&self) -> &ffi::bridge::Shape {
        self.0
            .as_ref()
            .expect("OcctShape is constructed only from a non-null pointer")
    }
}

fn occt_err(op: String, e: cxx::Exception, hint: &str) -> KernelError {
    let mut message = format!("OCCT raised {}.", e.what());
    if !hint.is_empty() {
        message.push(' ');
        message.push_str(hint);
    }
    KernelError { op, message }
}

impl OcctKernel {
    /// Wraps a freshly built shape; rejects a null or invalid result.
    fn checked(
        &self,
        op: String,
        ptr: cxx::UniquePtr<ffi::bridge::Shape>,
    ) -> Result<OcctShape, KernelError> {
        if ptr.is_null() {
            return Err(KernelError {
                op,
                message: "OCCT returned no shape".into(),
            });
        }
        let shape = OcctShape(ptr);
        let valid = self.is_valid(&shape).map_err(|e| KernelError {
            op: op.clone(),
            message: format!("validity check of the result failed: {}", e.message),
        })?;
        if !valid {
            return Err(KernelError {
                op,
                message: "the result fails BRepCheck_Analyzer (invalid topology or geometry). \
                          Sizes that are too small (below ~1e-6) or very large often cause this; \
                          use sizes in a practical range."
                    .into(),
            });
        }
        Ok(shape)
    }

    /// Wraps the result of a primitive constructor.
    fn primitive(
        &self,
        op: String,
        built: Result<cxx::UniquePtr<ffi::bridge::Shape>, cxx::Exception>,
    ) -> Result<OcctShape, KernelError> {
        match built {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(op, e, SIZE_HINT)),
        }
    }

    /// Runs a boolean op; an invalid result or a result without a solid is an error.
    fn boolean(
        &self,
        name: &str,
        code: u8,
        a: &OcctShape,
        b: &OcctShape,
        empty_hint: &str,
    ) -> Result<OcctShape, KernelError> {
        let op = name.to_string();
        let shape = match ffi::bridge::boolean_op(a.inner(), b.inner(), code) {
            Ok(ptr) => self.checked(op.clone(), ptr)?,
            Err(e) => {
                return Err(occt_err(
                    op,
                    e,
                    "Coincident or tangent faces often cause this; move or resize one operand \
                     slightly.",
                ))
            }
        };
        let solids =
            ffi::bridge::solid_count(shape.inner()).map_err(|e| occt_err(op.clone(), e, ""))?;
        if solids == 0 {
            return Err(KernelError {
                op,
                message: format!("the result is empty (no solid): {empty_hint}"),
            });
        }
        Ok(shape)
    }
}

const SIZE_HINT: &str = "Every size must be larger than 1e-7 (Precision::Confusion) and in a \
                         practical range (OCCT fails on values like 1e300).";

const BOOL_UNION: u8 = 0;
const BOOL_DIFFERENCE: u8 = 1;
const BOOL_INTERSECTION: u8 = 2;

/// Rejects negative or non-finite sizes. Zero reaches OCCT, which raises a domain error.
fn check_sizes(op: &str, sizes: &[(&str, f64)]) -> Result<(), KernelError> {
    for &(name, v) in sizes {
        if !v.is_finite() || v < 0.0 {
            return Err(KernelError {
                op: op.to_string(),
                message: format!(
                    "{name} = {v:?} is not a valid size. Every size must be a positive finite \
                     number; to place the shape elsewhere, translate it."
                ),
            });
        }
    }
    Ok(())
}

fn check_finite(op: &str, name: &str, values: &[f64]) -> Result<(), KernelError> {
    if values.iter().all(|v| v.is_finite()) {
        return Ok(());
    }
    Err(KernelError {
        op: op.to_string(),
        message: format!("{name} = {values:?} contains a non-finite number. Use finite numbers."),
    })
}

impl Kernel for OcctKernel {
    type Shape = OcctShape;

    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<OcctShape, KernelError> {
        let op = format!("make_box({dx:?}, {dy:?}, {dz:?})");
        // OCCT accepts negative sizes and builds the box toward -X/-Y/-Z; the contract here is
        // a size, so check_sizes rejects them.
        check_sizes(&op, &[("dx", dx), ("dy", dy), ("dz", dz)])?;
        self.primitive(op, ffi::bridge::make_box(dx, dy, dz))
    }

    fn make_cylinder(&self, radius: f64, height: f64) -> Result<OcctShape, KernelError> {
        let op = format!("make_cylinder({radius:?}, {height:?})");
        check_sizes(&op, &[("radius", radius), ("height", height)])?;
        self.primitive(op, ffi::bridge::make_cylinder(radius, height))
    }

    fn make_sphere(&self, radius: f64) -> Result<OcctShape, KernelError> {
        let op = format!("make_sphere({radius:?})");
        check_sizes(&op, &[("radius", radius)])?;
        self.primitive(op, ffi::bridge::make_sphere(radius))
    }

    fn make_cone(
        &self,
        radius_bottom: f64,
        radius_top: f64,
        height: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("make_cone({radius_bottom:?}, {radius_top:?}, {height:?})");
        check_sizes(
            &op,
            &[
                ("radius_bottom", radius_bottom),
                ("radius_top", radius_top),
                ("height", height),
            ],
        )?;
        // OCCT rejects a half-angle below Precision::Confusion / height, i.e. radii that differ
        // by less than ~1e-7.
        if (radius_bottom - radius_top).abs() <= 1e-7 {
            let message = if radius_bottom.max(radius_top) <= 1e-7 {
                "both radii are 0, so the cone has no volume. Give at least one radius > 0."
                    .to_string()
            } else {
                format!(
                    "radius_bottom = {radius_bottom:?} and radius_top = {radius_top:?} are \
                     (nearly) equal, so this is a cylinder, not a cone. \
                     Use make_cylinder({radius_bottom:?}, {height:?})."
                )
            };
            return Err(KernelError { op, message });
        }
        self.primitive(
            op,
            ffi::bridge::make_cone(radius_bottom, radius_top, height),
        )
    }

    fn translate(&self, shape: &OcctShape, offset: [f64; 3]) -> Result<OcctShape, KernelError> {
        let [x, y, z] = offset;
        let op = format!("translate([{x:?}, {y:?}, {z:?}])");
        check_finite(&op, "offset", &offset)?;
        match ffi::bridge::translate(shape.inner(), x, y, z) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(op, e, "")),
        }
    }

    fn rotate(
        &self,
        shape: &OcctShape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("rotate(origin {origin:?}, axis {axis:?}, angle {angle_deg:?})");
        check_finite(&op, "origin", &origin)?;
        check_finite(&op, "axis", &axis)?;
        check_finite(&op, "angle", &[angle_deg])?;
        let len = axis.iter().map(|c| c * c).sum::<f64>().sqrt();
        if len <= 1e-12 {
            return Err(KernelError {
                op,
                message: "axis is a zero vector, so it has no direction. Give a non-zero axis, \
                          e.g. [0, 0, 1] for the Z axis."
                    .into(),
            });
        }
        let [ox, oy, oz] = origin;
        let [ax, ay, az] = axis;
        let rad = angle_deg.to_radians();
        match ffi::bridge::rotate(shape.inner(), ox, oy, oz, ax, ay, az, rad) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(op, e, "")),
        }
    }

    fn union(&self, a: &OcctShape, b: &OcctShape) -> Result<OcctShape, KernelError> {
        self.boolean("union", BOOL_UNION, a, b, "both operands are empty.")
    }

    fn difference(&self, a: &OcctShape, b: &OcctShape) -> Result<OcctShape, KernelError> {
        self.boolean(
            "difference",
            BOOL_DIFFERENCE,
            a,
            b,
            "the tool removes all of the first shape. Check the sizes and positions.",
        )
    }

    fn intersection(&self, a: &OcctShape, b: &OcctShape) -> Result<OcctShape, KernelError> {
        self.boolean(
            "intersection",
            BOOL_INTERSECTION,
            a,
            b,
            "the shapes do not overlap. Compare their bounding boxes (metrics).",
        )
    }

    fn metrics(&self, shape: &OcctShape) -> Result<Metrics, KernelError> {
        let m =
            ffi::bridge::metrics(shape.inner()).map_err(|e| occt_err("metrics".into(), e, ""))?;
        Ok(Metrics {
            valid: m.valid,
            volume: m.volume,
            area: m.area,
            bbox: BBox {
                min: m.bbox_min,
                max: m.bbox_max,
            },
            solids: m.solids,
            faces: m.faces,
            edges: m.edges,
            vertices: m.vertices,
            face_types: FaceTypeCounts {
                plane: m.plane,
                cylinder: m.cylinder,
                cone: m.cone,
                sphere: m.sphere,
                torus: m.torus,
                spline: m.spline,
                other: m.other,
            },
        })
    }

    fn volume(&self, shape: &OcctShape) -> Result<f64, KernelError> {
        ffi::bridge::volume(shape.inner()).map_err(|e| occt_err("volume".into(), e, ""))
    }

    fn is_valid(&self, shape: &OcctShape) -> Result<bool, KernelError> {
        ffi::bridge::is_valid(shape.inner()).map_err(|e| occt_err("is_valid".into(), e, ""))
    }

    fn tagged(&self, shape: &OcctShape, tag: &str) -> Result<OcctShape, KernelError> {
        let op = format!("tagged({tag:?})");
        match ffi::bridge::tagged(shape.inner(), tag) {
            Ok(ptr) if !ptr.is_null() => Ok(OcctShape(ptr)),
            Ok(_) => Err(KernelError {
                op,
                message: "OCCT returned no shape".into(),
            }),
            Err(e) => Err(occt_err(op, e, "")),
        }
    }

    fn faces(&self, shape: &OcctShape) -> Result<Vec<SubShape>, KernelError> {
        sub_shapes(shape, true)
    }

    fn edges(&self, shape: &OcctShape) -> Result<Vec<SubShape>, KernelError> {
        sub_shapes(shape, false)
    }

    fn fillet(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        radius: f64,
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        self.edge_feature(shape, edges, radius, false, tag)
    }

    fn chamfer(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        distance: f64,
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        self.edge_feature(shape, edges, distance, true, tag)
    }

    fn make_profile(
        &self,
        _plane: &Plane,
        _start: [f64; 2],
        _segments: &[Segment],
    ) -> Result<OcctShape, KernelError> {
        todo!("T017: make_profile")
    }

    fn make_circle_profile(
        &self,
        _plane: &Plane,
        _center: [f64; 2],
        _radius: f64,
    ) -> Result<OcctShape, KernelError> {
        todo!("T017: make_circle_profile")
    }

    fn extrude(&self, _profile: &OcctShape, _vector: [f64; 3]) -> Result<OcctShape, KernelError> {
        todo!("T017: extrude")
    }
}

impl OcctKernel {
    /// Fillet (`chamfer = false`, `size` = radius) or chamfer (`size` = distance).
    fn edge_feature(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        size: f64,
        chamfer: bool,
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        let (name, size_name) = if chamfer {
            ("chamfer", "distance")
        } else {
            ("fillet", "radius")
        };
        let mut picked = edges.to_vec();
        picked.sort_unstable();
        picked.dedup();
        let plural = if picked.len() == 1 { "" } else { "s" };
        let op = format!(
            "{name}({size_name} {size:?}, {} edge{plural})",
            picked.len()
        );
        let fail = |message: String| KernelError {
            op: op.clone(),
            message,
        };
        if !size.is_finite() || size <= 0.0 {
            return Err(fail(format!(
                "{size_name} = {size:?} is not valid. The {size_name} must be a positive finite \
                 number."
            )));
        }
        if picked.is_empty() {
            return Err(fail(format!(
                "no edges given. Select the edges to {name}, e.g. the vertical edges `|Z`."
            )));
        }
        let count = self.edges(shape)?.len();
        if let Some(&bad) = picked.iter().find(|&&i| i >= count) {
            return Err(fail(format!(
                "edge index {bad} is out of range; the shape has {count} edges \
                 (indices 0 to {}).",
                count.saturating_sub(1)
            )));
        }
        let hint = format!(
            "The {size_name} is likely too large for the faces next to the selected edges, or \
             the edges meet at a corner the {name} cannot blend. Try a smaller {size_name} or \
             fewer edges."
        );
        match ffi::bridge::edge_feature(shape.inner(), &picked, size, chamfer, tag) {
            Ok(ptr) => {
                let valid = !ptr.is_null() && ffi::bridge::is_valid(&ptr).unwrap_or(false);
                if valid {
                    Ok(OcctShape(ptr))
                } else {
                    Err(fail(format!(
                        "the result fails BRepCheck_Analyzer (invalid topology or geometry). \
                         {hint}"
                    )))
                }
            }
            Err(e) => Err(occt_err(op.clone(), e, &hint)),
        }
    }
}

fn sub_shapes(shape: &OcctShape, faces: bool) -> Result<Vec<SubShape>, KernelError> {
    let op = if faces { "faces" } else { "edges" };
    let raw =
        ffi::bridge::sub_shapes(shape.inner(), faces).map_err(|e| occt_err(op.into(), e, ""))?;
    Ok(raw
        .into_iter()
        .map(|r| SubShape {
            kind: ffi::KINDS
                .get(usize::from(r.kind))
                .copied()
                .unwrap_or(GeomKind::Other),
            tags: r.tags,
            center: r.center,
            size: r.size,
            radius: (!r.radius.is_nan()).then_some(r.radius),
            normal: r.has_normal.then_some(r.normal),
            direction: r.has_direction.then_some(r.direction),
            axis: r.has_axis.then_some(r.axis),
            bbox: BBox {
                min: r.bbox_min,
                max: r.bbox_max,
            },
        })
        .collect())
}
