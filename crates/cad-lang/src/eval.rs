//! Evaluator: runs a parsed program against a `Kernel`.

use std::rc::Rc;

use cad_core::select::{self, Entity, Filter, Selection, Step};
use cad_kernel::{Kernel, KernelError};

use crate::{Arg, BinOp, Expr, ExprKind, LangError, Model, Pos, Program};

enum Value<S> {
    Num(f64),
    Bool(bool),
    Str(String),
    Vector(Vec<f64>),
    Shape(Rc<S>),
    /// Picked faces or edges and the shape they were picked from.
    Selection(Rc<Selection>, Rc<S>),
}

impl<S> Clone for Value<S> {
    fn clone(&self) -> Self {
        match self {
            Value::Num(n) => Value::Num(*n),
            Value::Bool(b) => Value::Bool(*b),
            Value::Str(s) => Value::Str(s.clone()),
            Value::Vector(v) => Value::Vector(v.clone()),
            Value::Shape(s) => Value::Shape(Rc::clone(s)),
            Value::Selection(s, src) => Value::Selection(Rc::clone(s), Rc::clone(src)),
        }
    }
}

impl<S> Value<S> {
    fn type_name(&self) -> &'static str {
        match self {
            Value::Num(_) => "a number",
            Value::Bool(_) => "true/false",
            Value::Str(_) => "a string",
            Value::Vector(_) => "a vector",
            Value::Shape(_) => "a shape",
            Value::Selection(..) => "a selection",
        }
    }
}

fn err(pos: Pos, message: impl Into<String>, hint: impl Into<String>) -> LangError {
    LangError {
        line: pos.line,
        col: pos.col,
        message: message.into(),
        hint: hint.into(),
    }
}

// ---- built-in functions -----------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Num,
    Bool,
    Vec3,
    Shape,
    /// A number, or a vector that stands for this and the following numeric parameters.
    NumOrVec3,
    /// A selection of edges of the shape in parameter 0.
    Edges,
}

#[derive(Clone, Copy)]
enum Default {
    Required,
    Num(f64),
    Bool(bool),
    Vec3([f64; 3]),
}

struct Param {
    /// Canonical name first, then aliases.
    names: &'static [&'static str],
    kind: Kind,
    default: Default,
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Box,
    Cylinder,
    Cone,
    Sphere,
    Move,
    Rotate,
    Union,
    Difference,
    Intersection,
    Fillet,
    Chamfer,
    Sqrt,
    Abs,
    Min,
    Max,
}

struct Builtin {
    /// Canonical name first, then aliases. Lookup is case-insensitive.
    names: &'static [&'static str],
    params: &'static [Param],
    op: Op,
}

const fn p(names: &'static [&'static str], kind: Kind, default: Default) -> Param {
    Param {
        names,
        kind,
        default,
    }
}

const REQ: Default = Default::Required;
const CENTER: Param = p(&["center", "centered"], Kind::Bool, Default::Bool(false));
const SHAPE: Param = p(&["shape", "part"], Kind::Shape, REQ);
const EDGES: Param = p(&["edges", "edge", "selection"], Kind::Edges, REQ);
const AB: &[Param] = &[
    p(&["a", "shape", "part"], Kind::Shape, REQ),
    p(&["b", "tool", "other"], Kind::Shape, REQ),
];

const BUILTINS: &[Builtin] = &[
    Builtin {
        names: &["box", "cube", "cuboid"],
        params: &[
            p(&["dx", "length", "l", "x"], Kind::Num, REQ),
            p(&["dy", "width", "w", "y"], Kind::Num, REQ),
            p(&["dz", "height", "h", "z"], Kind::Num, REQ),
            CENTER,
        ],
        op: Op::Box,
    },
    Builtin {
        names: &["cylinder", "cyl"],
        params: &[
            p(&["r", "radius"], Kind::Num, REQ),
            p(&["h", "height"], Kind::Num, REQ),
            CENTER,
        ],
        op: Op::Cylinder,
    },
    Builtin {
        names: &["cone", "frustum"],
        params: &[
            p(
                &["r1", "radius_bottom", "bottom_radius", "r_bottom"],
                Kind::Num,
                REQ,
            ),
            p(&["r2", "radius_top", "top_radius", "r_top"], Kind::Num, REQ),
            p(&["h", "height"], Kind::Num, REQ),
            CENTER,
        ],
        op: Op::Cone,
    },
    Builtin {
        names: &["sphere", "ball"],
        params: &[p(&["r", "radius"], Kind::Num, REQ)],
        op: Op::Sphere,
    },
    Builtin {
        names: &["move", "translate", "moved", "translated"],
        params: &[
            SHAPE,
            p(&["x", "dx", "offset", "by"], Kind::NumOrVec3, REQ),
            p(&["y", "dy"], Kind::Num, Default::Num(0.0)),
            p(&["z", "dz"], Kind::Num, Default::Num(0.0)),
        ],
        op: Op::Move,
    },
    Builtin {
        names: &["rotate", "rotated", "rot"],
        params: &[
            SHAPE,
            p(&["angle", "deg", "degrees"], Kind::Num, REQ),
            p(
                &["axis", "dir", "direction"],
                Kind::Vec3,
                Default::Vec3([0.0, 0.0, 1.0]),
            ),
            p(
                &["origin", "center", "about", "point"],
                Kind::Vec3,
                Default::Vec3([0.0, 0.0, 0.0]),
            ),
        ],
        op: Op::Rotate,
    },
    Builtin {
        names: &["union", "fuse", "add", "join"],
        params: AB,
        op: Op::Union,
    },
    Builtin {
        names: &["difference", "cut", "subtract", "sub", "minus"],
        params: AB,
        op: Op::Difference,
    },
    Builtin {
        names: &["intersection", "intersect", "common"],
        params: AB,
        op: Op::Intersection,
    },
    Builtin {
        names: &["fillet", "round", "rounded", "filleted"],
        params: &[SHAPE, EDGES, p(&["radius", "r"], Kind::Num, REQ)],
        op: Op::Fillet,
    },
    Builtin {
        names: &["chamfer", "bevel", "chamfered"],
        params: &[
            SHAPE,
            EDGES,
            p(&["distance", "d", "length", "size"], Kind::Num, REQ),
        ],
        op: Op::Chamfer,
    },
    Builtin {
        names: &["sqrt"],
        params: &[p(&["x"], Kind::Num, REQ)],
        op: Op::Sqrt,
    },
    Builtin {
        names: &["abs"],
        params: &[p(&["x"], Kind::Num, REQ)],
        op: Op::Abs,
    },
    Builtin {
        names: &["min"],
        params: &[p(&["a"], Kind::Num, REQ), p(&["b"], Kind::Num, REQ)],
        op: Op::Min,
    },
    Builtin {
        names: &["max"],
        params: &[p(&["a"], Kind::Num, REQ), p(&["b"], Kind::Num, REQ)],
        op: Op::Max,
    },
];

const CONSTANTS: &[&str] = &["pi", "X", "Y", "Z", "true", "false", "True", "False"];

fn constant<S>(name: &str) -> Option<Value<S>> {
    Some(match name {
        "pi" => Value::Num(std::f64::consts::PI),
        "X" => Value::Vector(vec![1.0, 0.0, 0.0]),
        "Y" => Value::Vector(vec![0.0, 1.0, 0.0]),
        "Z" => Value::Vector(vec![0.0, 0.0, 1.0]),
        "true" | "True" => Value::Bool(true),
        "false" | "False" => Value::Bool(false),
        _ => return None,
    })
}

fn find_builtin(name: &str) -> Option<&'static Builtin> {
    let lower = name.to_lowercase();
    BUILTINS.iter().find(|b| b.names.contains(&lower.as_str()))
}

fn signature(b: &Builtin) -> String {
    let params: Vec<String> = b
        .params
        .iter()
        .map(|p| match p.default {
            Default::Required => p.names[0].to_string(),
            Default::Num(n) => format!("{}={n}", p.names[0]),
            Default::Bool(v) => format!("{}={v}", p.names[0]),
            Default::Vec3(v) => format!("{}=[{}, {}, {}]", p.names[0], v[0], v[1], v[2]),
        })
        .collect();
    format!("{}({})", b.names[0], params.join(", "))
}

fn known_functions() -> String {
    let names: Vec<&str> = BUILTINS
        .iter()
        .map(|b| b.names[0])
        .chain(SELECTORS.iter().map(|(n, _, _)| *n))
        .collect();
    names.join(", ")
}

/// Selector functions: name, what they pick, whether exactly one item must match.
const SELECTORS: &[(&str, Entity, bool)] = &[
    ("faces", Entity::Face, false),
    ("edges", Entity::Edge, false),
    ("face", Entity::Face, true),
    ("edge", Entity::Edge, true),
];

const SELECTOR_KEYWORDS: &[&str] = &[
    "type",
    "created_by",
    "radius",
    "min_radius",
    "max_radius",
    "min_length",
    "max_length",
    "min_area",
    "max_area",
    "min_x",
    "max_x",
    "min_y",
    "max_y",
    "min_z",
    "max_z",
];

fn selector_usage(fname: &str) -> String {
    format!(
        "Usage: `part.{fname}(\">Z\", \"%CIRCLE\", type=\"circle\", created_by=bore, \
         radius=3, min_radius=, max_radius=, min_length= / min_area=, max_length= / \
         max_area=, min_x=, max_x=, min_y=, max_y=, min_z=, max_z=)`; all filters must hold."
    )
}

/// Levenshtein distance over characters.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != *cb);
            cur.push(sub.min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// The closest candidate within a small edit distance, if any.
fn suggest<'a>(name: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let lower = name.to_lowercase();
    let limit = if lower.chars().count() <= 3 { 1 } else { 2 };
    candidates
        .into_iter()
        .map(|c| (distance(&lower, &c.to_lowercase()), c))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

// ---- evaluation -------------------------------------------------------------------------

struct Ev<'k, K: Kernel> {
    k: &'k K,
    env: Vec<(String, Value<K::Shape>)>,
    /// Name of the statement being evaluated. Primitives it creates carry it as their tag,
    /// so `created_by=<name>` selects their faces and edges later.
    stmt: String,
}

pub(crate) fn run<K: Kernel>(k: &K, program: &Program) -> Result<Model<K::Shape>, LangError> {
    let mut ev = Ev {
        k,
        env: Vec::new(),
        stmt: String::new(),
    };
    for stmt in &program.statements {
        ev.stmt.clone_from(&stmt.name);
        if CONSTANTS.contains(&stmt.name.as_str()) {
            return Err(err(
                stmt.pos,
                format!(
                    "`{}` is a built-in constant and cannot be assigned.",
                    stmt.name
                ),
                "Choose another name.",
            ));
        }
        let v = ev.eval(&stmt.value)?;
        match ev.env.iter_mut().find(|(n, _)| *n == stmt.name) {
            Some(slot) => slot.1 = v,
            None => ev.env.push((stmt.name.clone(), v)),
        }
    }
    let is_shape = |name: &str| {
        ev.env
            .iter()
            .any(|(n, v)| n == name && matches!(v, Value::Shape(_)))
    };
    let result_name = if let Some((_, v)) = ev.env.iter().find(|(n, _)| n == "result") {
        if !matches!(v, Value::Shape(_)) {
            let pos = program
                .statements
                .iter()
                .rev()
                .find(|s| s.name == "result")
                .map_or(Pos { line: 1, col: 1 }, |s| s.pos);
            return Err(err(
                pos,
                format!("`result` must be a shape, but it is {}.", v.type_name()),
                "Assign the final part to `result`, e.g. `result = plate - hole`.",
            ));
        }
        "result".to_string()
    } else {
        program
            .statements
            .iter()
            .rev()
            .map(|s| s.name.clone())
            .find(|n| is_shape(n))
            .ok_or_else(|| {
                err(
                    Pos { line: 1, col: 1 },
                    "the program defines no shape to output.",
                    "Assign the final part to `result`, e.g. `result = box(10, 10, 10)`.",
                )
            })?
    };
    let mut parts = Vec::new();
    let mut selections = Vec::new();
    for (n, v) in ev.env {
        match v {
            Value::Shape(s) => parts.push((n, s)),
            Value::Selection(s, _) => selections.push((n, Rc::unwrap_or_clone(s))),
            _ => {}
        }
    }
    Ok(Model {
        parts,
        selections,
        result_name,
    })
}

impl<K: Kernel> Ev<'_, K> {
    /// "`name`" of the variables that hold `shape`, or "an unnamed shape".
    fn name_of(&self, shape: &Rc<K::Shape>) -> String {
        let names: Vec<String> = self
            .env
            .iter()
            .filter(|(_, v)| matches!(v, Value::Shape(s) if Rc::ptr_eq(s, shape)))
            .map(|(n, _)| format!("`{n}`"))
            .collect();
        if names.is_empty() {
            "an unnamed shape".to_string()
        } else {
            names.join(" / ")
        }
    }

    fn eval(&self, e: &Expr) -> Result<Value<K::Shape>, LangError> {
        match &e.kind {
            ExprKind::Num(n) => Ok(Value::Num(*n)),
            ExprKind::Str(s) => Ok(Value::Str(s.clone())),
            ExprKind::Var(name) => self.var(name, e.pos),
            ExprKind::Vector(items) => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    match self.eval(item)? {
                        Value::Num(n) => out.push(n),
                        v => {
                            return Err(err(
                                item.pos,
                                format!("vector items must be numbers, got {}.", v.type_name()),
                                "Write vectors like `[1, 2, 3]`.",
                            ))
                        }
                    }
                }
                Ok(Value::Vector(out))
            }
            ExprKind::Neg(inner) => match self.eval(inner)? {
                Value::Num(n) => Ok(Value::Num(-n)),
                Value::Vector(v) => Ok(Value::Vector(v.iter().map(|c| -c).collect())),
                v => Err(err(
                    e.pos,
                    format!("cannot negate {}.", v.type_name()),
                    "Unary `-` works on numbers and vectors; to mirror or remove a shape use \
                     `rotate` or `-` between two shapes.",
                )),
            },
            ExprKind::Bin(op, a, b) => {
                let a = self.eval(a)?;
                let b = self.eval(b)?;
                self.binary(*op, a, b, e.pos)
            }
            ExprKind::Call { name, args } => self.call(name, None, args, e.pos),
            ExprKind::Method { recv, name, args } => {
                let r = self.eval(recv)?;
                self.call(name, Some((r, recv.pos)), args, e.pos)
            }
        }
    }

    fn var(&self, name: &str, pos: Pos) -> Result<Value<K::Shape>, LangError> {
        if let Some((_, v)) = self.env.iter().find(|(n, _)| n == name) {
            return Ok(v.clone());
        }
        if let Some(v) = constant(name) {
            return Ok(v);
        }
        if let Some(b) = find_builtin(name) {
            return Err(err(
                pos,
                format!("`{name}` is a function, not a value."),
                format!("Call it: `{}`.", signature(b)),
            ));
        }
        let candidates = self
            .env
            .iter()
            .map(|(n, _)| n.as_str())
            .chain(CONSTANTS.iter().copied());
        let hint = match suggest(name, candidates) {
            Some(s) => format!("Did you mean `{s}`?"),
            None => {
                let defined: Vec<&str> = self.env.iter().map(|(n, _)| n.as_str()).collect();
                if defined.is_empty() {
                    "No names are defined yet; assign a value first, e.g. `w = 10`.".to_string()
                } else {
                    format!(
                        "Defined so far: {}. Assign a name before using it.",
                        defined.join(", ")
                    )
                }
            }
        };
        Err(err(pos, format!("unknown name `{name}`."), hint))
    }

    fn binary(
        &self,
        op: BinOp,
        a: Value<K::Shape>,
        b: Value<K::Shape>,
        pos: Pos,
    ) -> Result<Value<K::Shape>, LangError> {
        let sym = match op {
            BinOp::Add => '+',
            BinOp::Sub => '-',
            BinOp::Mul => '*',
            BinOp::Div => '/',
            BinOp::And => '&',
        };
        let num = |n: f64| -> Result<Value<K::Shape>, LangError> {
            if n.is_finite() {
                Ok(Value::Num(n))
            } else {
                Err(err(
                    pos,
                    format!("`{sym}` gives a non-finite number ({n})."),
                    "Use values in a practical range.",
                ))
            }
        };
        let vector = |v: Vec<f64>| -> Result<Value<K::Shape>, LangError> {
            if v.iter().all(|c| c.is_finite()) {
                Ok(Value::Vector(v))
            } else {
                Err(err(
                    pos,
                    format!("`{sym}` gives a vector with a non-finite number ({v:?})."),
                    "Use values in a practical range.",
                ))
            }
        };
        match (op, &a, &b) {
            (BinOp::Div, Value::Num(_) | Value::Vector(_), Value::Num(d)) if *d == 0.0 => Err(err(
                pos,
                "division by zero.",
                "Check the divisor; it evaluates to 0.",
            )),
            (BinOp::Add, Value::Num(x), Value::Num(y)) => num(x + y),
            (BinOp::Sub, Value::Num(x), Value::Num(y)) => num(x - y),
            (BinOp::Mul, Value::Num(x), Value::Num(y)) => num(x * y),
            (BinOp::Div, Value::Num(x), Value::Num(y)) => num(x / y),
            (BinOp::Add | BinOp::Sub, Value::Vector(x), Value::Vector(y)) if x.len() == y.len() => {
                let s = if op == BinOp::Add { 1.0 } else { -1.0 };
                vector(x.iter().zip(y).map(|(p, q)| p + s * q).collect())
            }
            (BinOp::Mul, Value::Vector(v), Value::Num(s))
            | (BinOp::Mul, Value::Num(s), Value::Vector(v)) => {
                vector(v.iter().map(|c| c * s).collect())
            }
            (BinOp::Div, Value::Vector(v), Value::Num(s)) => {
                vector(v.iter().map(|c| c / s).collect())
            }
            (BinOp::Add | BinOp::Sub | BinOp::And, Value::Shape(x), Value::Shape(y)) => {
                let (name, r) = match op {
                    BinOp::Add => ("union", self.k.union(x, y)),
                    BinOp::Sub => ("difference", self.k.difference(x, y)),
                    _ => ("intersection", self.k.intersection(x, y)),
                };
                r.map(|s| Value::Shape(Rc::new(s)))
                    .map_err(|e| kernel_err(pos, &format!("`{sym}` ({name})"), e))
            }
            (BinOp::Mul | BinOp::Div, Value::Shape(_), _)
            | (BinOp::Mul | BinOp::Div, _, Value::Shape(_)) => Err(err(
                pos,
                format!("`{sym}` does not apply to shapes."),
                "Shapes combine with `+` (union), `-` (difference) and `&` (intersection). \
                 To place a shape use `.move(x, y, z)`; to turn it use `.rotate(angle, axis=Z)`.",
            )),
            _ => Err(err(
                pos,
                format!(
                    "`{sym}` cannot combine {} and {}.",
                    a.type_name(),
                    b.type_name()
                ),
                "Numbers combine with `+ - * /`; shapes with `+` (union), `-` (difference) \
                 and `&` (intersection); vectors of equal length with `+ -`, and `*`/`/` by \
                 a number.",
            )),
        }
    }

    /// `faces/edges/face/edge(shape, "<selector>"..., keyword=value...)`.
    fn select(
        &self,
        fname: &str,
        entity: Entity,
        one: bool,
        recv: Option<(Value<K::Shape>, Pos)>,
        args: &[Arg],
        pos: Pos,
    ) -> Result<Value<K::Shape>, LangError> {
        let usage = || selector_usage(fname);
        let mut rest = args;
        let (target, target_pos) = match recv {
            Some(r) => r,
            None => match args.first() {
                Some(a) if a.keyword.is_none() => {
                    rest = &args[1..];
                    (self.eval(&a.value)?, a.pos)
                }
                _ => {
                    return Err(err(
                        pos,
                        format!("`{fname}` needs a shape to select from."),
                        format!("Call it on a part: `part.{fname}(\">Z\")`. {}", usage()),
                    ))
                }
            },
        };
        let Value::Shape(shape) = target else {
            return Err(err(
                target_pos,
                format!(
                    "`{fname}` selects from a shape, but got {}.",
                    target.type_name()
                ),
                format!("Call it on a part: `part.{fname}(\">Z\")`."),
            ));
        };

        let mut steps = Vec::new();
        for a in rest {
            let Some(kw) = &a.keyword else {
                let text = match self.eval(&a.value)? {
                    Value::Str(s) => s,
                    v => {
                        return Err(err(
                            a.pos,
                            format!(
                                "positional arguments of `{fname}` are selector strings, got {}.",
                                v.type_name()
                            ),
                            format!("{} {}", select::SELECTOR_SYNTAX, usage()),
                        ))
                    }
                };
                let filter =
                    select::parse_selector(&text).map_err(|e| err(a.pos, e.message, e.hint))?;
                steps.push(Step {
                    label: format!("\"{text}\""),
                    filter,
                });
                continue;
            };
            let key = kw.to_lowercase();
            let number = |name: &str| -> Result<f64, LangError> {
                match self.eval(&a.value)? {
                    Value::Num(n) => Ok(n),
                    v => Err(err(
                        a.pos,
                        format!(
                            "argument `{name}` of `{fname}` must be a number, got {}.",
                            v.type_name()
                        ),
                        format!("Pass a number, e.g. `{name}=3`."),
                    )),
                }
            };
            let inf = f64::INFINITY;
            let filter = match key.as_str() {
                "type" | "kind" | "geom" | "geom_type" => match self.eval(&a.value)? {
                    Value::Str(s) => Filter::Kind(
                        select::parse_kind(&s).map_err(|e| err(a.pos, e.message, e.hint))?,
                    ),
                    v => {
                        return Err(err(
                            a.pos,
                            format!(
                                "argument `type` of `{fname}` must be a string, got {}.",
                                v.type_name()
                            ),
                            "Write it like `type=\"circle\"`.",
                        ))
                    }
                },
                "created_by" | "by" | "tag" | "feature" => {
                    // A bare name is the name of the creating statement, not its value.
                    let tag = match &a.value.kind {
                        ExprKind::Var(n) => n.clone(),
                        ExprKind::Str(s) => s.clone(),
                        _ => {
                            return Err(err(
                                a.pos,
                                "`created_by` takes the name of the statement that created \
                                 the faces or edges.",
                                "Write it like `created_by=bore`, where `bore = ...` creates \
                                 the feature.",
                            ))
                        }
                    };
                    Filter::CreatedBy(tag)
                }
                "radius" | "r" => {
                    let r = number("radius")?;
                    Filter::Radius { min: r, max: r }
                }
                "min_radius" => Filter::Radius {
                    min: number("min_radius")?,
                    max: inf,
                },
                "max_radius" => Filter::Radius {
                    min: -inf,
                    max: number("max_radius")?,
                },
                "min_length" | "max_length" | "min_area" | "max_area" => {
                    let wanted = entity.size_name();
                    if !key.ends_with(wanted) {
                        let other =
                            key.replace(if wanted == "area" { "length" } else { "area" }, wanted);
                        return Err(err(
                            a.pos,
                            format!(
                                "{} have no {}; `{kw}` does not apply.",
                                entity.plural(),
                                &key[4..]
                            ),
                            format!("Use `{other}=` to filter {} by {wanted}.", entity.plural()),
                        ));
                    }
                    let v = number(&key)?;
                    if key.starts_with("min") {
                        Filter::Size { min: v, max: inf }
                    } else {
                        Filter::Size { min: -inf, max: v }
                    }
                }
                "min_x" | "max_x" | "min_y" | "max_y" | "min_z" | "max_z" => {
                    let v = number(&key)?;
                    let axis = match &key[4..] {
                        "x" => 0,
                        "y" => 1,
                        _ => 2,
                    };
                    if key.starts_with("min") {
                        Filter::Position {
                            axis,
                            min: v,
                            max: inf,
                        }
                    } else {
                        Filter::Position {
                            axis,
                            min: -inf,
                            max: v,
                        }
                    }
                }
                _ => {
                    let hint = match suggest(kw, SELECTOR_KEYWORDS.iter().copied()) {
                        Some(s) => format!("Did you mean `{s}`? {}", usage()),
                        None => usage(),
                    };
                    return Err(err(
                        a.pos,
                        format!("`{fname}` has no argument `{kw}`."),
                        hint,
                    ));
                }
            };
            let label = match &a.value.kind {
                ExprKind::Var(n) => format!("{kw}={n}"),
                ExprKind::Str(s) => format!("{kw}=\"{s}\""),
                ExprKind::Num(n) => format!("{kw}={n}"),
                _ => kw.clone(),
            };
            steps.push(Step { label, filter });
        }

        let all = match entity {
            Entity::Face => self.k.faces(&shape),
            Entity::Edge => self.k.edges(&shape),
        }
        .map_err(|e| kernel_err(pos, &format!("`{fname}`"), e))?;
        let picked = if one {
            select::select_one(entity, &all, &steps)
        } else {
            select::select(entity, &all, &steps)
        };
        picked
            .map(|s| Value::Selection(Rc::new(s), Rc::clone(&shape)))
            .map_err(|e| err(pos, format!("`{fname}(...)`: {}", e.message), e.hint))
    }

    fn call(
        &self,
        name: &str,
        recv: Option<(Value<K::Shape>, Pos)>,
        args: &[Arg],
        pos: Pos,
    ) -> Result<Value<K::Shape>, LangError> {
        let lower = name.to_lowercase();
        if let Some(&(fname, entity, one)) = SELECTORS.iter().find(|(n, _, _)| *n == lower) {
            return self.select(fname, entity, one, recv, args, pos);
        }
        let Some(b) = find_builtin(name) else {
            let message = format!("unknown function `{name}`.");
            if self.env.iter().any(|(n, _)| n == name) {
                return Err(err(
                    pos,
                    format!("`{name}` is a variable, not a function."),
                    format!(
                        "Use it without `(...)`, or call one of: {}.",
                        known_functions()
                    ),
                ));
            }
            let all = BUILTINS
                .iter()
                .flat_map(|b| b.names.iter().copied())
                .chain(SELECTORS.iter().map(|(n, _, _)| *n));
            let hint = match suggest(name, all) {
                Some(s) => format!("Did you mean `{s}`?"),
                None => format!("Known functions: {}.", known_functions()),
            };
            return Err(err(pos, message, hint));
        };
        let fname = b.names[0];
        let usage = || format!("Usage: `{}`.", signature(b));

        // Bind arguments to parameters.
        let mut slots: Vec<Option<(Value<K::Shape>, Pos)>> = vec![None; b.params.len()];
        let mut positional = 0;
        let takes_edges = b.params.get(1).is_some_and(|p| p.kind == Kind::Edges);
        let mut recv = recv;
        let mut args = args;
        // `fillet(part.edges(...), r)`: a selection as first argument stands for the receiver.
        if recv.is_none() && takes_edges {
            if let Some(first) = args.first().filter(|a| a.keyword.is_none()) {
                let v = self.eval(&first.value)?;
                recv = Some((v, first.pos));
                args = &args[1..];
            }
        }
        let mut from_selection = false;
        match recv {
            // `part.edges(...).fillet(r)`: the selection brings its shape.
            Some((Value::Selection(sel, src), rpos)) if takes_edges => {
                slots[0] = Some((Value::Shape(Rc::clone(&src)), rpos));
                slots[1] = Some((Value::Selection(sel, src), rpos));
                positional = 2;
                from_selection = true;
            }
            Some(r) => {
                slots[0] = Some(r);
                positional = 1;
            }
            None => {}
        }
        let given = positional + args.len();
        for a in args {
            let v = self.eval(&a.value)?;
            let index = match &a.keyword {
                None => {
                    let i = positional;
                    positional += 1;
                    if i >= b.params.len() && from_selection {
                        let rest: Vec<&str> = b.params[2..].iter().map(|p| p.names[0]).collect();
                        return Err(err(
                            a.pos,
                            format!(
                                "`edges(...).{fname}(...)` takes only {}; the part comes from \
                                 the selection.",
                                rest.join(", ")
                            ),
                            format!("Write it as `part.edges(\"|Z\").{fname}(1)`."),
                        ));
                    }
                    if i >= b.params.len() {
                        let n = b.params.len();
                        let plural = if n == 1 { "" } else { "s" };
                        return Err(err(
                            pos,
                            format!("`{fname}` takes at most {n} argument{plural}, got {given}."),
                            usage(),
                        ));
                    }
                    i
                }
                Some(kw) => {
                    let lower = kw.to_lowercase();
                    let Some(i) = b
                        .params
                        .iter()
                        .position(|p| p.names.contains(&lower.as_str()))
                    else {
                        let all = b.params.iter().flat_map(|p| p.names.iter().copied());
                        let hint = match suggest(kw, all) {
                            Some(s) => format!("Did you mean `{s}`? {}", usage()),
                            None => usage(),
                        };
                        return Err(err(
                            a.pos,
                            format!("`{fname}` has no argument `{kw}`."),
                            hint,
                        ));
                    };
                    i
                }
            };
            if slots[index].is_some() {
                return Err(err(
                    a.pos,
                    format!(
                        "argument `{}` of `{fname}` is given twice.",
                        b.params[index].names[0]
                    ),
                    usage(),
                ));
            }
            slots[index] = Some((v, a.pos));
        }
        let required = b
            .params
            .iter()
            .filter(|p| matches!(p.default, Default::Required))
            .count();
        if let Some(missing) = b
            .params
            .iter()
            .zip(&slots)
            .find(|(p, s)| matches!(p.default, Default::Required) && s.is_none())
            .map(|(p, _)| p.names[0])
        {
            let total = b.params.len();
            let count = if required == total {
                format!("{required}")
            } else {
                format!("{required} to {total}")
            };
            return Err(err(
                pos,
                format!("`{fname}` needs {count} arguments, got {given}; `{missing}` is missing."),
                usage(),
            ));
        }

        let args = Args {
            b,
            slots,
            call: pos,
        };
        self.apply(b.op, &args)
    }

    fn apply(&self, op: Op, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let fname = a.b.names[0];
        let shape = |r: Result<K::Shape, KernelError>| {
            r.map(|s| Value::Shape(Rc::new(s)))
                .map_err(|e| kernel_err(a.call, &format!("`{fname}`"), e))
        };
        // A new primitive: tag it with the statement name, then center it if asked.
        let centered = |s: K::Shape, offset: [f64; 3], center: bool| {
            let s = k.tagged(&s, &self.stmt)?;
            if center {
                k.translate(&s, offset)
            } else {
                Ok(s)
            }
        };
        match op {
            Op::Box => {
                let (dx, dy, dz, c) = (a.num(0)?, a.num(1)?, a.num(2)?, a.bool(3)?);
                shape(
                    k.make_box(dx, dy, dz)
                        .and_then(|s| centered(s, [-dx / 2.0, -dy / 2.0, -dz / 2.0], c)),
                )
            }
            Op::Cylinder => {
                let (r, h, c) = (a.num(0)?, a.num(1)?, a.bool(2)?);
                shape(
                    k.make_cylinder(r, h)
                        .and_then(|s| centered(s, [0.0, 0.0, -h / 2.0], c)),
                )
            }
            Op::Cone => {
                let (r1, r2, h, c) = (a.num(0)?, a.num(1)?, a.num(2)?, a.bool(3)?);
                shape(
                    k.make_cone(r1, r2, h)
                        .and_then(|s| centered(s, [0.0, 0.0, -h / 2.0], c)),
                )
            }
            Op::Sphere => shape(
                k.make_sphere(a.num(0)?)
                    .and_then(|s| centered(s, [0.0; 3], false)),
            ),
            Op::Move => {
                let s = a.shape(0)?;
                let offset = a.num_or_vec3(1, 2, 3)?;
                shape(k.translate(&s, offset))
            }
            Op::Rotate => {
                let s = a.shape(0)?;
                let angle = a.num(1)?;
                let axis = a.vec3(2)?;
                let origin = a.vec3(3)?;
                shape(k.rotate(&s, origin, axis, angle))
            }
            Op::Union => shape(k.union(&*a.shape(0)?, &*a.shape(1)?)),
            Op::Difference => shape(k.difference(&*a.shape(0)?, &*a.shape(1)?)),
            Op::Intersection => shape(k.intersection(&*a.shape(0)?, &*a.shape(1)?)),
            Op::Fillet | Op::Chamfer => {
                let part = a.shape(0)?;
                let (edges, src, edges_pos) = a.edges(1)?;
                if !Rc::ptr_eq(&src, &part) {
                    return Err(err(
                        edges_pos,
                        format!(
                            "the edges were selected from another shape ({}), but `{fname}` \
                             changes {}.",
                            self.name_of(&src),
                            self.name_of(&part)
                        ),
                        format!(
                            "Select edges of the part you change: \
                             `part.{fname}(part.edges(\">Z\"), 1)`."
                        ),
                    ));
                }
                let size = a.num(2)?;
                let built = if op == Op::Fillet {
                    k.fillet(&part, &edges.indices, size, &self.stmt)
                } else {
                    k.chamfer(&part, &edges.indices, size, &self.stmt)
                };
                built.map(|s| Value::Shape(Rc::new(s))).map_err(|e| {
                    err(
                        a.call,
                        format!(
                            "`{fname}` in `{}` failed on {}: {e}",
                            self.stmt,
                            describe_edges(&edges)
                        ),
                        format!(
                            "Change the {} or the edge selection as the message says, e.g. \
                             `part.edges(\"|Z\").{fname}(1)`.",
                            a.b.params[2].names[0]
                        ),
                    )
                })
            }
            Op::Sqrt => {
                let x = a.num(0)?;
                if x < 0.0 {
                    return Err(err(
                        a.call,
                        format!("`sqrt` of a negative number ({x})."),
                        "Check the expression inside `sqrt(...)`.",
                    ));
                }
                Ok(Value::Num(x.sqrt()))
            }
            Op::Abs => Ok(Value::Num(a.num(0)?.abs())),
            Op::Min => Ok(Value::Num(a.num(0)?.min(a.num(1)?))),
            Op::Max => Ok(Value::Num(a.num(0)?.max(a.num(1)?))),
        }
    }
}

/// "3 edges [line (length 10) at (0, 0, 5), ...]", at most 6 listed.
fn describe_edges(s: &Selection) -> String {
    const SHOWN: usize = 6;
    let n = s.items.len();
    let mut parts: Vec<String> = s
        .items
        .iter()
        .take(SHOWN)
        .map(|e| {
            let [x, y, z] = e.center.map(short);
            let size = match e.radius {
                Some(r) => format!("radius {}", short(r)),
                None => format!("length {}", short(e.size)),
            };
            format!("{} ({size}) at ({x}, {y}, {z})", e.kind.name())
        })
        .collect();
    if n > SHOWN {
        parts.push(format!("and {} more", n - SHOWN));
    }
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} edge{plural} [{}]", parts.join(", "))
}

/// A number with at most 4 decimals, without trailing zeros.
fn short(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// A kernel error reported at the source position of the operation that caused it.
fn kernel_err(pos: Pos, what: &str, e: KernelError) -> LangError {
    err(
        pos,
        format!("{what} failed: {e}"),
        "The kernel message says what is wrong; change the arguments or operands of this \
         operation accordingly.",
    )
}

/// Bound arguments of one call. Required slots are filled; optional ones may be empty.
struct Args<S> {
    b: &'static Builtin,
    slots: Vec<Option<(Value<S>, Pos)>>,
    call: Pos,
}

impl<S> Args<S> {
    fn type_err(&self, i: usize, want: &str, got: &Value<S>, pos: Pos) -> LangError {
        let pname = self.b.params[i].names[0];
        let example = match self.b.params[i].kind {
            Kind::Num => "a number like `10` or `w / 2`",
            Kind::Bool => "`true` or `false`",
            Kind::Vec3 => "a vector like `[0, 0, 1]` or `X`, `Y`, `Z`",
            Kind::Shape => "a shape like `box(1, 2, 3)` or a part name",
            Kind::NumOrVec3 => "numbers `x, y, z` or a vector `[x, y, z]`",
            Kind::Edges => "edges of the part like `part.edges(\"|Z\")`",
        };
        err(
            pos,
            format!(
                "argument `{pname}` of `{}` must be {want}, got {}.",
                self.b.names[0],
                got.type_name()
            ),
            format!("Pass {example}."),
        )
    }

    fn slot(&self, i: usize) -> Option<&(Value<S>, Pos)> {
        self.slots.get(i).and_then(|s| s.as_ref())
    }

    fn num(&self, i: usize) -> Result<f64, LangError> {
        match self.slot(i) {
            Some((Value::Num(n), _)) => Ok(*n),
            Some((v, pos)) => Err(self.type_err(i, "a number", v, *pos)),
            None => match self.b.params[i].default {
                Default::Num(n) => Ok(n),
                _ => unreachable!("required arguments are checked before apply"),
            },
        }
    }

    fn bool(&self, i: usize) -> Result<bool, LangError> {
        match self.slot(i) {
            Some((Value::Bool(b), _)) => Ok(*b),
            Some((v, pos)) => Err(self.type_err(i, "true or false", v, *pos)),
            None => match self.b.params[i].default {
                Default::Bool(b) => Ok(b),
                _ => unreachable!("required arguments are checked before apply"),
            },
        }
    }

    fn vec3(&self, i: usize) -> Result<[f64; 3], LangError> {
        match self.slot(i) {
            Some((Value::Vector(v), pos)) => <[f64; 3]>::try_from(v.as_slice()).map_err(|_| {
                err(
                    *pos,
                    format!(
                        "argument `{}` of `{}` must have 3 numbers, got {}.",
                        self.b.params[i].names[0],
                        self.b.names[0],
                        v.len()
                    ),
                    "Write it as `[x, y, z]`.",
                )
            }),
            Some((v, pos)) => Err(self.type_err(i, "a vector [x, y, z]", v, *pos)),
            None => match self.b.params[i].default {
                Default::Vec3(v) => Ok(v),
                _ => unreachable!("required arguments are checked before apply"),
            },
        }
    }

    fn shape(&self, i: usize) -> Result<Rc<S>, LangError> {
        match self.slot(i) {
            Some((Value::Shape(s), _)) => Ok(Rc::clone(s)),
            Some((v, pos)) => Err(self.type_err(i, "a shape", v, *pos)),
            None => unreachable!("shape arguments are required"),
        }
    }

    /// Parameter `i`: a selection of edges, with the shape it was picked from and its position.
    #[allow(clippy::type_complexity)]
    fn edges(&self, i: usize) -> Result<(Rc<Selection>, Rc<S>, Pos), LangError> {
        let fname = self.b.names[0];
        let hint = format!("Select edges of the same part: `part.{fname}(part.edges(\">Z\"), 1)`.");
        match self.slot(i) {
            Some((Value::Selection(sel, src), pos)) => {
                if sel.entity != Entity::Edge {
                    return Err(err(
                        *pos,
                        format!(
                            "`{fname}` works on edges, but the selection has {}.",
                            sel.entity.plural()
                        ),
                        format!(
                            "Use `edges(...)` instead of `faces(...)`; e.g. `part.edges(\">Z\")` \
                             picks the edges of the top face. {hint}"
                        ),
                    ));
                }
                Ok((Rc::clone(sel), Rc::clone(src), *pos))
            }
            Some((v, pos)) => Err(self.type_err(i, "a selection of edges", v, *pos)),
            None => unreachable!("edge arguments are required"),
        }
    }

    /// Parameter `i` is either a number (then `j` and `k` are the other components) or a
    /// vector of 3 numbers (then `j` and `k` must not be given).
    fn num_or_vec3(&self, i: usize, j: usize, k: usize) -> Result<[f64; 3], LangError> {
        if let Some((Value::Vector(_), pos)) = self.slot(i) {
            if self.slot(j).is_some() || self.slot(k).is_some() {
                return Err(err(
                    *pos,
                    format!("`{}` got a vector and extra numbers.", self.b.names[0]),
                    "Pass either `x, y, z` or one vector `[x, y, z]`.",
                ));
            }
            let mut v = self.vec3(i);
            if let Err(e) = &mut v {
                e.hint = "Pass either `x, y, z` or one vector `[x, y, z]`.".into();
            }
            return v;
        }
        Ok([self.num(i)?, self.num(j)?, self.num(k)?])
    }
}
