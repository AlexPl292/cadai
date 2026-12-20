//! Bare statements: `expect(part, volume=, area=, mass=, bbox=, tol=)` checks measured values
//! against the drawing; `material(part, "steel")` sets the density for the mass.

use std::rc::Rc;

use cad_core::select::Entity;
use cad_kernel::{DistPart, GeomKind, Kernel, SubShape};

use super::{err, kernel_err, suggest, Ev, Value};
use crate::{Arg, Check, Expr, ExprKind, LangError, Pos};

/// Default relative tolerance of `expect` (0.1 %).
pub(super) const DEFAULT_TOL: f64 = 0.001;

/// Keywords of `expect`.
const EXPECT_KEYS: &[&str] = &["volume", "area", "mass", "bbox", "tol"];

/// Material densities in g/cm³ with their name forms (lower case, letters and digits only).
/// Source: the SOLIDWORKS material library, the values the ModelMania drawings cite
/// (`bench/modelmania/*/task.md`); PLA: NatureWorks Ingeo 4043D data sheet (1.24 g/cm³).
const MATERIALS: &[(&str, f64, &[&str])] = &[
    (
        "steel (plain carbon steel)",
        7.8,
        &["steel", "plaincarbonsteel", "carbonsteel"],
    ),
    ("AISI 1020", 7.9, &["aisi1020", "steel1020", "1020steel"]),
    (
        "AISI 304 (stainless steel)",
        8.0,
        &["aisi304", "stainlesssteel", "stainless", "ss304"],
    ),
    (
        "aluminium 6061",
        2.7,
        &[
            "aluminium6061",
            "aluminum6061",
            "aluminium6061t6",
            "aluminum6061t6",
            "6061",
            "6061t6",
            "al6061",
            "aluminium",
            "aluminum",
        ],
    ),
    ("ABS", 1.02, &["abs"]),
    ("PLA", 1.24, &["pla"]),
];

/// A `mass=` check: measured once the material is known (after the last statement).
pub(super) struct MassCheck {
    pub pos: Pos,
    /// Volume of the part in mm³.
    pub volume: f64,
    pub expected: f64,
    pub tol: f64,
}

/// What a bare statement adds to the model.
pub(super) enum Bare {
    Expect {
        checks: Vec<Check>,
        mass: Option<MassCheck>,
    },
    /// Density in g/cm³.
    Material(f64),
}

/// A bare statement's function name, receiver and arguments.
fn parts(e: &Expr) -> (&str, Option<&Expr>, &[Arg]) {
    match &e.kind {
        ExprKind::Call { name, args } => (name, None, args),
        ExprKind::Method { recv, name, args } => (name, Some(recv), args),
        _ => unreachable!("the parser makes a bare statement from a call"),
    }
}

/// Density of the material `name` in g/cm³.
fn material_density(name: &str) -> Option<f64> {
    let key: String = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    MATERIALS
        .iter()
        .find(|(_, _, names)| names.contains(&key.as_str()))
        .map(|(_, d, _)| *d)
}

fn known_materials() -> String {
    MATERIALS
        .iter()
        .map(|(n, d, _)| format!("{n} {d}"))
        .collect::<Vec<_>>()
        .join(", ")
}

impl<K: Kernel> Ev<'_, K> {
    /// Evaluates the bare statement `e` (an `expect` or `material` call).
    pub(super) fn bare(&self, e: &Expr) -> Result<Bare, LangError> {
        let (name, recv, args) = parts(e);
        let mut positional: Vec<(Value<K::Shape>, Pos)> = Vec::new();
        if let Some(r) = recv {
            positional.push((self.eval(r)?, r.pos));
        }
        let mut keywords: Vec<(&str, Value<K::Shape>, Pos)> = Vec::new();
        for a in args {
            let v = self.eval(&a.value)?;
            match &a.keyword {
                None if !keywords.is_empty() => {
                    return Err(err(
                        a.pos,
                        "a positional argument after a keyword argument.",
                        "Put positional arguments first.",
                    ))
                }
                None => positional.push((v, a.value.pos)),
                Some(k) => {
                    if keywords.iter().any(|(n, _, _)| n == k) {
                        return Err(err(
                            a.pos,
                            format!("`{k}=` is given twice."),
                            "Give each keyword once.",
                        ));
                    }
                    keywords.push((k, v, a.pos));
                }
            }
        }
        if name.eq_ignore_ascii_case("expect") {
            let first =
                recv.or_else(|| args.iter().find(|a| a.keyword.is_none()).map(|a| &a.value));
            let label = match first.map(|f| &f.kind) {
                Some(ExprKind::Call { name, .. } | ExprKind::Method { name, .. })
                    if name.eq_ignore_ascii_case("distance") =>
                {
                    "distance"
                }
                _ => "value",
            };
            self.expect(e.pos, label, positional, keywords)
        } else {
            material(e.pos, positional, keywords)
        }
    }

    /// `expect(...)`; `label` names a number value in the report (`distance` or `value`).
    fn expect(
        &self,
        at: Pos,
        label: &str,
        positional: Vec<(Value<K::Shape>, Pos)>,
        keywords: Vec<(&str, Value<K::Shape>, Pos)>,
    ) -> Result<Bare, LangError> {
        let usage = "Usage: `expect(part, volume=V, area=A, mass=M, bbox=[dx, dy, dz], \
                     tol=0.001)` with at least one quantity, or `expect(distance(a, b), 30)` \
                     for one number; tol is relative (0.001 = 0.1 %).";
        let mut positional = positional.into_iter();
        let Some((target, tpos)) = positional.next() else {
            return Err(err(at, "`expect` needs the part to check.", usage));
        };
        if let Value::Num(measured) = target {
            return expect_number(at, label, measured, positional.collect(), &keywords, usage);
        }
        if let Value::Printability(report) = &target {
            return super::printability::expect_printability(
                at,
                report,
                positional.collect(),
                &keywords,
            );
        }
        let Value::Shape(shape) = target else {
            return Err(err(
                tpos,
                format!(
                    "`expect` checks a shape, but this is {}.",
                    target.type_name()
                ),
                usage,
            ));
        };
        if let Some((_, p)) = positional.next() {
            return Err(err(
                p,
                "`expect` takes one positional argument, the part.",
                usage,
            ));
        }
        for (k, _, p) in &keywords {
            if !EXPECT_KEYS.contains(k) {
                let hint = match suggest(k, EXPECT_KEYS.iter().copied()) {
                    Some(s) => format!("Did you mean `{s}=`? {usage}"),
                    None => usage.to_string(),
                };
                return Err(err(*p, format!("`expect` has no keyword `{k}=`."), hint));
            }
        }
        let number = |key: &str| -> Result<Option<(f64, Pos)>, LangError> {
            match keywords.iter().find(|(k, _, _)| *k == key) {
                None => Ok(None),
                Some((_, Value::Num(n), p)) if n.is_finite() => Ok(Some((*n, *p))),
                Some((_, v, p)) => Err(err(
                    *p,
                    format!("`{key}=` must be a number, but it is {}.", v.type_name()),
                    usage,
                )),
            }
        };
        let tol = tolerance(number("tol")?)?;
        let bbox = match keywords.iter().find(|(k, _, _)| *k == "bbox") {
            None => None,
            Some((_, Value::Vector(v), _)) if v.len() == 3 && v.iter().all(|x| x.is_finite()) => {
                Some([v[0], v[1], v[2]])
            }
            Some((_, v, p)) => {
                return Err(err(
                    *p,
                    format!(
                        "`bbox=` takes the 3 sizes [dx, dy, dz], but it is {}{}.",
                        v.type_name(),
                        match v {
                            Value::Vector(v) => format!(" of {} numbers", v.len()),
                            _ => String::new(),
                        }
                    ),
                    "Write the overall sizes along X, Y and Z: `bbox=[80, 50, 12]`.",
                ))
            }
        };
        let volume = number("volume")?;
        let area = number("area")?;
        let mass = number("mass")?;
        if volume.is_none() && area.is_none() && mass.is_none() && bbox.is_none() {
            return Err(err(at, "`expect` names no quantity to check.", usage));
        }
        let m = self
            .k
            .metrics(&shape)
            .map_err(|e| kernel_err(at, "measuring the part of `expect`", e))?;
        let check = |quantity: &str, measured: f64, expected: f64| Check {
            pos: at,
            quantity: quantity.to_string(),
            measured,
            expected,
            tol,
        };
        let mut checks = Vec::new();
        if let Some((v, _)) = volume {
            checks.push(check("volume", m.volume, v));
        }
        if let Some((a, _)) = area {
            checks.push(check("area", m.area, a));
        }
        if let Some(b) = bbox {
            for (i, axis) in ["x", "y", "z"].iter().enumerate() {
                let size = m.bbox.max[i] - m.bbox.min[i];
                checks.push(check(&format!("bbox {axis}"), size, b[i]));
            }
        }
        Ok(Bare::Expect {
            checks,
            mass: mass.map(|(expected, _)| MassCheck {
                pos: at,
                volume: m.volume,
                expected,
                tol,
            }),
        })
    }
}

/// The relative tolerance from a `tol=` value and its position (default [`DEFAULT_TOL`]).
pub(super) fn tolerance(tol: Option<(f64, Pos)>) -> Result<f64, LangError> {
    match tol {
        None => Ok(DEFAULT_TOL),
        Some((t, _)) if t > 0.0 => Ok(t),
        Some((t, p)) => Err(err(
            p,
            format!("`tol=` must be greater than 0, got {t}."),
            "tol is relative: 0.001 = 0.1 %, 0.01 = 1 %.",
        )),
    }
}

/// `expect(value, expected, tol=)` on a number: one check named `label`.
fn expect_number<S>(
    at: Pos,
    label: &str,
    measured: f64,
    rest: Vec<(Value<S>, Pos)>,
    keywords: &[(&str, Value<S>, Pos)],
    usage: &str,
) -> Result<Bare, LangError> {
    let mut rest = rest.into_iter();
    let expected = match rest.next() {
        None => {
            return Err(err(
                at,
                "`expect` on a number needs the expected value: `expect(distance(a, b), 30)`.",
                format!("To check a shape, give the shape: `expect(part, volume=...)`. {usage}"),
            ))
        }
        Some((Value::Num(n), _)) if n.is_finite() => n,
        Some((v, p)) => {
            return Err(err(
                p,
                format!(
                    "the expected value must be a number, but this is {}.",
                    v.type_name()
                ),
                "Write the drawing's dimension: `expect(distance(a, b), 30)`.",
            ))
        }
    };
    if let Some((_, p)) = rest.next() {
        return Err(err(
            p,
            "`expect` on a number takes the value and the expected value.",
            usage,
        ));
    }
    let mut tol = None;
    for (k, v, p) in keywords {
        match (*k, v) {
            ("tol", Value::Num(t)) if t.is_finite() => tol = Some((*t, *p)),
            ("tol", v) => {
                return Err(err(
                    *p,
                    format!("`tol=` must be a number, but it is {}.", v.type_name()),
                    usage,
                ))
            }
            _ if !EXPECT_KEYS.contains(k) => {
                let hint = match suggest(k, EXPECT_KEYS.iter().copied()) {
                    Some(s) => format!("Did you mean `{s}=`? {usage}"),
                    None => usage.to_string(),
                };
                return Err(err(*p, format!("`expect` has no keyword `{k}=`."), hint));
            }
            _ => {
                return Err(err(
                    *p,
                    format!(
                        "`{k}=` checks a shape, but this `expect` checks a number; only `tol=` \
                         applies."
                    ),
                    format!(
                        "Check the number with `expect(value, expected, tol=0.001)`, or the \
                         shape with `expect(part, {k}=...)`."
                    ),
                ))
            }
        }
    }
    Ok(Bare::Expect {
        checks: vec![Check {
            pos: at,
            quantity: label.to_string(),
            measured,
            expected,
            tol: tolerance(tol)?,
        }],
        mass: None,
    })
}

/// Usage line of `distance`.
const DISTANCE_USAGE: &str = "Usage: `distance(a, b)` or `a.distance(b)`; a and b are parts, \
     single faces or edges (`part.face(\">X\")`, `part.edge(type=\"circle\", max_x=30)`) or \
     points [x, y, z].";

/// One argument of `distance`.
enum Target<S> {
    Whole(Rc<S>),
    /// A face or edge, with its datum if it has one.
    Sub(Rc<S>, DistPart, Option<Datum>),
    Point([f64; 3]),
}

/// The reference a drawing dimension measures from: a plane (planar face) or an axis (hole
/// or boss: a full cylinder face or a full circle edge).
enum Datum {
    Plane { at: [f64; 3], normal: [f64; 3] },
    Axis { at: [f64; 3], dir: [f64; 3] },
}

fn datum(s: &SubShape) -> Option<Datum> {
    match s.kind {
        GeomKind::Plane => s.normal.map(|normal| Datum::Plane {
            at: s.center,
            normal,
        }),
        // Only a full turn has its centre of mass on the axis; an arc or a fillet face
        // (a partial cylinder) has it off the axis and is measured by its surface.
        GeomKind::Cylinder | GeomKind::Circle => match (s.origin, s.axis) {
            (Some(at), Some(dir))
                if cross_len(sub(s.center, at), dir) <= 1e-6 * s.radius.unwrap_or(1.0).max(1.0) =>
            {
                Some(Datum::Axis { at, dir })
            }
            _ => None,
        },
        _ => None,
    }
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross_len(a: [f64; 3], b: [f64; 3]) -> f64 {
    let c = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    dot(c, c).sqrt()
}

/// Sine (or cosine) below this counts as parallel (perpendicular).
const ANGLE_EPS: f64 = 1e-7;
/// Axes closer than this are coaxial (mm).
const COAXIAL_EPS: f64 = 1e-7;

/// The drawing distance between two datums: parallel planes, parallel non-coaxial axes, or an
/// axis parallel to a plane. `None` if no such rule applies.
fn datum_distance(a: &Datum, b: &Datum) -> Option<f64> {
    match (a, b) {
        (Datum::Plane { at: p, normal: n }, Datum::Plane { at: q, normal: m }) => {
            (cross_len(*n, *m) < ANGLE_EPS).then(|| dot(*n, sub(*q, *p)).abs())
        }
        (Datum::Axis { at: p, dir: d }, Datum::Axis { at: q, dir: e }) => {
            let gap = cross_len(sub(*q, *p), *d);
            (cross_len(*d, *e) < ANGLE_EPS && gap > COAXIAL_EPS).then_some(gap)
        }
        (Datum::Axis { at: p, dir: d }, Datum::Plane { at: q, normal: n })
        | (Datum::Plane { at: q, normal: n }, Datum::Axis { at: p, dir: d }) => {
            (dot(*d, *n).abs() < ANGLE_EPS).then(|| dot(*n, sub(*p, *q)).abs())
        }
    }
}

impl<K: Kernel> Ev<'_, K> {
    /// `distance(a, b)` or `a.distance(b)`: the distance a drawing dimension means between two
    /// shapes, single faces or edges, or points.
    pub(super) fn distance(
        &self,
        recv: Option<(Value<K::Shape>, Pos)>,
        args: &[Arg],
        pos: Pos,
    ) -> Result<Value<K::Shape>, LangError> {
        let mut items: Vec<(Value<K::Shape>, Pos)> = recv.into_iter().collect();
        for a in args {
            if let Some(k) = &a.keyword {
                return Err(err(
                    a.pos,
                    format!("`distance` has no keyword `{k}=`."),
                    DISTANCE_USAGE,
                ));
            }
            items.push((self.eval(&a.value)?, a.pos));
        }
        if items.len() != 2 {
            return Err(err(
                pos,
                format!(
                    "`distance` measures between two things, but got {} argument{}.",
                    items.len(),
                    if items.len() == 1 { "" } else { "s" }
                ),
                DISTANCE_USAGE,
            ));
        }
        let b = self.target(items.pop().expect("two items"))?;
        let a = self.target(items.pop().expect("two items"))?;
        if let (Target::Sub(_, _, Some(da)), Target::Sub(_, _, Some(db))) = (&a, &b) {
            if let Some(d) = datum_distance(da, db) {
                return Ok(Value::Num(d));
            }
        }
        let kernel = |e| kernel_err(pos, "`distance`", e);
        let part = |t: Target<K::Shape>| -> Result<(Rc<K::Shape>, DistPart), LangError> {
            Ok(match t {
                Target::Whole(s) => (s, DistPart::Whole),
                Target::Sub(s, p, _) => (s, p),
                Target::Point(p) => (
                    Rc::new(self.k.make_vertex(p).map_err(kernel)?),
                    DistPart::Whole,
                ),
            })
        };
        let (sa, pa) = part(a)?;
        let (sb, pb) = part(b)?;
        self.k
            .min_distance(&sa, pa, &sb, pb)
            .map(Value::Num)
            .map_err(kernel)
    }

    fn target(&self, (v, p): (Value<K::Shape>, Pos)) -> Result<Target<K::Shape>, LangError> {
        match v {
            Value::Shape(s) => Ok(Target::Whole(s)),
            Value::Vector(v) if v.len() == 3 && v.iter().all(|x| x.is_finite()) => {
                Ok(Target::Point([v[0], v[1], v[2]]))
            }
            Value::Selection(sel, src) => {
                if sel.items.len() != 1 {
                    let (one, kind) = match sel.entity {
                        Entity::Face => ("face", "faces"),
                        Entity::Edge => ("edge", "edges"),
                    };
                    return Err(err(
                        p,
                        format!(
                            "`distance` needs one {one}, but this selection has {} {kind}; \
                             the distance between them is ambiguous.",
                            sel.items.len()
                        ),
                        format!(
                            "Pick exactly one with `part.{one}(...)` and a narrower filter \
                             (e.g. \">X\", max_x=30, created_by=hole)."
                        ),
                    ));
                }
                let part = match sel.entity {
                    Entity::Face => DistPart::Face(sel.indices[0]),
                    Entity::Edge => DistPart::Edge(sel.indices[0]),
                };
                Ok(Target::Sub(src, part, datum(&sel.items[0])))
            }
            v => Err(err(
                p,
                format!(
                    "`distance` measures between parts, single faces or edges, or points, \
                     but this is {}{}.",
                    v.type_name(),
                    match &v {
                        Value::Vector(v) => format!(" of {} numbers", v.len()),
                        _ => String::new(),
                    }
                ),
                DISTANCE_USAGE,
            )),
        }
    }
}

/// `material(part, "name")` or `material(part, density=d, unit="g/cm3")`; the part is
/// optional.
fn material<S>(
    at: Pos,
    positional: Vec<(Value<S>, Pos)>,
    keywords: Vec<(&str, Value<S>, Pos)>,
) -> Result<Bare, LangError> {
    let usage = format!(
        "Usage: `material(result, \"steel\")` or `material(result, density=7.85)` (g/cm3; \
         unit=\"kg/m3\" for kg/m³). Known materials (g/cm3): {}.",
        known_materials()
    );
    let mut items = positional.into_iter().peekable();
    if matches!(items.peek(), Some((Value::Shape(_), _))) {
        items.next();
    }
    let name = match items.next() {
        None => None,
        Some((Value::Str(s), p)) => Some((s, p)),
        Some((v, p)) => {
            return Err(err(
                p,
                format!(
                    "`material` takes a material name, but this is {}.",
                    v.type_name()
                ),
                usage,
            ))
        }
    };
    if let Some((_, p)) = items.next() {
        return Err(err(p, "`material` takes the part and one name.", usage));
    }
    let mut density = None;
    let mut unit = None;
    for (k, v, p) in keywords {
        match (k, v) {
            ("density", Value::Num(d)) => density = Some((d, p)),
            ("unit", Value::Str(u)) => unit = Some((u, p)),
            ("density" | "unit", v) => {
                return Err(err(
                    p,
                    format!(
                        "`{k}=` must be {}, but it is {}.",
                        if k == "density" {
                            "a number"
                        } else {
                            "a string"
                        },
                        v.type_name()
                    ),
                    usage,
                ))
            }
            _ => {
                let hint = match suggest(k, ["density", "unit"]) {
                    Some(s) => format!("Did you mean `{s}=`? {usage}"),
                    None => usage.clone(),
                };
                return Err(err(p, format!("`material` has no keyword `{k}=`."), hint));
            }
        }
    }
    match (name, density) {
        (Some(_), Some((_, p))) => Err(err(
            p,
            "`material` takes a name or `density=`, not both.",
            "Drop the name to use your own density, or drop `density=`.",
        )),
        (None, None) => Err(err(
            at,
            "`material` needs a material name or `density=`.",
            usage,
        )),
        (Some((n, p)), None) => {
            if let Some((_, up)) = unit {
                return Err(err(
                    up,
                    "`unit=` goes with `density=`; a named material has its density.",
                    "Drop `unit=`.",
                ));
            }
            material_density(&n).map(Bare::Material).ok_or_else(|| {
                err(
                    p,
                    format!("unknown material `{n}`."),
                    format!(
                        "Known materials (g/cm3): {}. Or give the density: \
                         `material(result, density=7.85)`.",
                        known_materials()
                    ),
                )
            })
        }
        (None, Some((d, p))) => {
            let factor = match unit.as_ref().map(|(u, p)| (u.to_lowercase(), *p)) {
                None => 1.0,
                Some((u, _)) if matches!(u.as_str(), "g/cm3" | "g/cm^3" | "g/cm³" | "g/cc") => 1.0,
                Some((u, _)) if matches!(u.as_str(), "kg/m3" | "kg/m^3" | "kg/m³") => 1e-3,
                Some((u, up)) => {
                    return Err(err(
                        up,
                        format!("unknown density unit `{u}`."),
                        "Use unit=\"g/cm3\" (the default) or unit=\"kg/m3\".",
                    ))
                }
            };
            if !(d.is_finite() && d > 0.0) {
                return Err(err(
                    p,
                    format!("`density=` must be greater than 0, got {d}."),
                    "Steel is 7.85 g/cm3, aluminium 2.7, ABS 1.02.",
                ));
            }
            Ok(Bare::Material(d * factor))
        }
    }
}

/// Error for an `expect` or `material` call used as a value.
pub(super) fn not_a_value(name: &str, pos: Pos) -> LangError {
    err(
        pos,
        format!("`{name}(...)` is a statement on its own line, not a value."),
        format!(
            "Write it alone on a line, without `name =`: `{}`.",
            if name.eq_ignore_ascii_case("material") {
                "material(result, \"steel\")"
            } else {
                "expect(result, volume=1000)"
            }
        ),
    )
}
