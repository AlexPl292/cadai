//! Bare statements: `expect(part, volume=, area=, mass=, bbox=, tol=)` checks measured values
//! against the drawing; `material(part, "steel")` sets the density for the mass.

use cad_kernel::Kernel;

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
            self.expect(e.pos, positional, keywords)
        } else {
            material(e.pos, positional, keywords)
        }
    }

    fn expect(
        &self,
        at: Pos,
        positional: Vec<(Value<K::Shape>, Pos)>,
        keywords: Vec<(&str, Value<K::Shape>, Pos)>,
    ) -> Result<Bare, LangError> {
        let usage = "Usage: `expect(part, volume=V, area=A, mass=M, bbox=[dx, dy, dz], \
                     tol=0.001)` with at least one quantity; tol is relative (0.001 = 0.1 %).";
        let mut positional = positional.into_iter();
        let Some((target, tpos)) = positional.next() else {
            return Err(err(at, "`expect` needs the part to check.", usage));
        };
        if let Value::Num(_) = target {
            todo!("T149 number form of expect")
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
        let tol = match number("tol")? {
            None => DEFAULT_TOL,
            Some((t, _)) if t > 0.0 => t,
            Some((t, p)) => {
                return Err(err(
                    p,
                    format!("`tol=` must be greater than 0, got {t}."),
                    "tol is relative: 0.001 = 0.1 %, 0.01 = 1 %.",
                ))
            }
        };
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

impl<K: Kernel> Ev<'_, K> {
    /// `distance(a, b)` or `a.distance(b)`: the distance a drawing dimension means between two
    /// shapes, single faces or edges, or points.
    pub(super) fn distance(
        &self,
        _recv: Option<(Value<K::Shape>, Pos)>,
        _args: &[Arg],
        _pos: Pos,
    ) -> Result<Value<K::Shape>, LangError> {
        todo!("T149 distance")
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
