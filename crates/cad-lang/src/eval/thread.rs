//! Helical sweep paths (`helix`) and ISO metric threads: `thread(part, "M6", length, ...)`
//! cuts a thread into a part, `threaded_rod("M6", length, ...)` (also `thread("M6", ...)`)
//! is a threaded rod.
//!
//! Construction (axis +Z, thread from z = 0 to L), chosen so that no kernel boolean loses
//! the ridge or the core (T141 research): the ridge is the ISO basic tooth swept along a
//! helix (exact Frenet frame), longer than the thread by one pitch at each end and reaching
//! P/8 into the core and P/16 past the major radius. Core ∪ ridge is trimmed to the major
//! radius by a cylinder whose ends lie past the ridge, then to the thread length by a wider
//! cylinder. The crest is then an exact cylinder that coincides with a shaft of the major
//! diameter. Trimming both at once (a cylinder whose end circles cross the flanks) makes
//! OCCT drop the ridge silently. Every result is checked against the volume of the ISO
//! profile.

use std::f64::consts::{PI, TAU};
use std::rc::Rc;

use cad_kernel::{BooleanOp, Kernel, KernelError, PathSegment, Plane, Segment};

use super::{err, kernel_err, short, Args, Ev, Op, Path3, Value, BOOLEAN_FAULT_HINT};
use crate::LangError;

/// ISO metric sizes M2–M24: (nominal diameter, coarse pitch, fine pitches) in mm.
/// Source: ISO 261:1998, table 1 (general purpose metric screw threads, first and second
/// choice diameters); the coarse pitch is the first one listed for each diameter.
const ISO_METRIC: &[(f64, f64, &[f64])] = &[
    (2.0, 0.4, &[0.25]),
    (2.5, 0.45, &[0.35]),
    (3.0, 0.5, &[0.35]),
    (3.5, 0.6, &[0.35]),
    (4.0, 0.7, &[0.5]),
    (5.0, 0.8, &[0.5]),
    (6.0, 1.0, &[0.75]),
    (8.0, 1.25, &[1.0, 0.75]),
    (10.0, 1.5, &[1.25, 1.0, 0.75]),
    (12.0, 1.75, &[1.5, 1.25, 1.0]),
    (14.0, 2.0, &[1.5, 1.25, 1.0]),
    (16.0, 2.0, &[1.5, 1.0]),
    (18.0, 2.5, &[2.0, 1.5, 1.0]),
    (20.0, 2.5, &[2.0, 1.5, 1.0]),
    (22.0, 2.5, &[2.0, 1.5, 1.0]),
    (24.0, 3.0, &[2.0, 1.5, 1.0]),
];

/// Most turns one thread may have (the kernel time grows with the turns).
const MAX_TURNS: f64 = 500.0;

/// Relative tolerance of the thread volume against the ISO profile formula; the B-spline
/// flanks measure within ~1e-6.
const THREAD_VOLUME_TOL: f64 = 1e-4;

/// An ISO metric thread size.
#[derive(Debug, Clone, Copy)]
struct Size {
    /// Major (nominal) diameter.
    d: f64,
    pitch: f64,
}

/// Every preset as "M6 (1; fine 0.75)", for error messages.
fn presets() -> String {
    ISO_METRIC
        .iter()
        .map(|(d, p, fine)| {
            let fine: Vec<String> = fine.iter().map(|f| short(*f)).collect();
            format!("M{} ({}; fine {})", short(*d), short(*p), fine.join(", "))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Parses "M6" (coarse pitch) or "M8x1" / "M8×1" / "m8 x 1" (fine pitch).
fn parse_size(spec: &str) -> Result<Size, (String, String)> {
    let compact: String = spec.chars().filter(|c| !c.is_whitespace()).collect();
    let usage = format!(
        "Write an ISO metric thread as \"M6\" (coarse pitch) or \"M8x1\" (diameter x pitch). \
         Presets: {}.",
        presets()
    );
    let rest = compact
        .strip_prefix('M')
        .or_else(|| compact.strip_prefix('m'))
        .ok_or_else(|| {
            (
                format!("unknown thread \"{spec}\": only ISO metric threads (M2–M24) exist."),
                usage.clone(),
            )
        })?;
    let (d_text, p_text) = match rest.find(['x', 'X', '×', '*']) {
        Some(i) => {
            let sep = rest[i..].chars().next().map_or(1, char::len_utf8);
            (&rest[..i], Some(&rest[i + sep..]))
        }
        None => (rest, None),
    };
    let number = |t: &str| t.parse::<f64>().ok().filter(|v| v.is_finite());
    let bad = || {
        (
            format!("unknown thread \"{spec}\": it is not of the form \"M<diameter>\" or \"M<diameter>x<pitch>\"."),
            usage.clone(),
        )
    };
    let d = number(d_text).ok_or_else(bad)?;
    let Some(&(_, coarse, fine)) = ISO_METRIC.iter().find(|(nd, ..)| (nd - d).abs() < 1e-9) else {
        return Err((
            format!(
                "unknown thread \"{spec}\": there is no ISO metric preset M{}.",
                short(d)
            ),
            usage,
        ));
    };
    let pitch = match p_text {
        None => coarse,
        Some(t) => {
            let p = number(t).ok_or_else(bad)?;
            if (p - coarse).abs() > 1e-9 && !fine.iter().any(|f| (f - p).abs() < 1e-9) {
                let fine: Vec<String> = fine.iter().map(|f| short(*f)).collect();
                return Err((
                    format!(
                        "unknown thread \"{spec}\": {} is not an ISO metric pitch of M{}.",
                        short(p),
                        short(d)
                    ),
                    format!(
                        "M{} has the coarse pitch {} (\"M{}\") and the fine pitches {}.",
                        short(d),
                        short(coarse),
                        short(d),
                        fine.join(", ")
                    ),
                ));
            }
            p
        }
    };
    Ok(Size { d, pitch })
}

/// ISO 68-1 basic profile of a size: H = √3/2 · P, minor radius r1 = R − 5H/8 (root flat
/// P/4), crest flat P/8 at R, pitch radius R − 3H/8.
struct Profile {
    pitch: f64,
    major: f64,
    minor: f64,
    pitch_radius: f64,
}

impl Profile {
    fn of(s: Size) -> Self {
        let h = 3f64.sqrt() / 2.0 * s.pitch;
        let major = s.d / 2.0;
        Profile {
            pitch: s.pitch,
            major,
            minor: major - 5.0 * h / 8.0,
            pitch_radius: major - 3.0 * h / 8.0,
        }
    }

    /// Axial width of the tooth at radius `r` (3P/4 at the minor radius, P/8 at the major).
    fn width(&self, r: f64) -> f64 {
        3.0 * self.pitch / 4.0 - 2.0 * (30f64).to_radians().tan() * (r - self.minor)
    }

    /// Volume of the thread of length `len` (core and tooth inside the major radius). The
    /// thread is screw-invariant, so every z slab has the same section: per unit length the
    /// tooth fills w(r)/P of the circle of radius r.
    fn volume(&self, len: f64) -> f64 {
        let (p, r1) = (self.pitch, self.minor);
        let k = (30f64).to_radians().tan();
        // ∫ r·w(r) dr with w(r) = 3P/4 + 2k·r1 − 2k·r.
        let f = |r: f64| (3.0 * p / 8.0 + k * r1) * r * r - 2.0 * k * r.powi(3) / 3.0;
        PI * r1 * r1 * len + len / p * TAU * (f(self.major) - f(r1))
    }
}

impl<K: Kernel> Ev<'_, K> {
    /// `helix(pitch, height, radius, lefthand=false, at=[0, 0, 0])`: a sweep path about the
    /// +Z axis through `at`, from `at + [radius, 0, 0]`.
    pub(super) fn helix(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let (pitch, height, radius) = (a.num(0)?, a.num(1)?, a.num(2)?);
        for (i, v) in [(0, pitch), (1, height), (2, radius)] {
            if !(v.is_finite() && v > 0.0) {
                return Err(err(
                    a.arg_pos(i),
                    format!(
                        "the helix {} is {}; it must be a positive number.",
                        a.b.params[i].names[0],
                        short(v)
                    ),
                    "Give a positive pitch (rise per turn), height (along +Z) and radius: \
                     `helix(5, 20, 10)`. For a helix along another axis, sweep along Z and \
                     rotate the solid.",
                ));
            }
        }
        if height / pitch > MAX_TURNS {
            return Err(err(
                a.arg_pos(1),
                format!(
                    "the helix has {} turns (height / pitch); at most {MAX_TURNS} are allowed.",
                    short(height / pitch)
                ),
                "Use a larger pitch or a smaller height.",
            ));
        }
        let base = a.vec3(4)?;
        let seg = PathSegment::Helix {
            base,
            pitch,
            height,
            radius,
            left_hand: a.bool(3)?,
        };
        Ok(Value::Path3(Rc::new(Path3 {
            start: [base[0] + radius, base[1], base[2]],
            segs: vec![seg],
            pos: vec![a.call],
        })))
    }

    /// `thread(part, spec, length, ...)` and `threaded_rod(spec, length, ...)`.
    pub(super) fn thread(&self, a: &Args<K::Shape>, op: Op) -> Result<Value<K::Shape>, LangError> {
        let fname = a.b.names[0];
        let i = usize::from(op == Op::Thread);
        let spec = a.opt_str(i)?.expect("the spec is required");
        let size = parse_size(spec).map_err(|(m, h)| err(a.arg_pos(i), m, h))?;
        let len = a.num(i + 1)?;
        if !(len.is_finite() && len > 0.0) {
            return Err(err(
                a.arg_pos(i + 1),
                format!("the thread length is {}; it must be positive.", short(len)),
                "Give the threaded length along the axis from `at`; for the other direction \
                 use `axis=-Z` (or the axis you need).",
            ));
        }
        if len / size.pitch > MAX_TURNS {
            return Err(err(
                a.arg_pos(i + 1),
                format!(
                    "the thread has {} turns (length / pitch); at most {MAX_TURNS} are \
                     allowed.",
                    short(len / size.pitch)
                ),
                "Thread only the length that needs it, or use modeled=false (a plain \
                 cylinder at the pitch diameter).",
            ));
        }
        let at = a.vec3(i + 2)?;
        let axis = a.vec3(i + 3)?;
        let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if !(n.is_finite() && n > 1e-12) {
            return Err(err(
                a.arg_pos(i + 3),
                "the thread axis is a zero vector.",
                "Give the axis direction, e.g. `axis=Z` or `axis=[1, 0, 0]`.",
            ));
        }
        let axis = [axis[0] / n, axis[1] / n, axis[2] / n];
        let (external, internal) = (a.opt_bool(i + 4)?, a.opt_bool(i + 5)?);
        let external = match (external, internal) {
            (Some(e), Some(int)) if e == int => {
                return Err(err(
                    a.arg_pos(i + 5),
                    format!("`external={e}` and `internal={int}` contradict each other."),
                    "Give only one of them: `external=false` is an internal thread.",
                ))
            }
            (Some(e), _) => e,
            (None, Some(int)) => !int,
            (None, None) => true,
        };
        let modeled = a.bool(i + 6)?;
        let left_hand = a.bool(i + 7)?;
        if op == Op::ThreadRod && !external {
            let pos = a.slot(i + 4).or(a.slot(i + 5)).map_or(a.call, |s| s.1);
            return Err(err(
                pos,
                format!("`{fname}` makes an external thread; an internal thread needs a part."),
                format!(
                    "Cut an internal thread into the part: `nut.thread(\"{spec}\", {}, \
                     external=false)` (the part needs no hole first).",
                    short(len)
                ),
            ));
        }
        let what = format!("`{fname}`");
        let prof = Profile::of(size);
        let k = self.k;
        let ke = |e: KernelError| kernel_err(a.call, &what, e);
        // The rod (external) or the material to remove (external on a part: the groove).
        let groove = op == Op::Thread && external;
        if op == Op::Thread {
            self.thread_fit(a, &what, spec, &prof, len, at, axis, external)?;
        }
        let band = k.make_cylinder(prof.major + prof.pitch, len).map_err(ke)?;
        let tool = if modeled {
            let radial = self.thread_screw(a, &what, &prof, len, left_hand)?;
            let thread = prof.volume(len);
            if groove {
                let v = PI * (prof.major + prof.pitch).powi(2) * len - thread;
                self.boolean_ladder(a.call, &what, BooleanOp::Difference, &band, &radial, |r| {
                    self.check_cut(a.call, &what, &band, &radial, &r)?;
                    self.thread_volume(a, &what, &r, v, thread)?;
                    Ok(r)
                })?
            } else {
                self.boolean_ladder(
                    a.call,
                    &what,
                    BooleanOp::Intersection,
                    &radial,
                    &band,
                    |r| {
                        self.check_intersection(a.call, &what, &radial, &band, &r)?;
                        self.thread_volume(a, &what, &r, thread, thread)?;
                        Ok(r)
                    },
                )?
            }
        } else {
            let pitch_cyl = k.make_cylinder(prof.pitch_radius, len).map_err(ke)?;
            if groove {
                self.boolean_ladder(
                    a.call,
                    &what,
                    BooleanOp::Difference,
                    &band,
                    &pitch_cyl,
                    |r| {
                        self.check_cut(a.call, &what, &band, &pitch_cyl, &r)?;
                        Ok(r)
                    },
                )?
            } else {
                pitch_cyl
            }
        };
        let placed = place(k, &tool, at, axis)
            .and_then(|s| k.tagged(&s, &self.stmt))
            .map_err(ke)?;
        if op == Op::ThreadRod {
            return Ok(Value::Shape(Rc::new(placed)));
        }
        let part = a.shape(0)?;
        let side = if external {
            "An external thread cuts the groove into a shaft of the major diameter (M6: \
             cylinder radius 3) between `at` and `at + length * axis`: put `at` on the shaft \
             axis."
        } else {
            "An internal thread cuts the hole and its groove into the part between `at` and \
             `at + length * axis`: put `at` on the hole axis, in the material."
        };
        self.cut_some(
            a,
            &part,
            &placed,
            "the thread",
            side,
            "The thread cuts the part in two: use a smaller size, or move the thread (`at`) \
             so that material remains around it.",
        )
    }

    /// Error unless the part (parameter 0) fits the thread around its axis, from `at` over
    /// `len`: an external thread needs no material between the major radius R and R + P
    /// (else the groove tool cuts a slot, an eccentric or a shoulder groove), and both kinds
    /// need material between the minor radius r1 and R (else the thread is truncated, or a
    /// hole is too large). Up to two 45° end chamfers of the thread depth h may be missing:
    /// 2·π·R·h². A part with no material in the zone is left to the cut, which reports that
    /// the thread removes nothing.
    #[allow(clippy::too_many_arguments)]
    fn thread_fit(
        &self,
        a: &Args<K::Shape>,
        what: &str,
        spec: &str,
        prof: &Profile,
        len: f64,
        at: [f64; 3],
        axis: [f64; 3],
        external: bool,
    ) -> Result<(), LangError> {
        let k = self.k;
        let ke = |e: KernelError| kernel_err(a.call, what, e);
        let part = a.shape(0)?;
        let (r1, r, p) = (prof.minor, prof.major, prof.pitch);
        let tube = |inner: f64, outer: f64| {
            // A revolved rectangle: no boolean, so a faulty kernel boolean cannot touch it.
            let xz = Plane {
                origin: [0.0; 3],
                x_dir: [1.0, 0.0, 0.0],
                normal: [0.0, -1.0, 0.0],
            };
            let segs = [[outer, 0.0], [outer, len], [inner, len], [inner, 0.0]].map(Segment::Line);
            let tube = k
                .make_profile(&xz, [inner, 0.0], &segs)
                .and_then(|f| k.revolve(&f, [0.0; 3], [0.0, 0.0, 1.0], 360.0))?;
            place(k, &tube, at, axis)
        };
        let tiny = 1e-6 * PI * (r + p).powi(2) * len;
        let hint = format!(
            "{spec} needs a shaft of radius {} (external) or the part's material around a hole \
             of at most radius {} (internal), coaxial with the thread from `at` = [{}] along \
             `axis` for the length {}. Check the radius (cylinder(r, h) takes the radius, \
             not the diameter), `at` (a point on the shaft or hole axis) and the length (a \
             thread up to a larger shoulder must end at it).",
            short(r),
            short(r1),
            at.map(short).join(", "),
            short(len)
        );
        if external {
            let ring = tube(r, r + p).map_err(ke)?;
            if let Some(v) = self.overlap_volume(&part, &ring).filter(|v| *v > tiny) {
                return Err(err(
                    a.call,
                    format!(
                        "{what} in `{}`: the part has material outside the {spec} major radius \
                         {} around the thread axis (volume {} between radius {} and {}), so \
                         the thread would cut a slot or a groove instead of a thread.",
                        self.stmt,
                        short(r),
                        short(v),
                        short(r),
                        short(r + p)
                    ),
                    hint,
                ));
            }
        }
        let zone = tube(r1, r).map_err(ke)?;
        let full = PI * (r * r - r1 * r1) * len;
        let missing_max = 2.0 * PI * r * (r - r1).powi(2);
        let Some(filled) = self.overlap_volume(&part, &zone) else {
            return Ok(());
        };
        // A part that misses the zone entirely is the cut's "removes nothing" error.
        if full - filled <= missing_max + tiny || filled <= tiny {
            return Ok(());
        }
        let reach = (r1 * r1 + filled / (PI * len)).sqrt();
        let message = if external {
            format!(
                "{what} in `{}`: the part does not fill the thread zone between the minor \
                 radius {} and the {spec} major radius {} around the thread axis: on average \
                 it reaches radius {}, so the thread would be truncated.",
                self.stmt,
                short(r1),
                short(r),
                short(reach)
            )
        } else {
            format!(
                "{what} in `{}`: the part has no material in the thread zone between the {spec} \
                 minor radius {} and the major radius {} around the thread axis (filled {} of \
                 {}): the hole is larger than the minor diameter, or the part does not \
                 surround the thread.",
                self.stmt,
                short(r1),
                short(r),
                short(filled),
                short(full)
            )
        };
        Err(err(a.call, message, hint))
    }

    /// Core ∪ ridge of a thread from z = −2P to L + 2P (the ridge from −P to L + P),
    /// trimmed to the major radius.
    fn thread_screw(
        &self,
        a: &Args<K::Shape>,
        what: &str,
        prof: &Profile,
        len: f64,
        left_hand: bool,
    ) -> Result<K::Shape, LangError> {
        let k = self.k;
        let ke = |e: KernelError| kernel_err(a.call, what, e);
        let p = prof.pitch;
        let (ri, ro) = (prof.minor - p / 8.0, prof.major + p / 16.0);
        let corners = [
            [ri, -prof.width(ri) / 2.0],
            [ro, -prof.width(ro) / 2.0],
            [ro, prof.width(ro) / 2.0],
            [ri, prof.width(ri) / 2.0],
        ];
        let segs: Vec<Segment> = corners[1..]
            .iter()
            .chain(std::iter::once(&corners[0]))
            .map(|q| Segment::Line(*q))
            .collect();
        // Axial section on XZ (local x = radius, y = z) at the helix start.
        let xz = Plane {
            origin: [0.0; 3],
            x_dir: [1.0, 0.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        };
        let helix = PathSegment::Helix {
            base: [0.0; 3],
            pitch: p,
            height: len + 2.0 * p,
            radius: prof.major,
            left_hand,
        };
        let ridge = k
            .make_profile(&xz, corners[0], &segs)
            .and_then(|f| k.sweep(&f, [prof.major, 0.0, 0.0], &[helix]))
            .and_then(|s| k.translate(&s, [0.0, 0.0, -p]))
            .map_err(ke)?;
        // The cylinders end past the ridge, and their seams lie midway between the ridge's
        // end faces (which sit at the helix start and end angles), not in their planes.
        let turns = (len + 2.0 * p) / p;
        let seam = (PI + PI * turns.fract()).to_degrees();
        let cylinder = |r: f64, from: f64, to: f64| {
            k.make_cylinder(r, to - from)
                .and_then(|s| k.rotate(&s, [0.0; 3], [0.0, 0.0, 1.0], seam))
                .and_then(|s| k.translate(&s, [0.0, 0.0, from]))
                .map_err(ke)
        };
        let core = cylinder(prof.minor, -2.0 * p, len + 2.0 * p)?;
        let screw = self.boolean_ladder(a.call, what, BooleanOp::Union, &core, &ridge, |r| {
            self.check_union(a.call, what, &core, &ridge, &r, false)?;
            Ok(r)
        })?;
        let trim = cylinder(prof.major, -3.0 * p, len + 3.0 * p)?;
        self.boolean_ladder(a.call, what, BooleanOp::Intersection, &screw, &trim, |r| {
            self.check_intersection(a.call, what, &screw, &trim, &r)?;
            // The tooth reaches p/16 past the major radius until the trim cuts it. The edges
            // of the cut may lie off their exact curve by up to their tolerance (seen: 6.2e-6
            // past the radius at a tolerance of 7.6e-5), up to a tenth of that reach.
            let reach = k
                .metrics(&r)
                .map_err(ke)?
                .bbox
                .max
                .iter()
                .take(2)
                .fold(0.0f64, |m, v| m.max(v.abs()));
            let slack = k.max_tolerance(&r).map_err(ke)?.clamp(1e-7, p / 160.0);
            if reach > prof.major * (1.0 + 1e-6) + slack {
                return Err(err(
                    a.call,
                    format!(
                        "{what} in `{}` gives a wrong solid: trimming the thread to the major \
                         radius {} left material out to {}.",
                        self.stmt,
                        short(prof.major),
                        short(reach)
                    ),
                    BOOLEAN_FAULT_HINT,
                ));
            }
            Ok(r)
        })
    }

    /// Error unless `s` has the volume `want` (within the thread tolerance of `thread`, the
    /// volume of the thread itself).
    fn thread_volume(
        &self,
        a: &Args<K::Shape>,
        what: &str,
        s: &K::Shape,
        want: f64,
        thread: f64,
    ) -> Result<(), LangError> {
        let v = self.volume_at(a.call, what, s)?;
        if (v - want).abs() <= THREAD_VOLUME_TOL * thread {
            return Ok(());
        }
        Err(err(
            a.call,
            format!(
                "{what} in `{}` gives a wrong solid: the thread construction has volume {}, \
                 but the ISO basic profile gives {}. The kernel lost the core or the tooth.",
                self.stmt,
                short(v),
                short(want)
            ),
            BOOLEAN_FAULT_HINT,
        ))
    }
}

/// `s` (built about +Z from the origin) turned so that +Z points along the unit `axis`, then
/// moved to `at`.
fn place<K: Kernel>(
    k: &K,
    s: &K::Shape,
    at: [f64; 3],
    axis: [f64; 3],
) -> Result<K::Shape, KernelError> {
    let turned = if axis[2] > 1.0 - 1e-12 {
        k.translate(s, [0.0; 3])?
    } else if axis[2] < -1.0 + 1e-12 {
        k.rotate(s, [0.0; 3], [1.0, 0.0, 0.0], 180.0)?
    } else {
        // Z × axis, by the angle between them.
        let about = [-axis[1], axis[0], 0.0];
        k.rotate(
            s,
            [0.0; 3],
            about,
            axis[2].clamp(-1.0, 1.0).acos().to_degrees(),
        )?
    };
    k.translate(&turned, at)
}
