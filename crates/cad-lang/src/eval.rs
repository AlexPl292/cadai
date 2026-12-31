//! Evaluator: runs a parsed program against a `Kernel`.

use std::cell::Cell;
use std::f64::consts::TAU;
use std::rc::Rc;
use std::time::{Duration, Instant};

use cad_core::observe::{fixed, num};
use cad_core::select::{self, Entity, FaceEdges, Filter, Selection, Step};
use cad_kernel::{
    coaxial, deadline, step_check, BooleanOp, BooleanRetry, Concavity, ContactSurface, EdgeEnd,
    EdgeJoin, EndWall, Kernel, KernelError, PathSegment, Plane, ProfileOp, Segment, ShellObstacle,
    SubShape, TangentContact,
};

use crate::hull::{self, Hull, HullError};
use crate::path3::{self, PathError};
use crate::{
    Arg, BinOp, Check, Echo, EvalFailure, Expr, ExprKind, LangError, Model, PartEvalError, Pos,
    Program, Stmt,
};

mod checks;
mod printability;
mod thread;

/// A `spline(...)` item of a polyline.
struct SplineItem {
    /// The points with their source positions; the last one is the end point.
    points: Vec<([f64; 2], Pos)>,
    tangents: Option<[[f64; 2]; 2]>,
}

/// A `path3d(...)` value: an open 3D sweep path with checked points and tangent joins.
struct Path3 {
    start: [f64; 3],
    segs: Vec<PathSegment>,
    /// Source position of each piece.
    pos: Vec<Pos>,
}

enum Value<S> {
    Num(f64),
    Bool(bool),
    Str(String),
    Vector(Vec<f64>),
    Shape(Rc<S>),
    /// Picked faces or edges and the shape they were picked from.
    Selection(Rc<Selection>, Rc<S>),
    /// A sketch plane.
    Plane(Plane),
    /// A planar face and the plane it was drawn on.
    Profile(Rc<S>, Plane),
    /// A three-point arc piece of a polyline: through point, end point.
    Arc([f64; 2], [f64; 2]),
    /// A `radius_arc` piece of a polyline: end point, signed radius, large arc.
    RadiusArc([f64; 2], f64, bool),
    /// A `tangent_arc` piece of a polyline or a 3D path: end point, `true` when it has 3
    /// coordinates (else z is 0 and unused).
    TangentArc([f64; 3], bool),
    /// A spline piece of a polyline: its points with their source positions (the last one
    /// is the end point) and the optional start and end tangents.
    Spline(Rc<SplineItem>),
    /// A three-point arc piece of a 3D path: through point, end point.
    Arc3([f64; 3], [f64; 3]),
    /// An open 3D sweep path.
    Path3(Rc<Path3>),
    /// A list whose items are not all numbers, e.g. a list of points; each item keeps its
    /// source position.
    List(Vec<(Value<S>, Pos)>),
    /// The 3D-print check of a part (`printability(...)`).
    Printability(Rc<crate::Printability>),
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
            Value::Plane(p) => Value::Plane(*p),
            Value::Profile(s, p) => Value::Profile(Rc::clone(s), *p),
            Value::Arc(t, e) => Value::Arc(*t, *e),
            Value::RadiusArc(e, r, l) => Value::RadiusArc(*e, *r, *l),
            Value::TangentArc(e, d3) => Value::TangentArc(*e, *d3),
            Value::Spline(s) => Value::Spline(Rc::clone(s)),
            Value::Arc3(t, e) => Value::Arc3(*t, *e),
            Value::Path3(p) => Value::Path3(Rc::clone(p)),
            Value::List(items) => Value::List(items.clone()),
            Value::Printability(p) => Value::Printability(Rc::clone(p)),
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
            Value::Plane(_) => "a plane",
            Value::Profile(..) => "a profile",
            Value::Arc(..) => "an arc",
            Value::RadiusArc(..) => "a radius arc",
            Value::TangentArc(..) => "a tangent arc",
            Value::Spline(_) => "a spline",
            Value::Arc3(..) => "a 3D arc",
            Value::Path3(_) => "a 3D path",
            Value::List(_) => "a list",
            Value::Printability(_) => "a printability report",
        }
    }
}

/// Hint for a power without a real finite value (see [`power`]).
const POWER_HINT: &str = "A negative base needs a whole exponent, and a zero base needs a \
                          positive exponent. For a root of a positive number use \
                          `pow(x, 1 / n)` or `sqrt(x)`.";

/// `x` to the power `y`, or `None` if it has no real finite value.
fn power(x: f64, y: f64) -> Option<f64> {
    Some(x.powf(y)).filter(|r| r.is_finite())
}

fn err(pos: Pos, message: impl Into<String>, hint: impl Into<String>) -> LangError {
    LangError {
        line: pos.line,
        col: pos.col,
        message: message.into(),
        hint: hint.into(),
    }
}

/// `recv[index]` at `pos` (the `[`): an item of a vector or list; a negative index counts
/// from the end.
fn index_value<S>(recv: Value<S>, index: Value<S>, pos: Pos) -> Result<Value<S>, LangError> {
    let len = match &recv {
        Value::Vector(v) => v.len(),
        Value::List(items) => items.len(),
        other => {
            let hint = match other {
                Value::Shape(_) => {
                    "Pick faces or edges with `.faces(\">Z\")` or `.edges(\"|Z\")`; read sizes \
                     from the numbers you built it with."
                }
                Value::Profile(..) => {
                    "Keep the points in a list, e.g. `pts = [[0, 0], [10, 0], [0, 5]]`, index \
                     it (`pts[1]`) and draw the profile with `polygon(pts)`."
                }
                Value::Selection(..) => {
                    "Narrow the selection with a selector string, e.g. `.faces(\">Z\")`, \
                     instead of an index."
                }
                _ => "Only lists and vectors take an index, e.g. `v = [3, 4]` then `v[0]`.",
            };
            return Err(err(
                pos,
                format!("cannot index {}.", other.type_name()),
                hint,
            ));
        }
    };
    let whole_hint = "The index must be a whole number: `v[0]` is the first item, `v[-1]` \
                      the last.";
    let n = match index {
        Value::Num(n) => n,
        other => {
            return Err(err(
                pos,
                format!(
                    "the index is {}; it must be a whole number.",
                    other.type_name()
                ),
                whole_hint,
            ))
        }
    };
    let k = n.round();
    if !n.is_finite() || (n - k).abs() > 1e-9 {
        return Err(err(
            pos,
            format!("the index {n} is not a whole number."),
            whole_hint,
        ));
    }
    let items = if len == 1 { "item" } else { "items" };
    let i = if k < 0.0 { k + len as f64 } else { k };
    if i < 0.0 || i >= len as f64 {
        return Err(err(
            pos,
            format!("index {k} out of range for a list of {len} {items}."),
            if len == 0 {
                "The list is empty; add items before you index it.".to_string()
            } else {
                format!(
                    "Valid indices are 0..{} (or -{len}..-1 from the end).",
                    len as i64 - 1
                )
            },
        ));
    }
    let i = i as usize;
    Ok(match recv {
        Value::Vector(v) => Value::Num(v[i]),
        Value::List(mut items) => items.swap_remove(i).0,
        _ => unreachable!("checked above"),
    })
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
    /// A selection of faces of the shape in parameter 0.
    Faces,
    /// A 3D point `[x, y, z]` or a list of them.
    Points3,
    Vec2,
    Plane,
    Profile,
    /// A list of 2D points (and arcs, for `polyline`).
    Points,
    /// A 2D point `[x, y]` or a list of them.
    Points2,
    /// A list of profiles and 2D points (`hull`).
    Items,
    /// A string like `"arc"`.
    Str,
    /// A 3D sweep path: a `path3d(...)` value or its list of 3D points and arcs.
    Path3,
    /// A list of profiles (`loft` sections).
    Profiles,
    /// A list of shapes or a list of profiles (`group` members).
    Shapes,
}

#[derive(Clone, Copy)]
enum Default {
    Required,
    Num(f64),
    Bool(bool),
    Vec3([f64; 3]),
    Vec2([f64; 2]),
    /// The XY plane.
    Xy,
    /// Optional without a value; the operation decides what absence means.
    Absent,
}

const UNION_HINT: &str = "Move one operand so that the two share a face (overlap or touch along \
                          an area); check the `.move(...)` offsets against the sizes. To join \
                          several parts, add them in an order where each step touches the \
                          result so far. For a tool of separate solids (holes at different \
                          places), use `group([a, b, c])` (or a pattern), or cut them one by \
                          one: `part - a - b`.";

/// Relative tolerance of the volume checks on boolean results; above the ~1e-4 error of
/// OCCT's volume integration on spline faces.
const VOLUME_TOL: f64 = 1e-3;

/// Distance (mm) under which two vertices of separate profile regions are one contact point.
const POINT_CONTACT_TOL: f64 = 1e-6;

/// Fuzzy values of the boolean retry ladder, relative to the model size (the diagonal of
/// the operands' common bbox), smallest first.
const FUZZY_STEPS: [(f64, &str); 4] = [
    (1e-7, "1e-7"),
    (1e-6, "1e-6"),
    (1e-5, "1e-5"),
    (1e-4, "1e-4"),
];

/// Mean width of a union face, relative to the model size, below which the face is a
/// sliver: a face that only a near-miss of two surfaces makes (an arc a few 1e-5 off a boss
/// axis). Its width is its area over its bbox diagonal. A real step face 1e-5 of the model
/// size wide (0.001 on a 100 mm part) is above it.
const SLIVER_WIDTH: f64 = 1e-6;

/// Relative volume change below which a step had no effect.
const NO_EFFECT: f64 = 1e-9;

const BOOLEAN_FAULT_HINT: &str = "This is a kernel fault, not a modeling mistake. Move or \
                                  resize one operand slightly (coincident faces and tangent \
                                  contacts often cause it), or build the part in another \
                                  order.";

const CUT_HINT: &str = "The cut leaves pieces that do not share a face. Check the second \
                        operand's size and position (`.move(...)` offsets against the part's \
                        sizes) so that material remains around it. For separate parts, build \
                        each in its own statement.";

const INTERSECT_HINT: &str = "The intersection keeps only the shared volume, and that volume \
                              is in pieces that do not share a face. Make the second operand \
                              cover the material that connects them (check its size and \
                              position, i.e. the `.move(...)` offsets). For separate parts, build each in its own \
                              statement.";

const MIRROR_HINT: &str = "With keep=true the half must touch the mirror plane along a face, so \
                           that the half and its image join. Check the plane position against \
                           the part (e.g. `plane(origin=[x, 0, 0], normal=X)`), or use \
                           keep=false for a separate mirrored part.";

/// Most copies one pattern may make.
const MAX_PATTERN_COUNT: usize = 1000;

const PLANE_XY: Plane = Plane {
    origin: [0.0; 3],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, 0.0, 1.0],
};
// build123d conventions: local y = normal × x_dir.
const PLANE_XZ: Plane = Plane {
    origin: [0.0; 3],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, -1.0, 0.0],
};
const PLANE_YZ: Plane = Plane {
    origin: [0.0; 3],
    x_dir: [0.0, 1.0, 0.0],
    normal: [1.0, 0.0, 0.0],
};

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
    Mirror,
    PatternLinear,
    PatternCircular,
    Group,
    Union,
    Difference,
    Intersection,
    Fillet,
    Chamfer,
    Plane,
    Offset,
    Rect,
    Circle,
    Slot,
    SlotCenter,
    Ellipse,
    RegularPolygon,
    Polygon,
    Polyline,
    Arc,
    RadiusArc,
    TangentArc,
    Spline,
    Outline,
    Offset2d,
    Inset,
    Hull,
    Fillet2d,
    Extrude,
    Pad,
    Pocket,
    Revolve,
    Revolution,
    Groove,
    Path3d,
    Helix,
    Thread,
    ThreadRod,
    Sweep,
    SweepAdd,
    SweepCut,
    Loft,
    LoftAdd,
    LoftCut,
    Shell,
    Draft,
    FullRound,
    Rib,
    MaxFillet,
    Printability,
    BestOrientation,
    Hole,
    Sqrt,
    Abs,
    Min,
    Max,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    Radians,
    Degrees,
    Round,
    Floor,
    Ceil,
    Pow,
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
const PLANE: Param = p(&["plane", "on", "workplane"], Kind::Plane, Default::Xy);
const PROFILE: Param = p(&["profile", "sketch", "face"], Kind::Profile, REQ);
const DISTANCE: Param = p(&["distance", "d", "amount", "height", "h"], Kind::Num, REQ);
const SYMMETRIC: Param = p(&["symmetric", "midplane"], Kind::Bool, Default::Bool(false));
// Angle, axis direction and axis point of `revolve`, `revolution` and `groove`.
const REV_ANGLE: Param = p(
    &["angle", "deg", "degrees", "revolution_arc"],
    Kind::Num,
    Default::Num(360.0),
);
const REV_AXIS: Param = p(
    &["axis", "dir", "direction"],
    Kind::Vec3,
    Default::Vec3([0.0, 0.0, 1.0]),
);
const REV_ORIGIN: Param = p(
    &["origin", "center", "about", "point"],
    Kind::Vec3,
    Default::Vec3([0.0, 0.0, 0.0]),
);
const SWEEP_PATH: Param = p(&["path", "spine", "along", "route"], Kind::Path3, REQ);
// `helix`, `thread` and `threaded_rod`.
const LEFT_HAND: Param = p(
    &["lefthand", "left_hand", "left", "left_handed"],
    Kind::Bool,
    Default::Bool(false),
);
const THREAD_SPEC: Param = p(&["spec", "size", "designation", "name"], Kind::Str, REQ);
const THREAD_LENGTH: Param = p(&["length", "l", "height", "depth"], Kind::Num, REQ);
const THREAD_AT: Param = p(
    &["at", "start", "origin", "position", "pos"],
    Kind::Vec3,
    Default::Vec3([0.0, 0.0, 0.0]),
);
const THREAD_AXIS: Param = p(
    &["axis", "dir", "direction"],
    Kind::Vec3,
    Default::Vec3([0.0, 0.0, 1.0]),
);
const EXTERNAL: Param = p(&["external", "outer", "male"], Kind::Bool, Default::Absent);
const INTERNAL: Param = p(
    &["internal", "inner", "female"],
    Kind::Bool,
    Default::Absent,
);
const MODELED: Param = p(
    &["modeled", "modelled", "real"],
    Kind::Bool,
    Default::Bool(true),
);
const LOFT_PROFILES: Param = p(
    &["profiles", "sections", "sketches", "faces"],
    Kind::Profiles,
    REQ,
);
const LOFT_RULED: Param = p(&["ruled", "straight"], Kind::Bool, Default::Bool(false));
// Distance and corner join of `offset2d` and `inset`.
const OFFSET_DISTANCE: Param = p(&["distance", "d", "amount", "by"], Kind::Num, REQ);
const OFFSET_KIND: Param = p(&["kind", "join", "corners"], Kind::Str, Default::Absent);
// Centre and turn of `slot`, `slot_center` and `regular_polygon`.
const AT: Param = p(
    &["at", "center", "pos", "position"],
    Kind::Vec2,
    Default::Vec2([0.0, 0.0]),
);
const ANGLE: Param = p(
    &["angle", "rotation", "rotate"],
    Kind::Num,
    Default::Num(0.0),
);
/// Smallest size of a built-in profile (slot width and centre distance, polygon side):
/// shorter edges are below what the kernel resolves.
const MIN_SIZE: f64 = 1e-6;
/// Most sides of `regular_polygon`; more only slows the kernel down (use `circle`).
const MAX_SIDES: usize = 1000;
const PATTERN_COUNT: Param = p(&["count", "n", "copies", "number"], Kind::Num, REQ);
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
        names: &["mirror", "mirrored"],
        params: &[
            SHAPE,
            p(&["plane", "about", "mirror_plane"], Kind::Plane, REQ),
            p(
                &["keep", "keep_original", "both"],
                Kind::Bool,
                Default::Bool(false),
            ),
        ],
        op: Op::Mirror,
    },
    Builtin {
        names: &["pattern_linear", "linear_pattern"],
        params: &[
            SHAPE,
            p(&["direction", "dir", "axis"], Kind::Vec3, REQ),
            PATTERN_COUNT,
            p(&["spacing", "step", "distance", "pitch"], Kind::Num, REQ),
        ],
        op: Op::PatternLinear,
    },
    Builtin {
        names: &["pattern_circular", "circular_pattern", "polar_pattern"],
        params: &[
            SHAPE,
            PATTERN_COUNT,
            p(
                &["angle", "deg", "degrees", "total_angle"],
                Kind::Num,
                Default::Num(360.0),
            ),
            REV_AXIS,
            REV_ORIGIN,
        ],
        op: Op::PatternCircular,
    },
    Builtin {
        names: &["group", "compound", "tools"],
        params: &[p(
            &["shapes", "items", "solids", "parts"],
            Kind::Shapes,
            REQ,
        )],
        op: Op::Group,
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
        names: &["plane", "workplane"],
        params: &[
            p(
                &["origin", "at", "center"],
                Kind::Vec3,
                Default::Vec3([0.0, 0.0, 0.0]),
            ),
            p(
                &["normal", "z_dir", "dir", "direction"],
                Kind::Vec3,
                Default::Vec3([0.0, 0.0, 1.0]),
            ),
            p(&["x_dir", "xdir", "x_axis"], Kind::Vec3, Default::Absent),
        ],
        op: Op::Plane,
    },
    Builtin {
        names: &["offset", "shifted", "offset_plane"],
        params: &[
            p(&["plane"], Kind::Plane, REQ),
            p(&["distance", "d", "by"], Kind::Num, REQ),
        ],
        op: Op::Offset,
    },
    Builtin {
        names: &["rect", "rectangle"],
        params: &[
            p(&["w", "width", "x", "dx", "length"], Kind::Num, REQ),
            p(&["h", "height", "y", "dy"], Kind::Num, REQ),
            PLANE,
            CENTER,
            // `center=[x, y]` binds to CENTER and means the same (`Args::rect_corner`).
            p(&["at", "pos", "position"], Kind::Vec2, Default::Absent),
        ],
        op: Op::Rect,
    },
    Builtin {
        names: &["circle", "disk", "disc"],
        params: &[
            p(&["r", "radius"], Kind::Num, REQ),
            p(
                &["at", "center", "pos", "position"],
                Kind::Vec2,
                Default::Vec2([0.0, 0.0]),
            ),
            PLANE,
        ],
        op: Op::Circle,
    },
    Builtin {
        names: &["slot", "slot_overall"],
        params: &[
            p(&["length", "l", "overall", "w"], Kind::Num, REQ),
            p(&["width", "d", "diameter", "h"], Kind::Num, REQ),
            AT,
            ANGLE,
            PLANE,
        ],
        op: Op::Slot,
    },
    Builtin {
        names: &["slot_center", "slot_center_to_center", "slot_cc"],
        params: &[
            p(
                &["distance", "separation", "center_separation"],
                Kind::Num,
                REQ,
            ),
            p(&["width", "d", "diameter", "h"], Kind::Num, REQ),
            AT,
            ANGLE,
            PLANE,
        ],
        op: Op::SlotCenter,
    },
    Builtin {
        names: &["ellipse", "ellipse_profile"],
        params: &[
            p(&["rx", "x_radius", "a"], Kind::Num, REQ),
            p(&["ry", "y_radius", "b"], Kind::Num, REQ),
            AT,
            ANGLE,
            PLANE,
        ],
        op: Op::Ellipse,
    },
    Builtin {
        names: &["regular_polygon", "regular_poly", "ngon"],
        params: &[
            p(&["diameter", "d", "dia"], Kind::Num, REQ),
            p(&["sides", "n", "side_count", "count"], Kind::Num, REQ),
            AT,
            ANGLE,
            p(
                &["across_flats", "flats", "inscribed"],
                Kind::Bool,
                Default::Bool(false),
            ),
            PLANE,
        ],
        op: Op::RegularPolygon,
    },
    Builtin {
        names: &["polygon", "poly"],
        params: &[p(&["points", "pts"], Kind::Points, REQ), PLANE],
        op: Op::Polygon,
    },
    Builtin {
        names: &["polyline", "path", "wire"],
        params: &[p(&["points", "pts", "segments"], Kind::Points, REQ), PLANE],
        op: Op::Polyline,
    },
    Builtin {
        names: &["arc", "three_point_arc", "threepointarc"],
        params: &[
            p(&["through", "via", "mid"], Kind::Vec2, REQ),
            p(&["to", "end"], Kind::Vec2, REQ),
        ],
        op: Op::Arc,
    },
    Builtin {
        names: &["radius_arc", "radiusarc", "arc_radius"],
        params: &[
            p(&["to", "end"], Kind::Vec2, REQ),
            p(&["r", "radius"], Kind::Num, REQ),
            p(
                &["large", "large_arc", "long"],
                Kind::Bool,
                Default::Bool(false),
            ),
        ],
        op: Op::RadiusArc,
    },
    Builtin {
        names: &["tangent_arc", "tangentarc"],
        params: &[p(&["to", "end"], Kind::Vec2, REQ)],
        op: Op::TangentArc,
    },
    Builtin {
        names: &["spline", "bspline", "interp_spline"],
        params: &[
            p(&["points", "pts", "through"], Kind::Points2, REQ),
            p(&["tangents", "tangent"], Kind::Points, Default::Absent),
        ],
        op: Op::Spline,
    },
    Builtin {
        names: &["outline", "face_profile", "convert"],
        params: &[p(&["face", "faces", "selection"], Kind::Faces, REQ)],
        op: Op::Outline,
    },
    Builtin {
        names: &["offset2d", "offset_2d", "offset_profile"],
        params: &[PROFILE, OFFSET_DISTANCE, OFFSET_KIND],
        op: Op::Offset2d,
    },
    Builtin {
        names: &["inset"],
        params: &[PROFILE, OFFSET_DISTANCE, OFFSET_KIND],
        op: Op::Inset,
    },
    Builtin {
        names: &["hull", "convex_hull", "belt"],
        params: &[
            p(&["items", "circles", "points", "shapes"], Kind::Items, REQ),
            p(
                &["radius", "r", "arc_radius", "concave_radius"],
                Kind::Num,
                Default::Absent,
            ),
            p(&["plane", "on", "workplane"], Kind::Plane, Default::Absent),
        ],
        op: Op::Hull,
    },
    Builtin {
        names: &["fillet2d", "fillet_2d", "sketch_fillet", "round_corners"],
        params: &[
            PROFILE,
            p(&["radius", "r"], Kind::Num, REQ),
            p(
                &["at", "corners", "corner", "points"],
                Kind::Points2,
                Default::Absent,
            ),
        ],
        op: Op::Fillet2d,
    },
    Builtin {
        names: &["extrude", "extruded", "prism"],
        params: &[PROFILE, DISTANCE, SYMMETRIC],
        op: Op::Extrude,
    },
    Builtin {
        names: &["pad", "boss", "extrude_add"],
        params: &[SHAPE, PROFILE, DISTANCE, SYMMETRIC],
        op: Op::Pad,
    },
    Builtin {
        names: &["pocket", "cut_extrude", "extrude_cut"],
        params: &[
            SHAPE,
            PROFILE,
            p(&["depth", "distance", "d"], Kind::Num, Default::Absent),
            p(
                &["through", "through_all", "thru"],
                Kind::Bool,
                Default::Bool(false),
            ),
            SYMMETRIC,
        ],
        op: Op::Pocket,
    },
    Builtin {
        names: &["revolve", "revolved", "lathe"],
        params: &[PROFILE, REV_ANGLE, REV_AXIS, REV_ORIGIN],
        op: Op::Revolve,
    },
    Builtin {
        names: &["revolution", "revolve_add"],
        params: &[SHAPE, PROFILE, REV_ANGLE, REV_AXIS, REV_ORIGIN],
        op: Op::Revolution,
    },
    Builtin {
        names: &["groove", "revolve_cut", "cut_revolve"],
        params: &[SHAPE, PROFILE, REV_ANGLE, REV_AXIS, REV_ORIGIN],
        op: Op::Groove,
    },
    Builtin {
        names: &["path3d", "path_3d", "spine", "sweep_path", "polyline3d"],
        params: &[p(&["points", "pts", "segments"], Kind::Path3, REQ)],
        op: Op::Path3d,
    },
    Builtin {
        names: &["helix", "coil", "helical_path"],
        params: &[
            p(&["pitch", "lead"], Kind::Num, REQ),
            p(&["height", "h", "length"], Kind::Num, REQ),
            p(&["radius", "r"], Kind::Num, REQ),
            LEFT_HAND,
            p(
                &["at", "center", "base", "origin"],
                Kind::Vec3,
                Default::Vec3([0.0, 0.0, 0.0]),
            ),
        ],
        op: Op::Helix,
    },
    Builtin {
        names: &["thread", "threads", "iso_thread", "metric_thread"],
        params: &[
            SHAPE,
            THREAD_SPEC,
            THREAD_LENGTH,
            THREAD_AT,
            THREAD_AXIS,
            EXTERNAL,
            INTERNAL,
            MODELED,
            LEFT_HAND,
        ],
        op: Op::Thread,
    },
    Builtin {
        names: &["threaded_rod", "thread_rod", "screw_rod"],
        params: &[
            THREAD_SPEC,
            THREAD_LENGTH,
            THREAD_AT,
            THREAD_AXIS,
            EXTERNAL,
            INTERNAL,
            MODELED,
            LEFT_HAND,
        ],
        op: Op::ThreadRod,
    },
    Builtin {
        names: &["sweep", "pipe", "swept"],
        params: &[PROFILE, SWEEP_PATH],
        op: Op::Sweep,
    },
    Builtin {
        names: &["sweep_add", "pipe_add", "add_sweep"],
        params: &[SHAPE, PROFILE, SWEEP_PATH],
        op: Op::SweepAdd,
    },
    Builtin {
        names: &["sweep_cut", "pipe_cut", "cut_sweep"],
        params: &[SHAPE, PROFILE, SWEEP_PATH],
        op: Op::SweepCut,
    },
    Builtin {
        names: &["loft", "thru_sections", "lofted", "blend"],
        params: &[LOFT_PROFILES, LOFT_RULED],
        op: Op::Loft,
    },
    Builtin {
        names: &["loft_add", "add_loft"],
        params: &[SHAPE, LOFT_PROFILES, LOFT_RULED],
        op: Op::LoftAdd,
    },
    Builtin {
        names: &["loft_cut", "cut_loft"],
        params: &[SHAPE, LOFT_PROFILES, LOFT_RULED],
        op: Op::LoftCut,
    },
    Builtin {
        names: &["shell", "hollow", "shelled"],
        params: &[
            SHAPE,
            p(
                &["faces", "open_faces", "openings", "remove", "selection"],
                Kind::Faces,
                REQ,
            ),
            p(&["thickness", "t", "wall", "amount"], Kind::Num, REQ),
        ],
        op: Op::Shell,
    },
    Builtin {
        names: &["draft", "taper"],
        params: &[
            SHAPE,
            p(&["faces", "selection"], Kind::Faces, REQ),
            p(&["angle", "draft_angle", "degrees"], Kind::Num, REQ),
            p(
                &["neutral_plane", "neutral", "plane", "pull_plane"],
                Kind::Plane,
                REQ,
            ),
            p(
                &["pull", "pull_direction", "direction", "dir"],
                Kind::Vec3,
                Default::Absent,
            ),
        ],
        op: Op::Draft,
    },
    Builtin {
        names: &["full_round", "full_round_fillet", "fullround"],
        params: &[SHAPE, p(&["face", "faces", "selection"], Kind::Faces, REQ)],
        op: Op::FullRound,
    },
    Builtin {
        names: &["rib", "web", "gusset"],
        params: &[
            SHAPE,
            p(&["points", "pts", "path", "segments"], Kind::Points, REQ),
            p(&["thickness", "t", "width", "w"], Kind::Num, REQ),
            PLANE,
            p(
                &["draft", "draft_angle", "angle"],
                Kind::Num,
                Default::Num(0.0),
            ),
            p(
                &["direction", "dir", "toward", "grow"],
                Kind::Vec2,
                Default::Absent,
            ),
        ],
        op: Op::Rib,
    },
    Builtin {
        names: &["max_fillet", "max_radius", "largest_fillet"],
        params: &[
            SHAPE,
            EDGES,
            p(&["tol", "tolerance"], Kind::Num, Default::Num(0.01)),
        ],
        op: Op::MaxFillet,
    },
    Builtin {
        names: &["printability", "print_check", "printable"],
        params: &[
            SHAPE,
            p(&["nozzle", "nozzle_diameter"], Kind::Num, Default::Num(0.4)),
            p(
                &["max_overhang", "overhang", "overhang_angle"],
                Kind::Num,
                Default::Num(45.0),
            ),
            p(
                &["bed", "bed_size", "build_volume"],
                Kind::Vec3,
                Default::Absent,
            ),
            p(
                &["up", "up_direction", "build_direction"],
                Kind::Vec3,
                Default::Vec3([0.0, 0.0, 1.0]),
            ),
        ],
        op: Op::Printability,
    },
    Builtin {
        names: &[
            "best_orientation",
            "print_orientation",
            "best_print_orientation",
        ],
        params: &[
            SHAPE,
            p(&["nozzle", "nozzle_diameter"], Kind::Num, Default::Num(0.4)),
            p(
                &["max_overhang", "overhang", "overhang_angle"],
                Kind::Num,
                Default::Num(45.0),
            ),
            p(
                &["bed", "bed_size", "build_volume"],
                Kind::Vec3,
                Default::Absent,
            ),
        ],
        op: Op::BestOrientation,
    },
    Builtin {
        names: &["hole", "drill"],
        params: &[
            SHAPE,
            p(&["face", "on", "faces", "selection"], Kind::Faces, REQ),
            p(
                &[
                    "at", "point", "points", "pos", "position", "location", "center",
                ],
                Kind::Points3,
                REQ,
            ),
            p(&["diameter", "d", "dia"], Kind::Num, REQ),
            p(&["depth", "distance"], Kind::Num, Default::Absent),
            p(
                &["through", "through_all", "thru"],
                Kind::Bool,
                Default::Bool(false),
            ),
            p(
                &["cbore_diameter", "counterbore_diameter", "cbore_d"],
                Kind::Num,
                Default::Absent,
            ),
            p(
                &["cbore_depth", "counterbore_depth"],
                Kind::Num,
                Default::Absent,
            ),
            p(
                &["csk_diameter", "countersink_diameter", "csk_d"],
                Kind::Num,
                Default::Absent,
            ),
            p(
                &["csk_angle", "countersink_angle"],
                Kind::Num,
                Default::Absent,
            ),
        ],
        op: Op::Hole,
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
    Builtin {
        names: &["sin"],
        params: &[ANGLE_DEG],
        op: Op::Sin,
    },
    Builtin {
        names: &["cos"],
        params: &[ANGLE_DEG],
        op: Op::Cos,
    },
    Builtin {
        names: &["tan"],
        params: &[ANGLE_DEG],
        op: Op::Tan,
    },
    Builtin {
        names: &["asin"],
        params: &[NUM_X],
        op: Op::Asin,
    },
    Builtin {
        names: &["acos"],
        params: &[NUM_X],
        op: Op::Acos,
    },
    Builtin {
        names: &["atan"],
        params: &[NUM_X],
        op: Op::Atan,
    },
    Builtin {
        names: &["atan2"],
        params: &[p(&["y"], Kind::Num, REQ), p(&["x"], Kind::Num, REQ)],
        op: Op::Atan2,
    },
    Builtin {
        names: &["radians"],
        params: &[ANGLE_DEG],
        op: Op::Radians,
    },
    Builtin {
        names: &["degrees"],
        params: &[p(&["rad", "radians", "x"], Kind::Num, REQ)],
        op: Op::Degrees,
    },
    Builtin {
        names: &["round"],
        params: &[
            NUM_X,
            p(
                &["digits", "ndigits", "places"],
                Kind::Num,
                Default::Num(0.0),
            ),
        ],
        op: Op::Round,
    },
    Builtin {
        names: &["floor"],
        params: &[NUM_X],
        op: Op::Floor,
    },
    Builtin {
        names: &["ceil", "ceiling"],
        params: &[NUM_X],
        op: Op::Ceil,
    },
    Builtin {
        names: &["pow", "power"],
        params: &[
            p(&["x", "base"], Kind::Num, REQ),
            p(&["y", "exponent", "exp"], Kind::Num, REQ),
        ],
        op: Op::Pow,
    },
];

const NUM_X: Param = p(&["x"], Kind::Num, REQ);
const ANGLE_DEG: Param = p(&["angle", "deg", "degrees", "x"], Kind::Num, REQ);

const CONSTANTS: &[&str] = &[
    "pi", "X", "Y", "Z", "XY", "XZ", "YZ", "true", "false", "True", "False",
];

fn constant<S>(name: &str) -> Option<Value<S>> {
    Some(match name {
        "pi" => Value::Num(std::f64::consts::PI),
        "XY" => Value::Plane(PLANE_XY),
        "XZ" => Value::Plane(PLANE_XZ),
        "YZ" => Value::Plane(PLANE_YZ),
        "X" => Value::Vector(vec![1.0, 0.0, 0.0]),
        "Y" => Value::Vector(vec![0.0, 1.0, 0.0]),
        "Z" => Value::Vector(vec![0.0, 0.0, 1.0]),
        "true" | "True" => Value::Bool(true),
        "false" | "False" => Value::Bool(false),
        _ => return None,
    })
}

/// Sine and cosine of an angle in degrees, exact at multiples of 90 degrees.
fn sin_cos_deg(deg: f64) -> (f64, f64) {
    let r = deg.rem_euclid(360.0);
    if r % 90.0 == 0.0 {
        // `rem_euclid` rounds a tiny negative angle up to exactly 360, so wrap the quarter.
        return match (r / 90.0) as u8 % 4 {
            0 => (0.0, 1.0),
            1 => (1.0, 0.0),
            2 => (0.0, -1.0),
            _ => (-1.0, 0.0),
        };
    }
    r.to_radians().sin_cos()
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
            Default::Vec2(v) => format!("{}=[{}, {}]", p.names[0], v[0], v[1]),
            Default::Xy => format!("{}=XY", p.names[0]),
            Default::Absent => format!("[{}]", p.names[0]),
        })
        .collect();
    format!("{}({})", b.names[0], params.join(", "))
}

fn known_functions() -> String {
    let names: Vec<&str> = BUILTINS
        .iter()
        .map(|b| b.names[0])
        .chain(SELECTORS.iter().map(|(n, _, _)| *n))
        .chain(["distance"])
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
    "concave",
    "convex",
];

fn selector_usage(fname: &str) -> String {
    format!(
        "Usage: `part.{fname}(\">Z\", \"%CIRCLE\", type=\"circle\", created_by=bore, \
         radius=3, min_radius=, max_radius=, min_length= / min_area=, max_length= / \
         max_area=, min_x=, max_x=, min_y=, max_y=, min_z=, max_z=, concave=true / \
         convex=true (edges))`; all filters must hold."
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

/// Names an agent tries for a bounding-box query, which the language does not have.
const BBOX_QUERIES: &[&str] = &["bbox", "bounding_box", "bounds", "boundingbox"];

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
    /// The position of the value of the named statement being evaluated (`None` for a bare
    /// statement): a call at this position is the whole statement.
    stmt_value: Option<Pos>,
    /// The fillet and chamfer statements evaluated so far, in order.
    rounds: std::cell::RefCell<Vec<Round<K::Shape>>>,
    /// Steps without effect found so far ([`Model::warnings`]).
    warnings: std::cell::RefCell<Vec<LangError>>,
    /// Point-contact warnings of the statement being evaluated, with the profile each one
    /// is about. A later profile boolean on that profile replaces its warning; the rest go
    /// to `warnings` when the statement ends ([`Ev::flush_contacts`]).
    contacts: std::cell::RefCell<Vec<(Rc<K::Shape>, LangError)>>,
    /// Selection echo lines so far ([`Model::echoes`]).
    echoes: std::cell::RefCell<Vec<Echo>>,
    /// Lines of the calls whose result's self-intersection check did not finish
    /// ([`Model::notes`]).
    unchecked: std::cell::RefCell<Vec<usize>>,
    /// Calls that worked with another value than the given one (a fillet at the nudged
    /// radius ([`NUDGE`]), a shell with a negative thickness): line and note text
    /// ([`Model::notes`]).
    call_notes: std::cell::RefCell<Vec<(usize, String)>>,
    /// Reports of the `printability` calls so far ([`Model::printability`]).
    prints: std::cell::RefCell<Vec<Rc<crate::Printability>>>,
    /// Results of the `best_orientation` calls so far ([`Model::orientations`]).
    orientations: std::cell::RefCell<Vec<Rc<crate::BestOrientation>>>,
    /// Set by [`select_part`]: a selector that matches nothing gives an empty selection and
    /// stores why here, instead of an error.
    no_match: Option<std::cell::RefCell<Option<String>>>,
    /// The failing edges of the last `fillet` error that found edges failing alone
    /// ([`FAIL_ALONE_CAUSE`]); [`Ev::with_largest_radius`] takes it.
    fail_alone: std::cell::RefCell<Option<Selection>>,
    /// The orders that [`Ev::two_steps`] and [`Ev::chain_steps`] built and that failed, as an
    /// error names them; the fail-together error takes them.
    steps_tried: std::cell::RefCell<Vec<String>>,
    /// The last `fillet` error already holds the largest-radius sentence of its own
    /// selection (the other edges of a boss-ring split, [`Ev::rings_after_rest`]); the call
    /// keeps it as is.
    radius_noted: std::cell::Cell<bool>,
    /// Loose shapes: results of `+`, `-`, `&` (or their calls) that hold separate solids,
    /// each with the error of the boolean that made them separate. Such a value is a tool until it is joined
    /// to one part or cut from one; the error fires where one part is needed (the output, a
    /// part operation). The list holds the shapes, so their addresses stay unique.
    loose: std::cell::RefCell<Vec<(Rc<K::Shape>, LangError)>>,
    /// The shape booleans evaluated so far (`+`, `-`, `&` and their calls), so a fillet can
    /// rebuild a part in another order ([`Ev::join_later_fillet`]).
    booleans: std::cell::RefCell<Vec<Boolean<K::Shape>>>,
    /// The union statements whose name holds their result now, with the names of the
    /// parts they join ([`union_operands`]).
    unions: Vec<(String, Vec<String>)>,
}

/// The first result of a boolean that split its part, with the split error.
type SplitResult<S> = std::cell::RefCell<Option<(Rc<S>, LangError)>>;

/// A boolean that made a shape value: `out = a op b`, in statement `stmt`.
struct Boolean<S> {
    out: Rc<S>,
    op: BooleanOp,
    a: Rc<S>,
    b: Rc<S>,
    stmt: String,
}

impl<'k, K: Kernel> Ev<'k, K> {
    fn new(k: &'k K) -> Self {
        Ev {
            k,
            env: Vec::new(),
            stmt: String::new(),
            stmt_value: None,
            rounds: std::cell::RefCell::new(Vec::new()),
            warnings: std::cell::RefCell::new(Vec::new()),
            contacts: std::cell::RefCell::new(Vec::new()),
            echoes: std::cell::RefCell::new(Vec::new()),
            unchecked: std::cell::RefCell::new(Vec::new()),
            call_notes: std::cell::RefCell::new(Vec::new()),
            prints: std::cell::RefCell::new(Vec::new()),
            orientations: std::cell::RefCell::new(Vec::new()),
            no_match: None,
            fail_alone: std::cell::RefCell::new(None),
            steps_tried: std::cell::RefCell::new(Vec::new()),
            radius_noted: std::cell::Cell::new(false),
            loose: std::cell::RefCell::new(Vec::new()),
            booleans: std::cell::RefCell::new(Vec::new()),
            unions: Vec::new(),
        }
    }

    /// Moves the point-contact warnings of the statement that just ended to `warnings`.
    fn flush_contacts(&self) {
        let pending = self.contacts.take();
        self.warnings
            .borrow_mut()
            .extend(pending.into_iter().map(|(_, w)| w));
    }

    /// Records the shape boolean `out = a op b` when it gave a shape.
    fn record_boolean(
        &self,
        op: BooleanOp,
        a: &Rc<K::Shape>,
        b: &Rc<K::Shape>,
        out: Result<Value<K::Shape>, LangError>,
    ) -> Result<Value<K::Shape>, LangError> {
        if let Ok(Value::Shape(s)) = &out {
            self.booleans.borrow_mut().push(Boolean {
                out: Rc::clone(s),
                op,
                a: Rc::clone(a),
                b: Rc::clone(b),
                stmt: self.stmt.clone(),
            });
        }
        out
    }

    /// The error of the boolean that made `s` a loose shape of separate solids, if it is one.
    fn loose_error(&self, s: &K::Shape) -> Option<LangError> {
        self.loose
            .borrow()
            .iter()
            .find(|(l, _)| std::ptr::eq(&**l, s))
            .map(|(_, e)| e.clone())
    }

    /// Marks the shape of `v` as a loose shape with the error `e`.
    fn mark_loose(&self, v: &Value<K::Shape>, e: LangError) {
        if let Value::Shape(s) = v {
            self.loose.borrow_mut().push((Rc::clone(s), e));
        }
    }

    /// `v`, marked as a loose shape with the error `e` when its shape holds more than one
    /// solid: the result of an operation on a loose shape that leaves it separate.
    fn still_loose(
        &self,
        v: Value<K::Shape>,
        e: Option<LangError>,
    ) -> Result<Value<K::Shape>, LangError> {
        if let (Some(e), Value::Shape(s)) = (e, &v) {
            if self.k.metrics(s).is_ok_and(|m| m.solids > 1) {
                self.mark_loose(&v, e);
            }
        }
        Ok(v)
    }
}

/// Name of the inspected part inside [`select_part`].
const PICK_PART: &str = "part";

/// What `selector` picks on `part`. `selector` is a selector call as written after a part
/// (`faces(">Z")`, `edges("|Z", min_x=10)`), with literal arguments; positions in errors
/// count inside `selector`. A selector that matches nothing gives an empty pick.
pub(crate) fn select_part<K: Kernel>(
    k: &K,
    part: &Rc<K::Shape>,
    selector: &str,
) -> Result<crate::Pick, LangError> {
    let forms = || {
        format!(
            "Write one selector call as after a part, e.g. `faces(\">Z\")`, \
             `edges(\"|Z\", min_x=10)`, `faces(type=\"cylinder\")`, `face(\">Z\").edges()`. {} {}",
            selector_usage("faces"),
            select::SELECTOR_SYNTAX
        )
    };
    let parsed = crate::parser::parse_expr(selector).map_err(|e| LangError {
        hint: format!("{} {}", e.hint, forms()),
        ..e
    })?;
    if let ExprKind::Bin(..) = parsed.kind {
        return Err(err(
            parsed.pos,
            "a selector here is one selector call; `+`, `-` and `&` of selections are not \
             supported.",
            format!("Inspect each selection with its own selector. {}", forms()),
        ));
    }
    // The leftmost call of a method chain takes the part as its receiver.
    fn on_part(e: Expr) -> Result<Expr, (Pos, String, &'static str)> {
        let kind = match e.kind {
            ExprKind::Method { recv, name, args } => ExprKind::Method {
                recv: Box::new(on_part(*recv)?),
                name,
                args,
            },
            ExprKind::Call { name, args }
                if SELECTORS.iter().any(|(n, _, _)| *n == name.to_lowercase()) =>
            {
                if let Some(a) = args.first().filter(|a| a.keyword.is_none()) {
                    if let ExprKind::Var(part) = &a.value.kind {
                        return Err((
                            a.pos,
                            format!(
                                "the selector takes no part argument (`{part}`): the part \
                                 is given apart from the selector."
                            ),
                            "Drop the part from the selector; choose the part with \
                             `--part NAME` (MCP `part`).",
                        ));
                    }
                }
                ExprKind::Method {
                    recv: Box::new(Expr {
                        kind: ExprKind::Var(PICK_PART.to_string()),
                        pos: e.pos,
                    }),
                    name,
                    args,
                }
            }
            _ => {
                return Err((
                    e.pos,
                    "the selector must start with `faces(...)`, `edges(...)`, `face(...)` or \
                     `edge(...)`."
                        .into(),
                    "",
                ))
            }
        };
        Ok(Expr { kind, pos: e.pos })
    }
    let expr = on_part(parsed).map_err(|(pos, message, hint)| {
        err(pos, message, format!("{hint} {}", forms()).trim_start())
    })?;
    let mut ev = Ev::new(k);
    ev.env
        .push((PICK_PART.to_string(), Value::Shape(Rc::clone(part))));
    ev.no_match = Some(std::cell::RefCell::new(None));
    let value = ev.eval(&expr).map_err(|e| {
        if e.message.starts_with("unknown name") {
            LangError {
                hint: "A selector here sees no names of the model: write each value as a \
                       literal, e.g. `min_x=10`, `type=\"circle\"`, `concave=true` \
                       (`created_by=name` takes a statement name)."
                    .into(),
                ..e
            }
        } else {
            e
        }
    })?;
    match value {
        Value::Selection(sel, _) => Ok(crate::Pick {
            selection: Rc::unwrap_or_clone(sel),
            no_match: ev.no_match.and_then(std::cell::RefCell::into_inner),
        }),
        v => Err(err(
            expr.pos,
            format!("the selector gives {}, not faces or edges.", v.type_name()),
            forms(),
        )),
    }
}

/// A fillet or chamfer statement that succeeded. Its faces and edges carry `stmt` as tag.
struct Round<S> {
    stmt: String,
    /// `fillet` or `chamfer`.
    fname: &'static str,
    /// How the statement names the part it changed (`` `cut` ``, or "an unnamed shape").
    input: String,
    /// The part before the statement.
    part: Rc<S>,
    /// The part the statement made.
    out: Rc<S>,
    /// The fillet radius or chamfer size.
    size: f64,
    /// The selected sharp edges, as indices into the edges of `part`.
    edges: Vec<usize>,
}

/// Evaluates the whole `program`.
pub(crate) fn run<K: Kernel>(k: &K, program: &Program) -> Result<Model<K::Shape>, LangError> {
    run_warned(k, program).map_err(|f| f.error)
}

/// [`run`] whose failure also holds the warnings raised before the error.
pub(crate) fn run_warned<K: Kernel>(
    k: &K,
    program: &Program,
) -> Result<Model<K::Shape>, EvalFailure> {
    // The time window of this evaluation; a caller's window (`--timeout`) wins.
    let _window = deadline::Scope::start(deadline::default_limit());
    let mut run = Run::new(k);
    for stmt in &program.statements {
        if let Err(error) = run.step(stmt) {
            let warnings = run.warnings();
            return Err(EvalFailure { error, warnings });
        }
    }
    let warnings = run.warnings();
    run.finish(program, None)
        .map_err(|error| EvalFailure { error, warnings })
}

/// Evaluates `program` up to the last assignment of `part`, which is the output part.
/// `None`: the whole program.
pub(crate) fn run_part<K: Kernel>(
    k: &K,
    program: &Program,
    part: Option<&str>,
) -> Result<Model<K::Shape>, PartEvalError> {
    let _window = deadline::Scope::start(deadline::default_limit());
    let mut run = Run::new(k);
    let statements = &program.statements;
    let end = match part {
        None => statements.len(),
        Some(name) => statements
            .iter()
            .rposition(|s| s.name.as_deref() == Some(name))
            .map_or(0, |i| i + 1),
    };
    for (i, stmt) in statements[..end].iter().enumerate() {
        if let Err(e) = run.step(stmt) {
            return Err(PartEvalError {
                message: e.to_string(),
                last_part: run.last_part(program, i),
                warnings: run.warnings(),
            });
        }
    }
    if let Some(name) = part.filter(|n| !run.is_part(n)) {
        let what = match run.ev.env.iter().find(|(n, _)| n == name) {
            Some((_, v)) => format!("`{name}` is {}, not a part.", v.type_name()),
            None => format!("no part named `{name}`."),
        };
        // The rest is evaluated only to list its parts.
        let stop = statements[end..]
            .iter()
            .find_map(|s| run.step(s).err())
            .map_or(String::new(), |e| {
                format!(" before the error at line {}", e.line)
            });
        let parts: Vec<String> = run
            .ev
            .env
            .iter()
            .filter(|(n, _)| run.is_part(n))
            .map(|(n, _)| format!("`{n}`"))
            .collect();
        let parts = if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(", ")
        };
        return Err(PartEvalError {
            message: format!("{what} Hint: parts of the model{stop}: {parts}."),
            last_part: None,
            warnings: Vec::new(),
        });
    }
    let last_part = run.last_part(program, end);
    let warnings = run.warnings();
    run.finish(program, part.map(|name| (name, end)))
        .map_err(|e| PartEvalError {
            message: e.to_string(),
            last_part,
            warnings,
        })
}

/// The function name of the bare statement `value`, in lower case.
fn bare_name(value: &Expr) -> String {
    match &value.kind {
        ExprKind::Call { name, .. } | ExprKind::Method { name, .. } => name.to_lowercase(),
        _ => String::new(),
    }
}

/// Whether the outermost operation of `value` moves, copies or groups shapes, so that all
/// faces of its result count as made by the statement (`created_by=<name>`).
fn places_shapes(value: &Expr) -> bool {
    find_builtin(&bare_name(value)).is_some_and(|b| {
        matches!(
            b.op,
            Op::Move
                | Op::Rotate
                | Op::Mirror
                | Op::PatternLinear
                | Op::PatternCircular
                | Op::Group
        )
    })
}

/// First character of the [`SubShape::made_by`] name that marks the result of a union
/// statement (`body = plate + boss` marks it `+body`). A cut turns it into the plain name
/// on its tool ([`Ev::tool_marked`]); on the union's own result `created_by=body` does not
/// match it, since all its faces would match.
const UNION_MARK: char = '+';

/// The names of the parts a union statement joins (`plate + boss.move(...)` gives `plate`,
/// `boss`), when the outermost operation of `value` is `+` or `union`. Operands that start
/// with no name (an inline primitive) give none.
fn union_operands(value: &Expr) -> Option<Vec<String>> {
    fn root(e: &Expr) -> Option<&str> {
        match &e.kind {
            ExprKind::Var(n) => Some(n),
            ExprKind::Method { recv, .. } => root(recv),
            _ => None,
        }
    }
    fn operands<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
        match &e.kind {
            ExprKind::Bin(BinOp::Add, a, b) => {
                operands(a, out);
                operands(b, out);
            }
            _ => out.push(e),
        }
    }
    let union_call = find_builtin(&bare_name(value)).is_some_and(|b| b.op == Op::Union);
    let mut items = Vec::new();
    match &value.kind {
        ExprKind::Bin(BinOp::Add, ..) => operands(value, &mut items),
        ExprKind::Call { args, .. } if union_call => {
            items.extend(args.iter().map(|a| &a.value));
        }
        ExprKind::Method { recv, args, .. } if union_call => {
            items.push(recv);
            items.extend(args.iter().map(|a| &a.value));
        }
        _ => return None,
    }
    let mut names: Vec<String> = Vec::new();
    for n in items.into_iter().filter_map(root) {
        if !names.iter().any(|m| m == n) {
            names.push(n.to_string());
        }
    }
    Some(names)
}

/// Whether `stmt` is a `material(...)` statement.
fn is_material(stmt: &Stmt) -> bool {
    stmt.name.is_none() && bare_name(&stmt.value) == "material"
}

/// One evaluation of a program, statement by statement.
struct Run<'k, K: Kernel> {
    ev: Ev<'k, K>,
    checks: Vec<Check>,
    mass_checks: Vec<checks::MassCheck>,
    /// Density in g/cm³ and the position of its `material` statement.
    density: Option<(f64, Pos)>,
}

impl<'k, K: Kernel> Run<'k, K> {
    fn new(k: &'k K) -> Self {
        Run {
            ev: Ev::new(k),
            checks: Vec::new(),
            mass_checks: Vec::new(),
            density: None,
        }
    }

    /// The warnings raised so far, each once, in the order first raised.
    fn warnings(&self) -> Vec<LangError> {
        crate::session::each_once(&self.ev.warnings.borrow())
    }

    /// Whether `name` holds a shape now.
    fn is_part(&self, name: &str) -> bool {
        self.ev
            .env
            .iter()
            .any(|(n, v)| n == name && matches!(v, Value::Shape(_)))
    }

    /// The part assigned last before statement `at`, if [`run_part`] can evaluate it. It
    /// cannot when a statement from `at` on assigns the name again (it would not stop before
    /// that one), or when a mass check before the part has no `material` in the program.
    fn last_part(&self, program: &Program, at: usize) -> Option<String> {
        let (done, rest) = program.statements.split_at(at);
        let (name, pos) = done
            .iter()
            .rev()
            .filter_map(|s| Some((s.name.as_deref()?, s.pos)))
            .find(|(n, _)| self.is_part(n))?;
        let again = rest.iter().any(|s| s.name.as_deref() == Some(name));
        let mass_error = !program.statements.iter().any(is_material)
            && self.mass_checks.iter().any(|m| m.pos.line < pos.line);
        (!again && !mass_error).then(|| name.to_string())
    }

    /// Evaluates the next statement.
    fn step(&mut self, stmt: &Stmt) -> Result<(), LangError> {
        let ev = &mut self.ev;
        let Some(name) = &stmt.name else {
            // Errors and tags inside the arguments name the statement by its function.
            ev.stmt = bare_name(&stmt.value);
            ev.stmt_value = None;
            let bare = ev.bare(&stmt.value);
            ev.flush_contacts();
            match stopped_in(bare, stmt.value.pos)? {
                checks::Bare::Expect { checks: c, mass } => {
                    self.checks.extend(c);
                    self.mass_checks.extend(mass);
                }
                checks::Bare::Material(d) => {
                    if let Some((_, first)) = self.density {
                        return Err(err(
                            stmt.value.pos,
                            format!(
                                "a second `material`: the density is already set at line {}.",
                                first.line
                            ),
                            "A model is one part with one material; keep one `material` \
                             statement.",
                        ));
                    }
                    self.density = Some((d, stmt.value.pos));
                }
            }
            return Ok(());
        };
        ev.stmt.clone_from(name);
        ev.stmt_value = Some(stmt.value.pos);
        if CONSTANTS.contains(&name.as_str()) {
            return Err(err(
                stmt.pos,
                format!("`{name}` is a built-in constant and cannot be assigned."),
                "Choose another name.",
            ));
        }
        let v = ev.eval(&stmt.value);
        ev.flush_contacts();
        let mut v = stopped_in(v, stmt.value.pos)?;
        ev.unions.retain(|(n, _)| n != name);
        if let Value::Shape(s) = &mut v {
            ev.not_empty(stmt.value.pos, s)?;
            let union = union_operands(&stmt.value);
            let mark = match &union {
                Some(_) => Some(format!("{UNION_MARK}{name}")),
                None => places_shapes(&stmt.value).then(|| name.clone()),
            };
            if let Some(ops) = union {
                ev.unions.push((name.clone(), ops));
            }
            if let Some(mark) = mark {
                let marked =
                    ev.k.marked(s, &mark)
                        .map_err(|e| kernel_err(stmt.value.pos, &format!("`{name}`"), e))?;
                // A group or a pattern of one shape is that shape, under its other names too.
                let one = std::mem::replace(s, Rc::new(marked));
                if let Some(e) = ev.loose_error(&one) {
                    ev.loose.get_mut().push((Rc::clone(s), e));
                }
                ev.replace_shape(&one, s);
            }
        }
        match ev.env.iter_mut().find(|(n, _)| n == name) {
            Some(slot) => slot.1 = v,
            None => ev.env.push((name.clone(), v)),
        }
        Ok(())
    }

    /// The model after the last evaluated statement. `cut`: the output part, which must be
    /// one, and the number of statements evaluated; `None`: all statements are evaluated and
    /// the program names the output.
    fn finish(
        self,
        program: &Program,
        cut: Option<(&str, usize)>,
    ) -> Result<Model<K::Shape>, LangError> {
        let left_out = cut.map_or(&[][..], |(_, end)| &program.statements[end..]);
        let Run {
            ev,
            mut checks,
            mut mass_checks,
            density,
        } = self;
        // Mass checks before the cut whose `material` comes after it.
        let mut unweighed: Vec<(usize, String)> = Vec::new();
        if density.is_none() && left_out.iter().any(is_material) {
            unweighed.extend(mass_checks.drain(..).map(|m| {
                (
                    m.pos.line,
                    "not checked: it needs the `material` that is left out".to_string(),
                )
            }));
        }
        for m in mass_checks {
            let Some((d, _)) = density else {
                return Err(err(
                    m.pos,
                    "`expect(mass=...)` needs a density, but the model has no `material`.",
                    "Add a line `material(result, \"steel\")` (or `material(result, \
                 density=7.85)`, g/cm3); mass in g = volume mm³ × density / 1000.",
                ));
            };
            checks.push(Check {
                pos: m.pos,
                quantity: "mass".to_string(),
                measured: m.volume * d / 1000.0,
                expected: m.expected,
                tol: m.tol,
            });
        }
        checks.sort_by_key(|c| (c.pos.line, c.pos.col));
        let is_shape = |name: &str| {
            ev.env
                .iter()
                .any(|(n, v)| n == name && matches!(v, Value::Shape(_)))
        };
        let result_name = if let Some((name, _)) = cut {
            name.to_string()
        } else if let Some((_, v)) = ev.env.iter().find(|(n, _)| n == "result") {
            if !matches!(v, Value::Shape(_)) {
                let pos = program
                    .statements
                    .iter()
                    .rev()
                    .find(|s| s.name.as_deref() == Some("result"))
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
                .filter_map(|s| s.name.clone())
                .find(|n| is_shape(n))
                .ok_or_else(|| {
                    err(
                        Pos { line: 1, col: 1 },
                        "the program defines no shape to output.",
                        "Assign the final part to `result`, e.g. `result = box(10, 10, 10)`.",
                    )
                })?
        };
        // A loose union is a tool; the output must be one part. A part named by `--part` is
        // shown as it is, with a note that it is a tool.
        let mut tool_note = None;
        let loose = match ev.env.iter().find(|(n, _)| *n == result_name) {
            Some((_, Value::Shape(s))) => ev.loose_error(s).map(|e| (Rc::clone(s), e)),
            _ => None,
        };
        if let Some((s, mut e)) = loose {
            if cut.is_some() {
                let solids =
                    ev.k.metrics(&s)
                        .map_or(String::new(), |m| format!("{} ", m.solids));
                let line = program
                    .statements
                    .iter()
                    .rev()
                    .find(|st| st.name.as_deref() == Some(result_name.as_str()))
                    .map_or(e.line, |st| st.pos.line);
                tool_note = Some((
                    line,
                    format!(
                        "`{result_name}` is a tool of {solids}separate solids: use it only \
                         joined to a part (`part + {result_name}`, every member touching it) \
                         or cut from one (`part - {result_name}`); as the output it is an \
                         error."
                    ),
                ));
            } else {
                e.hint = format!(
                    "{} A shape of separate solids (a union of disjoint shapes, a cut or `&` \
                     that splits) works only as a tool: join it to the part (`part + tool`, \
                     every member touching the part) or cut it from the part (`part - tool`).",
                    e.hint
                );
                return Err(e);
            }
        }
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
            warnings: ev.warnings.into_inner(),
            checks,
            density: density.map(|(d, _)| d),
            echoes: ev.echoes.into_inner(),
            notes: {
                let mut notes: Vec<(usize, String)> = ev
                    .unchecked
                    .into_inner()
                    .into_iter()
                    .map(|line| {
                        (
                            line,
                            "self-intersection check skipped (too slow)".to_string(),
                        )
                    })
                    .chain(ev.call_notes.into_inner())
                    .chain(unweighed)
                    .chain(tool_note)
                    .collect();
                notes.sort_by_key(|(line, _)| *line);
                notes
                    .into_iter()
                    .map(|(line, text)| format!("line {line}: {text}"))
                    .collect()
            },
            printability: ev.prints.into_inner(),
            orientations: ev.orientations.into_inner(),
            left_out: left_out.len(),
        })
    }
}

/// Puts `new` in place of the shape `old` in `v`, in its lists and as the source of its
/// selections.
fn replace_in<S>(v: &mut Value<S>, old: &Rc<S>, new: &Rc<S>) {
    match v {
        Value::Shape(s) | Value::Selection(_, s) if Rc::ptr_eq(s, old) => *s = Rc::clone(new),
        Value::List(items) => items.iter_mut().for_each(|(v, _)| replace_in(v, old, new)),
        _ => {}
    }
}

impl<K: Kernel> Ev<'_, K> {
    /// Puts `new`, a copy of the shape `old` with the same faces and edges, in place of
    /// `old` everywhere: selections of `old` fit `new`.
    fn replace_shape(&mut self, old: &Rc<K::Shape>, new: &Rc<K::Shape>) {
        for (_, v) in &mut self.env {
            replace_in(v, old, new);
        }
        for round in self.rounds.get_mut() {
            for s in [&mut round.part, &mut round.out] {
                if Rc::ptr_eq(s, old) {
                    *s = Rc::clone(new);
                }
            }
        }
        for b in self.booleans.get_mut() {
            for s in [&mut b.out, &mut b.a, &mut b.b] {
                if Rc::ptr_eq(s, old) {
                    *s = Rc::clone(new);
                }
            }
        }
    }

    /// The tool `b` of a cut in statement `stmt`, marked by that statement: its faces are
    /// what the cut makes. A union statement in the tool ([`UNION_MARK`]) is marked by its
    /// name too, so `created_by=<union>` selects what the union cut.
    fn tool_marked(&self, b: &K::Shape, stmt: &str) -> Result<K::Shape, KernelError> {
        let mut unions: Vec<String> = self
            .k
            .faces(b)?
            .into_iter()
            .flat_map(|f| f.made_by)
            .filter_map(|m| m.strip_prefix(UNION_MARK).map(str::to_string))
            .collect();
        unions.sort_unstable();
        unions.dedup();
        let mut tool = self.k.marked(b, stmt)?;
        for name in unions {
            tool = self.k.marked(&tool, &name)?;
        }
        Ok(tool)
    }

    /// Records a note at the line of `call` when the kernel did not finish the
    /// self-intersection check of `made`, its direct result ([`Kernel::self_check_skipped`]).
    fn note_unchecked(&self, call: Pos, made: &K::Shape) {
        if self.k.self_check_skipped(made) {
            let mut lines = self.unchecked.borrow_mut();
            if !lines.contains(&call.line) {
                lines.push(call.line);
            }
        }
    }

    /// " open toward -Y, volume +2717.99": what the `draft` of statement `self.stmt` from
    /// `part` to `drafted` did ([`draft_openings`] and the volume change), for its echo line.
    /// The drafted faces are the faces tagged `self.stmt` that make the draft angle with
    /// `pull` and were not already on `part` (a reused statement name). A part that cannot be
    /// measured leaves its piece out.
    fn draft_summary(
        &self,
        part: &K::Shape,
        drafted: &K::Shape,
        angle: f64,
        pull: [f64; 3],
    ) -> String {
        let k = self.k;
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let tilt = angle.to_radians().sin().abs();
        let mut out = String::new();
        if let Ok(faces) = k.faces(drafted) {
            let before = k.faces(part).unwrap_or_default();
            // On the same surface: a face trimmed by this draft keeps its surface.
            let close = |a: [f64; 3], b: [f64; 3]| (0..3).all(|j| (a[j] - b[j]).abs() < 1e-7);
            let same = |a: &SubShape, b: &SubShape| match (a.normal, b.normal) {
                (Some(na), Some(nb)) => {
                    let gap = [0, 1, 2].map(|j| a.center[j] - b.center[j]);
                    close(na, nb) && dot(na, gap).abs() < 1e-6
                }
                (None, None) => match (a.axis, b.axis, a.origin, b.origin) {
                    (Some(xa), Some(xb), Some(oa), Some(ob)) => {
                        a.kind == b.kind
                            && dot(xa, xb).abs() > 1.0 - 1e-9
                            && close(oa, ob)
                            && a.radius == b.radius
                    }
                    _ => false,
                },
                _ => false,
            };
            let ours: Vec<usize> = (0..faces.len())
                .filter(|&i| faces[i].tags.contains(&self.stmt))
                .filter(|&i| !before.iter().any(|b| same(&faces[i], b)))
                .collect();
            let meshes = if ours.iter().any(|&i| faces[i].normal.is_none()) {
                let scale = faces
                    .iter()
                    .flat_map(|f| (0..3).map(move |j| f.bbox.max[j] - f.bbox.min[j]))
                    .fold(0.0_f64, f64::max);
                k.face_meshes(drafted, (scale * 1e-3).max(1e-4)).ok()
            } else {
                None
            };
            let dots: Vec<f64> = ours
                .iter()
                .filter_map(|&i| {
                    let n = match faces[i].normal {
                        Some(n) => n,
                        None => mean_normal(meshes.as_ref()?.get(i)?)?,
                    };
                    let d = dot(n, pull);
                    ((d.abs() - tilt).abs() < 1e-3).then_some(d)
                })
                .collect();
            if let Some(text) = draft_openings(&dots, pull) {
                out.push(' ');
                out.push_str(&text);
                out.push(',');
            }
        }
        if let (Ok(before), Ok(after)) = (k.metrics(part), k.metrics(drafted)) {
            let change = after.volume - before.volume;
            let sign = if change >= 0.0 { "+" } else { "" };
            out.push_str(&format!(" volume {sign}{}", num(change)));
        } else {
            out.pop();
        }
        out
    }

    /// Records what `fname` of the current statement picked: the `picked` items, the edges
    /// `added` by tangent propagation and the number of `skipped` smooth edges.
    fn echo(&self, fname: &str, picked: &Selection, added: &[SubShape], skipped: usize) {
        self.echoes
            .borrow_mut()
            .push(echo_line(fname, &self.stmt, picked, added, skipped));
    }

    /// Name of the last variable that holds `shape`.
    fn var_of(&self, shape: &Rc<K::Shape>) -> Option<&str> {
        self.env
            .iter()
            .rev()
            .find(|(_, v)| matches!(v, Value::Shape(s) if Rc::ptr_eq(s, shape)))
            .map(|(n, _)| n.as_str())
    }

    /// A name for the new variable of a hint's example statement: `base` if no variable
    /// bound so far, the statement being evaluated and no constant use it, else the first
    /// free one of `base2`, `base3`, ...
    fn fresh_name(&self, base: &str) -> String {
        let used = |n: &str| {
            n == self.stmt || CONSTANTS.contains(&n) || self.env.iter().any(|(v, _)| v == n)
        };
        if !used(base) {
            return base.to_string();
        }
        (2..)
            .map(|i| format!("{base}{i}"))
            .find(|n| !used(n))
            .expect("a free name")
    }

    /// "`name`" of the variables that hold `shape`, or "an unnamed shape".
    fn name_of(&self, shape: &Rc<K::Shape>) -> String {
        self.name_of_shape(shape)
    }

    /// Why a shell of `part` with the `open` faces failed, if `part` comes from a chain of
    /// fillet statements only, their rounds end at sharp edges, and the part before the
    /// chain shells at thickness `t` (open faces found again by their planes): the cause and
    /// the hint.
    fn round_end_cause(
        &self,
        part: &Rc<K::Shape>,
        open: &[usize],
        t: f64,
    ) -> Option<(String, String)> {
        let k = self.k;
        let faces = k.faces(part).ok()?;
        let log = self.rounds.borrow();
        // The fillet statements that made `part`, latest first. Any other operation between
        // the chain's input and `part` leaves the chain, so it is not proven by the input.
        let mut fillets: Vec<&Round<K::Shape>> = Vec::new();
        let mut at = part;
        while let Some(r) = log.iter().rev().find(|r| Rc::ptr_eq(&r.out, at)) {
            if r.fname != "fillet" {
                break;
            }
            fillets.push(r);
            at = &r.part;
        }
        let first = *fillets.last()?;
        let made_by = |r: &Round<K::Shape>, i: usize| faces[i].tags.contains(&r.stmt);
        let rounds: Vec<usize> = (0..faces.len())
            .filter(|&i| !open.contains(&i) && fillets.iter().any(|r| made_by(r, i)))
            .collect();
        if rounds.is_empty() {
            return None;
        }
        let ends = k.round_end_edges(part, &rounds, open).ok()?;
        if ends.is_empty() {
            return None;
        }
        let before = k.faces(&first.part).ok()?;
        let mut again = Vec::new();
        for &o in open {
            let n = faces.get(o)?.normal?;
            let c = faces[o].center;
            let found: Vec<usize> = (0..before.len())
                .filter(|&i| {
                    before[i].normal.is_some_and(|m| {
                        dot3(m, n) > 1.0 - 1e-9 && dot3(sub3(before[i].center, c), n).abs() < 1e-6
                    })
                })
                .collect();
            if found.is_empty() {
                return None;
            }
            again.extend(found);
        }
        again.sort_unstable();
        again.dedup();
        k.shell(&first.part, &again, t, "").ok()?;
        let edges = k.edges(part).ok()?;
        let named: Vec<String> = ends
            .iter()
            .take(4)
            .filter_map(|&i| edges.get(i).map(|e| describe_item(e, "length")))
            .collect();
        let more = if ends.len() > 4 {
            format!(", and {} more", ends.len() - 4)
        } else {
            String::new()
        };
        let (n, s) = (ends.len(), if ends.len() == 1 { "" } else { "s" });
        let stmt = &first.stmt;
        let input = &first.input;
        // The first statement of the way out, on the part by its name, with a type selector
        // when all named edges have one kind.
        let name = self
            .env
            .iter()
            .find(|(_, v)| matches!(v, Value::Shape(p) if Rc::ptr_eq(p, &first.part)))
            .map_or("part", |(n, _)| n.as_str());
        let kinds: Vec<_> = ends
            .iter()
            .filter_map(|&i| edges.get(i).map(|e| e.kind))
            .collect();
        let pick = if kinds.len() == ends.len() && kinds.iter().all(|&k| k == kinds[0]) {
            format!("{name}.edges(type=\"{}\")", kinds[0].name())
        } else {
            "<those edges>".to_string()
        };
        // 1.6 times the largest round, to 0.1: T111's way out W rounds the corners R8 before
        // R5 rounds (a corner round equal to the rounds is slow, a smaller one fails).
        let largest = fillets.iter().map(|r| r.size).fold(0.0, f64::max);
        let radius = (largest * 16.0).ceil() / 10.0;
        Some((
            format!(
                "The shell works on {input} (the part before `{stmt}`), so the rounds cause it: \
                 they end at {n} sharp edge{s} that {} not rounded: {}{more}. The inward \
                 offset of a round that runs into a sharp edge does not close there.",
                if n == 1 { "is" } else { "are" },
                named.join(", ")
            ),
            format!(
                "Round those edges first, in their own statement, with a radius larger than \
                 the rounds of `{stmt}`: `{c} = {name}.fillet({pick}, {radius})` (check that the \
                 selection holds just those edges). Then make `{stmt}` round `{c}` instead of \
                 {input}, and add `- {c}.edges(created_by={c})` to its edge selection. Or leave \
                 out the rounds that end there. Nothing was changed.",
                c = self.fresh_name("c")
            ),
        ))
    }

    fn eval(&self, e: &Expr) -> Result<Value<K::Shape>, LangError> {
        match &e.kind {
            ExprKind::Num(n) => Ok(Value::Num(*n)),
            ExprKind::Str(s) => Ok(Value::Str(s.clone())),
            ExprKind::Var(name) => self.var(name, e.pos),
            ExprKind::Vector(items) => {
                let values = items
                    .iter()
                    .map(|item| self.eval(item).map(|v| (v, item.pos)))
                    .collect::<Result<Vec<_>, _>>()?;
                if values.iter().all(|(v, _)| matches!(v, Value::Num(_))) {
                    let numbers = values
                        .iter()
                        .filter_map(|(v, _)| match v {
                            Value::Num(n) => Some(*n),
                            _ => None,
                        })
                        .collect();
                    Ok(Value::Vector(numbers))
                } else {
                    Ok(Value::List(values))
                }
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
            ExprKind::Index { recv, index } => {
                let r = self.eval(recv)?;
                let i = self.eval(index)?;
                index_value(r, i, e.pos)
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
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::And => "&",
            BinOp::Pow => "**",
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
            (BinOp::Pow, Value::Num(x), Value::Num(y)) => {
                power(*x, *y).map(Value::Num).ok_or_else(|| {
                    err(
                        pos,
                        format!(
                            "`**` (power, also `^`): `({x}) ** ({y})` has no real finite value."
                        ),
                        POWER_HINT,
                    )
                })
            }
            (BinOp::Pow, _, _) => Err(err(
                pos,
                format!(
                    "`**` (power, also `^`) takes numbers, found {} and {}.",
                    a.type_name(),
                    b.type_name()
                ),
                "Write a power of two numbers, e.g. `r ** 2`, or of one list item, e.g. \
                 `v[0] ** 2`. Shapes, profiles and selections combine with `+` (union), `-` \
                 (difference) and `&` (intersection).",
            )),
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
            (
                BinOp::Add | BinOp::Sub | BinOp::And,
                Value::Profile(x, px),
                Value::Profile(y, py),
            ) => {
                let kop = match op {
                    BinOp::Add => ProfileOp::Union,
                    BinOp::Sub => ProfileOp::Difference,
                    _ => ProfileOp::Intersection,
                };
                let s = self.combine_profiles(pos, &format!("`{sym}`"), kop, (x, px), (y, py))?;
                let s = Rc::new(s);
                // A pending contact warning of an operand gives way to the check of `s`.
                let consumed = {
                    let mut pending = self.contacts.borrow_mut();
                    let before = pending.len();
                    pending.retain(|(p, _)| !Rc::ptr_eq(p, x) && !Rc::ptr_eq(p, y));
                    pending.len() < before
                };
                if kop == ProfileOp::Difference || consumed {
                    if let Some(w) = self.point_contact(pos, &format!("`{sym}`"), &s, px) {
                        self.contacts.borrow_mut().push((Rc::clone(&s), w));
                    }
                }
                Ok(Value::Profile(s, *px))
            }
            (
                BinOp::Add | BinOp::Sub | BinOp::And,
                Value::Selection(x, sx),
                Value::Selection(y, sy),
            ) => self.combine_selections(op, pos, (x, sx), (y, sy)),
            (BinOp::Add, Value::Shape(x), Value::Shape(y)) => {
                let out = self.fuse_loose(pos, "`+` (union)", x, y, UNION_HINT);
                self.record_boolean(BooleanOp::Union, x, y, out)
            }
            (BinOp::Sub | BinOp::And, Value::Shape(x), Value::Shape(y)) => {
                let (name, kind) = if op == BinOp::Sub {
                    ("difference", BooleanOp::Difference)
                } else {
                    ("intersection", BooleanOp::Intersection)
                };
                let what = format!("`{sym}` ({name})");
                let out = self.cut_or_common_loose(pos, &what, op == BinOp::Sub, x, y);
                self.record_boolean(kind, x, y, out)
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
                "Numbers combine with `+ - * / **`; shapes with `+` (union), `-` (difference) \
                 and `&` (intersection); selections of one part with `+ - &`; vectors of \
                 equal length with `+ -`, and `*`/`/` by a number.",
            )),
        }
    }

    /// `op` of two profiles on one plane, on the plane of `x`; the result may have several
    /// separate regions. `what` names the operation in an error at `pos`.
    fn combine_profiles(
        &self,
        pos: Pos,
        what: &str,
        op: ProfileOp,
        (x, px): (&K::Shape, &Plane),
        (y, py): (&K::Shape, &Plane),
    ) -> Result<K::Shape, LangError> {
        if !same_plane(px, py) {
            return Err(err(
                pos,
                format!(
                    "{what} combines profiles on different planes: the left one is on the \
                     plane {}, the right one on the plane {}.",
                    describe_plane(px),
                    describe_plane(py)
                ),
                "Draw both profiles on the same plane: give both the same `plane=`, e.g. \
                 `p = XY.offset(5)` then `rect(10, 10, plane=p) + circle(3, plane=p)`. Place a \
                 profile in its plane with `at=` or the plane origin.",
            ));
        }
        let (name, hint) = match op {
            ProfileOp::Union => (
                "union",
                "Check the positions and sizes of the profiles. For a tool of several \
                 profiles, cut them one by one: `profile - a - b`.",
            ),
            ProfileOp::Difference => (
                "difference",
                "A cut must leave some area. Check the positions against the sizes; the \
                 result may have several separate regions.",
            ),
            ProfileOp::Intersection => (
                "intersection",
                "An intersection keeps the area both profiles cover. Make them overlap.",
            ),
        };
        self.k.profile_boolean(x, y, op).map_err(|e| {
            err(
                pos,
                format!(
                    "{what} ({name} of two profiles) in `{}` failed: {e}",
                    self.stmt
                ),
                hint,
            )
        })
    }

    /// A warning at `pos` when the regions of `profile` (on `pl`), the result of the profile
    /// boolean `what`, meet only at points: a cutter tangent to an edge leaves cusped
    /// slivers. A kernel error while looking gives no warning.
    fn point_contact(
        &self,
        pos: Pos,
        what: &str,
        profile: &K::Shape,
        pl: &Plane,
    ) -> Option<LangError> {
        let faces = self.k.faces(profile).ok()?;
        if faces.len() < 2 {
            return None;
        }
        let mut ends: Vec<Vec<[f64; 3]>> = Vec::with_capacity(faces.len());
        for i in 0..faces.len() {
            let edges = self.k.face_edges(profile, i).ok()?;
            let mut pts = Vec::new();
            for e in edges {
                let ee = self.k.edge_ends(profile, e).ok()?;
                pts.extend(ee.iter().map(|x| x.point));
            }
            ends.push(pts);
        }
        let near =
            |p: [f64; 3], q: [f64; 3]| dot3(sub3(p, q), sub3(p, q)) <= POINT_CONTACT_TOL.powi(2);
        let mut points: Vec<[f64; 3]> = Vec::new();
        let mut touching = vec![false; faces.len()];
        for i in 0..faces.len() {
            for j in i + 1..faces.len() {
                for &p in &ends[i] {
                    if ends[j].iter().any(|&q| near(p, q)) {
                        touching[i] = true;
                        touching[j] = true;
                        if !points.iter().any(|&q| near(p, q)) {
                            points.push(p);
                        }
                    }
                }
            }
        }
        if points.is_empty() {
            return None;
        }
        let pts: Vec<String> = points
            .iter()
            .map(|&p| {
                let [u, v] = plane_local(pl, p).map(short);
                format!("({u}, {v})")
            })
            .collect();
        let areas: Vec<String> = faces
            .iter()
            .zip(&touching)
            .filter(|(_, t)| **t)
            .map(|(f, _)| sig3(f.size))
            .collect();
        let met = areas.len();
        let area_text = if areas.iter().all(|a| *a == areas[0]) {
            format!("area {} each", areas[0])
        } else {
            format!("areas {}", areas.join(", "))
        };
        let at = if pts.len() == 1 {
            format!("at the point {}", pts[0])
        } else {
            format!("at the points {}", pts.join(", "))
        };
        Some(err(
            pos,
            format!(
                "the {what} of two profiles in `{}` leaves {} regions; {met} of them meet only \
                 {at} (the regions that meet have {area_text}). Regions that touch at a point \
                 make cusped slivers: an extrusion of them splits a part or blocks a fillet \
                 there.",
                self.stmt,
                faces.len()
            ),
            "Usually the cutting shape is tangent to an edge of the outline there; else two \
             corners meet. If the slivers are not wanted, start the outline at the tangent \
             line (e.g. the polygon edge on the circle's centre line), or move or resize the \
             cutter so that the pieces either overlap or separate.",
        ))
    }

    /// `a + b` (union), `a - b` (difference), `a & b` (intersection) of two selections of the
    /// same kind from the same part. The left order is kept; the union appends the new right
    /// items. An empty result is an error at the operator.
    #[allow(clippy::type_complexity)]
    fn combine_selections(
        &self,
        op: BinOp,
        pos: Pos,
        (x, sx): (&Rc<Selection>, &Rc<K::Shape>),
        (y, sy): (&Rc<Selection>, &Rc<K::Shape>),
    ) -> Result<Value<K::Shape>, LangError> {
        let (sym, name) = match op {
            BinOp::Add => ('+', "union"),
            BinOp::Sub => ('-', "difference"),
            _ => ('&', "intersection"),
        };
        let kind = x.entity.plural();
        if x.entity != y.entity {
            return Err(err(
                pos,
                format!(
                    "`{sym}` ({name} of selections) combines {kind} with {}.",
                    y.entity.plural()
                ),
                format!(
                    "Combine selections of one kind: `part.edges() - part.edges(\"|Z\")` or \
                     `part.faces(\">Z\") + part.faces(\"<Z\")`. Select {kind} on both sides."
                ),
            ));
        }
        if !Rc::ptr_eq(sx, sy) {
            return Err(err(
                pos,
                format!(
                    "`{sym}` ({name} of selections) combines {kind} of different parts: the left \
                     from {}, the right from {}.",
                    self.name_of(sx),
                    self.name_of(sy)
                ),
                format!(
                    "Select both sides from the part you change, e.g. `part.{kind}() - \
                     part.{kind}(\"|Z\")`. After a boolean or a move the result is a new part: \
                     select from it."
                ),
            ));
        }
        let in_y = |i: &usize| y.indices.contains(i);
        let mut keep: Vec<(usize, &cad_kernel::SubShape)> = match op {
            BinOp::Sub => x
                .indices
                .iter()
                .zip(&x.items)
                .filter(|(i, _)| !in_y(i))
                .map(|(i, s)| (*i, s))
                .collect(),
            BinOp::And => x
                .indices
                .iter()
                .zip(&x.items)
                .filter(|(i, _)| in_y(i))
                .map(|(i, s)| (*i, s))
                .collect(),
            _ => x.indices.iter().copied().zip(&x.items).collect(),
        };
        if op == BinOp::Add {
            for (i, s) in y.indices.iter().zip(&y.items) {
                if !keep.iter().any(|(k, _)| k == i) {
                    keep.push((*i, s));
                }
            }
        }
        if keep.is_empty() {
            let (message, fix) = if op == BinOp::Sub {
                (
                    format!(
                        "no {kind} left after `-`: every one of the {} left {kind} is also on \
                         the right.",
                        x.indices.len()
                    ),
                    "Make the left side larger or the right side smaller.",
                )
            } else {
                (
                    format!(
                        "no {kind} in both sides of `&`: the left has {}, the right {}, none \
                         shared.",
                        x.indices.len(),
                        y.indices.len()
                    ),
                    "`&` keeps only what both sides pick: widen either side so they overlap, \
                     or use `+` to join them.",
                )
            };
            return Err(err(
                pos,
                message,
                format!(
                    "{fix} `cad inspect <file>` lists every face and edge of the result part \
                     with its tags."
                ),
            ));
        }
        Ok(Value::Selection(
            Rc::new(Selection {
                entity: x.entity,
                indices: keep.iter().map(|(i, _)| *i).collect(),
                items: keep.iter().map(|(_, s)| (*s).clone()).collect(),
            }),
            Rc::clone(sx),
        ))
    }

    /// The error of a `created_by=<union>` (a `+` statement of named parts) selected on that
    /// union's own result, where every item comes from it: the position of the argument and
    /// the forms that select the junction, one part or all. `created_at`: the `created_by=`
    /// names of the selector and their positions.
    fn union_on_itself(
        &self,
        fname: &str,
        shape: &Rc<K::Shape>,
        all: &[SubShape],
        created_at: &[(String, Pos)],
    ) -> Option<(Pos, select::SelectError)> {
        let (name, at, ops) = created_at.iter().find_map(|(name, at)| {
            let mark = format!("{UNION_MARK}{name}");
            let matched = all
                .iter()
                .any(|i| i.tags.contains(name) || i.made_by.contains(name));
            // The shape is the union: every item comes from it.
            let on_union = !all.is_empty() && all.iter().all(|i| i.made_by.contains(&mark));
            let (_, ops) = self.unions.iter().find(|(n, _)| n == name)?;
            (!matched && on_union && !ops.is_empty()).then_some((name, *at, ops))
        })?;
        let part = self
            .env
            .iter()
            .find(|(_, v)| matches!(v, Value::Shape(s) if Rc::ptr_eq(s, shape)))
            .map_or(name.as_str(), |(n, _)| n.as_str());
        let plural = if fname.starts_with("edge") {
            "edges"
        } else {
            "faces"
        };
        let listed = ops
            .iter()
            .map(|o| format!("`{o}`"))
            .collect::<Vec<_>>()
            .join(" + ");
        let by = |o: &str| format!("{part}.{plural}(created_by={o})");
        let mut hint = String::new();
        if plural == "edges" && ops.len() >= 2 {
            hint.push_str(&format!(
                "For the edges where `{}` and `{}` meet: `{} & {}`{}. ",
                ops[0],
                ops[1],
                by(&ops[0]),
                by(&ops[1]),
                if ops.len() > 2 {
                    " (one pair of parts at a time)"
                } else {
                    ""
                }
            ));
        }
        hint.push_str(&format!(
            "For the {plural} of one part: `{}`. For all {plural} of the union: \
             `{part}.{plural}()`.",
            by(&ops[0])
        ));
        let message = format!(
            "`created_by={name}`: `{name}` is the union {listed}, and this shape is that \
             union, so every one of its {plural} comes from `{name}`; `created_by=` names \
             one of the parts, or a union that a later cut used as its tool."
        );
        Some((
            at,
            select::SelectError {
                message,
                hint,
                no_match: true,
            },
        ))
    }

    /// `faces/edges/face/edge(shape, "<selector>"..., keyword=value...)`; `edges` and `edge`
    /// also take a selection of faces and pick from the edges around them.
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
        // `part.face(">Z").edges(...)` picks from the edges around the selected faces.
        let (shape, of_faces) = match target {
            Value::Shape(shape) => (shape, None),
            Value::Selection(sel, src) if (sel.entity, entity) == (Entity::Face, Entity::Edge) => {
                (src, Some(sel))
            }
            Value::Selection(sel, _) => {
                let hint = if sel.entity == entity {
                    format!(
                        "Put all filters in one call: `part.{fname}(\">Z\", \"%{}\")`.",
                        if entity == Entity::Face {
                            "PLANE"
                        } else {
                            "CIRCLE"
                        }
                    )
                } else {
                    format!(
                        "Select the faces from the part, with all filters in one call: \
                         `part.{fname}(\">Z\", \"%PLANE\")`. Only the other way works on a \
                         selection: `part.face(\">Z\").edges()`."
                    )
                };
                return Err(err(
                    target_pos,
                    format!(
                        "`{fname}` selects from a shape, but got a selection of {}.",
                        sel.entity.plural()
                    ),
                    hint,
                ));
            }
            v => {
                return Err(err(
                    target_pos,
                    format!("`{fname}` selects from a shape, but got {}.", v.type_name()),
                    format!("Call it on a part: `part.{fname}(\">Z\")`."),
                ));
            }
        };

        let mut steps = Vec::new();
        // The `created_by=` names and their argument positions.
        let mut created_at: Vec<(String, Pos)> = Vec::new();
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
                    created_at.push((tag.clone(), a.pos));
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
                "concave" | "convex" => {
                    let other = if key == "concave" {
                        "convex"
                    } else {
                        "concave"
                    };
                    if entity == Entity::Face {
                        return Err(err(
                            a.pos,
                            format!(
                                "`{key}=` selects edges by their corner; faces have no \
                                 convexity, so `{fname}` does not take it."
                            ),
                            format!(
                                "Select the edges instead, e.g. `part.edges({key}=true)`, or \
                                 the faces by direction or type, e.g. `part.faces(\">Z\")`."
                            ),
                        ));
                    }
                    match self.eval(&a.value)? {
                        Value::Bool(true) => {}
                        Value::Bool(false) => {
                            return Err(err(
                                a.pos,
                                format!("`{key}=false` is not a filter of `{fname}`."),
                                format!(
                                    "Use `{other}=true` for the {other} edges. Edges that are \
                                     smooth (tangent) are neither concave nor convex, so \
                                     \"not {key}\" is not the same as `{other}=true`; for it \
                                     write `part.edges() - part.edges({key}=true)`."
                                ),
                            ))
                        }
                        v => {
                            return Err(err(
                                a.pos,
                                format!(
                                    "argument `{key}` of `{fname}` must be true, got {}.",
                                    v.type_name()
                                ),
                                format!("Write it like `{key}=true`."),
                            ))
                        }
                    }
                    Filter::Convexity(if key == "concave" {
                        Concavity::Concave
                    } else {
                        Concavity::Convex
                    })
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

        let within = match &of_faces {
            Some(faces) => {
                let mut edges = std::collections::BTreeSet::new();
                for &face in &faces.indices {
                    edges.extend(
                        self.k
                            .face_edges(&shape, face)
                            .map_err(|e| kernel_err(pos, &format!("`{fname}`"), e))?,
                    );
                }
                Some(FaceEdges {
                    faces: faces.indices.len(),
                    edges: edges.into_iter().collect(),
                })
            }
            None => None,
        };
        let all = match entity {
            Entity::Face => self.k.faces(&shape),
            Entity::Edge => self.k.edges(&shape),
        }
        .map_err(|e| kernel_err(pos, &format!("`{fname}`"), e))?;
        let convexity = if steps
            .iter()
            .any(|s| matches!(s.filter, Filter::Convexity(_)))
        {
            self.k
                .edge_concavity(&shape)
                .map_err(|e| kernel_err(pos, &format!("`{fname}`"), e))?
        } else {
            Vec::new()
        };
        let mut at = pos;
        let picked = match self.union_on_itself(fname, &shape, &all, &created_at) {
            Some((p, e)) => {
                at = p;
                Err(e)
            }
            None if one => select::select_one(entity, &all, &steps, &convexity, within.as_ref()),
            None => select::select(entity, &all, &steps, &convexity, within.as_ref()),
        };
        let picked = match (picked, &self.no_match) {
            (Err(e), Some(why)) if e.no_match => {
                // The first cause stays: without a face there is no edge to pick from.
                why.borrow_mut().get_or_insert(e.message);
                Ok(Selection {
                    entity,
                    indices: Vec::new(),
                    items: Vec::new(),
                })
            }
            (p, _) => p,
        };
        picked
            .map(|s| Value::Selection(Rc::new(s), Rc::clone(&shape)))
            .map_err(|e| err(at, format!("`{fname}(...)`: {}", e.message), e.hint))
    }

    fn call(
        &self,
        name: &str,
        recv: Option<(Value<K::Shape>, Pos)>,
        args: &[Arg],
        pos: Pos,
    ) -> Result<Value<K::Shape>, LangError> {
        let lower = name.to_lowercase();
        if crate::parser::BARE_STATEMENTS.contains(&lower.as_str()) {
            return Err(checks::not_a_value(name, pos));
        }
        if lower == "distance" {
            return self.distance(recv, args, pos);
        }
        if let Some(&(fname, entity, one)) = SELECTORS.iter().find(|(n, _, _)| *n == lower) {
            return self.select(fname, entity, one, recv, args, pos);
        }
        let mut recv = recv;
        let mut args = args;
        let found = if lower == "round" {
            // `round` is both the number function and a fillet alias: the first argument
            // decides. A shape or selection fillets; anything else (or `x=`) is the number
            // function, whose binder reports a wrong type.
            if recv.is_none() {
                if let Some(first) = args.first().filter(|a| a.keyword.is_none()) {
                    recv = Some((self.eval(&first.value)?, first.pos));
                    args = &args[1..];
                }
            }
            let number = match &recv {
                Some((v, _)) => !matches!(
                    v,
                    Value::Shape(_) | Value::Selection(..) | Value::Profile(..)
                ),
                None => args.iter().any(|a| a.keyword.as_deref() == Some("x")),
            };
            if matches!(recv, Some((Value::Profile(..), _))) {
                BUILTINS.iter().find(|b| matches!(b.op, Op::Fillet2d))
            } else if number {
                BUILTINS.iter().find(|b| matches!(b.op, Op::Round))
            } else {
                find_builtin(name)
            }
        } else if matches!(lower.as_str(), "fillet" | "rounded" | "filleted") {
            // `fillet` of a profile rounds its corners in 2D.
            if recv.is_none() {
                if let Some(first) = args.first().filter(|a| a.keyword.is_none()) {
                    recv = Some((self.eval(&first.value)?, first.pos));
                    args = &args[1..];
                }
            }
            if matches!(recv, Some((Value::Profile(..), _))) {
                BUILTINS.iter().find(|b| matches!(b.op, Op::Fillet2d))
            } else {
                find_builtin(name)
            }
        } else if lower == "offset" {
            // `offset` of a plane is an offset plane; `offset` of a profile is `offset2d`.
            if recv.is_none() {
                if let Some(first) = args.first().filter(|a| a.keyword.is_none()) {
                    recv = Some((self.eval(&first.value)?, first.pos));
                    args = &args[1..];
                }
            }
            if matches!(recv, Some((Value::Profile(..), _))) {
                BUILTINS.iter().find(|b| matches!(b.op, Op::Offset2d))
            } else {
                find_builtin(name)
            }
        } else if find_builtin(name).is_some_and(|b| b.op == Op::Thread) {
            // `thread(part, "M6", ...)` threads a part; `thread("M6", ...)` (the spec first,
            // or no positional argument and no `part=`) is a threaded rod.
            let part_kw = args.iter().any(|a| {
                a.keyword
                    .as_deref()
                    .is_some_and(|kw| SHAPE.names.contains(&kw.to_lowercase().as_str()))
            });
            if recv.is_none() && !part_kw {
                if let Some(first) = args.first().filter(|a| a.keyword.is_none()) {
                    recv = Some((self.eval(&first.value)?, first.pos));
                    args = &args[1..];
                }
            }
            if !part_kw && matches!(recv, None | Some((Value::Str(_), _))) {
                BUILTINS.iter().find(|b| b.op == Op::ThreadRod)
            } else {
                find_builtin(name)
            }
        } else {
            find_builtin(name)
        };
        let Some(b) = found else {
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
            if BBOX_QUERIES.contains(&name.to_lowercase().as_str()) {
                return Err(err(
                    pos,
                    format!("unknown function `{name}`: the language has no bounding-box query."),
                    "Every `cad eval` prints the `bbox` of each part; `cad eval <file> --part \
                     <name>` or `cad inspect <file> --part <name>` prints one part. Place parts \
                     from known sizes. A profile on `XZ` extrudes toward −Y: `extrude(p, d)` \
                     spans y = −d..0; `symmetric=true` centres it on the plane."
                        .to_string(),
                ));
            }
            let all = BUILTINS
                .iter()
                .flat_map(|b| b.names.iter().copied())
                .chain(SELECTORS.iter().map(|(n, _, _)| *n))
                .chain(["distance"]);
            let hint = match suggest(name, all) {
                Some(s) => format!("Did you mean `{s}`?"),
                None => format!("Known functions: {}.", known_functions()),
            };
            return Err(err(pos, message, hint));
        };
        let fname = b.names[0];
        let usage = || {
            let note = match b.op {
                Op::Rect => " `at=[x, y]` is the centre of the rectangle.",
                _ => "",
            };
            format!("Usage: `{}`.{note}", signature(b))
        };

        // Bind arguments to parameters.
        let mut slots: Vec<Option<(Value<K::Shape>, Pos)>> = vec![None; b.params.len()];
        let mut positional = 0;
        let sel_kind = b
            .params
            .get(1)
            .map(|p| p.kind)
            .filter(|k| matches!(k, Kind::Edges | Kind::Faces));
        let takes_selection = sel_kind.is_some();
        let sel_fn = if sel_kind == Some(Kind::Faces) {
            "faces"
        } else {
            "edges"
        };
        // `fillet(part.edges(...), r)`: a selection as first argument stands for the receiver.
        if recv.is_none() && takes_selection {
            if let Some(first) = args.first().filter(|a| a.keyword.is_none()) {
                let v = self.eval(&first.value)?;
                recv = Some((v, first.pos));
                args = &args[1..];
            }
        }
        let mut from_selection = false;
        match recv {
            // `part.edges(...).fillet(r)`: the selection brings its shape.
            Some((Value::Selection(sel, src), rpos)) if takes_selection => {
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
                                "`{sel_fn}(...).{fname}(...)` takes only {}; the part comes from \
                                 the selection.",
                                rest.join(", ")
                            ),
                            format!("Write it as `part.{sel_fn}(\">Z\").{fname}(...)`."),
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
                        if lower == "both" && b.params.iter().any(|p| p.names == SYMMETRIC.names) {
                            return Err(err(
                                a.pos,
                                format!(
                                    "`{fname}` has no argument `{kw}`: cadai has no `both=`. \
                                     `symmetric=true` takes the total distance, half on each \
                                     side (build123d `both=True` puts the distance on each side)."
                                ),
                                format!(
                                    "Write `symmetric=true` with 2 × the per-side distance, e.g. \
                                     10 on each side → `{fname}(..., 20, symmetric=true)`."
                                ),
                            ));
                        }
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
        // A loose union may be moved, patterned, joined or cut; any other operation needs one
        // part.
        let loose = match args.slots.first() {
            Some(Some((Value::Shape(s), _))) => self.loose_error(s).map(|e| (Rc::clone(s), e)),
            _ => None,
        };
        if let Some((s, origin)) = &loose {
            if !matches!(
                b.op,
                Op::Move
                    | Op::Rotate
                    | Op::Mirror
                    | Op::PatternLinear
                    | Op::PatternCircular
                    | Op::Union
                    | Op::Difference
                    | Op::Intersection
            ) {
                return Err(self.loose_use(pos, fname, s, origin));
            }
        }
        self.radius_noted.set(false);
        let out = self.apply(b.op, &args);
        let out = match out {
            Err(e) if b.op == Op::Fillet && !self.radius_noted.replace(false) => {
                Err(self.with_largest_radius(&args, e))
            }
            out => out,
        };
        let out = out.map_err(|mut e| {
            if e.message.contains(NOTE_AT) {
                e.message = e.message.replace(NOTE_AT, "");
            }
            e
        })?;
        match loose {
            // A union marks its own result.
            Some((_, origin)) if b.op != Op::Union => self.still_loose(out, Some(origin)),
            _ => Ok(out),
        }
    }

    /// The error of operation `fname` at `pos` on `s`, a loose union whose union gave the
    /// error `origin`.
    fn loose_use(&self, pos: Pos, fname: &str, s: &K::Shape, origin: &LangError) -> LangError {
        let name = self.name_of_shape(s);
        err(
            pos,
            format!(
                "`{fname}` in `{}` needs one part, but {name} holds separate solids (line {}): \
                 {}",
                self.stmt, origin.line, origin.message
            ),
            format!(
                "Join the separate solids to the part first (`part + tool`; every member must \
                 touch the part), then apply `{fname}` to the joined part, or cut them from \
                 the part (`part - tool`). Or: {}",
                origin.hint
            ),
        )
    }

    /// The error `e` of a failed `fillet` with a sentence on the largest radius that works for
    /// its sharp edges (see [`largest_working`]), or that none was found. Unchanged when the
    /// fillet failed before the kernel ran (arguments, selection) or the run's time window
    /// is used up.
    fn with_largest_radius(&self, a: &Args<K::Shape>, mut e: LangError) -> LangError {
        let failing = self
            .fail_alone
            .take()
            .filter(|_| e.message.contains(FAIL_ALONE_CAUSE));
        let (Ok(part), Ok((edges, src, _)), Ok(size)) = (a.shape(0), a.edges(1), a.num(2)) else {
            return e;
        };
        if !Rc::ptr_eq(&src, &part) || !(size.is_finite() && size > 0.0) {
            return e;
        }
        let Ok(joins) = self.k.edge_joins(&part) else {
            return e;
        };
        let sharp = sharp_edges(&edges, &joins);
        if sharp.indices.is_empty() {
            return e;
        }
        // A trial that hangs in the kernel ends the search (`Largest::Stopped`) without
        // using up the run's time window.
        let probe = deadline::Probe::start(probe_limit(Duration::ZERO));
        let mut works = |r: f64| self.fillet_works(&part, &sharp.indices, r);
        let found = largest_working(
            &mut works,
            size,
            size / 1024.0,
            &|lo| 0.01 * lo,
            Some(NOTE_SEARCH_BUDGET),
        );
        // No radius works: the smaller radius of the fail-alone hint does not help either.
        let alone = match (&found, failing) {
            // A search that ran out of time did not try the smaller radii: no claim then.
            (Largest::None { .. }, Some(failing)) => {
                // A stopped trial fails like a real one: no cause from it.
                Some(
                    self.alone_diagnosis(&part, &failing, size)
                        .filter(|_| !probe.stopped()),
                )
            }
            _ => None,
        };
        drop(probe);
        // A radius that works: the hint does not say that none helps.
        if let Largest::Found { radius, .. } = found {
            let size_name = a.b.params[2].names[0];
            e.hint = e.hint.replacen(
                &format!("No {size_name} helps here"),
                &format!(
                    "Only a smaller {size_name} helps here (R≈{} works)",
                    sig2_down(radius)
                ),
                1,
            );
        }
        // The note keeps its length close to the finished form when the search stops at its
        // limit: agents read the head of the error (`head -c 350`).
        let note = match found {
            Largest::Found {
                radius,
                complete: true,
            } => format!(
                "The largest radius that works here: R≈{}.",
                sig2_down(radius)
            ),
            Largest::Found {
                radius,
                complete: false,
            } => format!(
                "The largest radius that works here: R≈{} or more.",
                sig2_down(radius)
            ),
            Largest::None { smallest } => format!(
                "cadai could not find a radius that works here (tried from {} down to {}).",
                short(size / 2.0),
                sig2_down(smallest)
            ),
            Largest::OutOfTime { smallest } => format!(
                "cadai could not find a radius that works here (tried from {} down to {} in \
                 {} s).",
                short(size / 2.0),
                sig2_down(smallest),
                NOTE_SEARCH_BUDGET.as_secs()
            ),
            Largest::Stopped(_) => return e,
        };
        let note = match alone {
            Some(alone) => {
                let size_name = a.b.params[2].names[0];
                let (note, hint) = match alone {
                    Some((cause, hint)) => (
                        format!(
                            "{note} Selected alone, the failing edges give this error: {cause}"
                        ),
                        format!(
                            "Leave the failing edges out of this fillet (narrow the selector \
                             with `min_x=`... or `created_by=`). For the failing edges: {hint}"
                        ),
                    ),
                    None => (
                        note,
                        format!(
                            "Leave the failing edges out (narrow the selector with `min_x=`... \
                             or `created_by=`) and fillet the rest. No smaller {size_name} \
                             made the selected edges work together, so round the failing edges \
                             before the faces they end on exist, or leave them sharp."
                        ),
                    ),
                };
                e.hint = e
                    .hint
                    .replacen(&fail_alone_hint("fillet", size_name), &hint, 1);
                note
            }
            None => note,
        };
        e.message = match e.message.split_once(NOTE_AT) {
            Some((cause, rest)) => format!("{} {note}{NOTE_AT}{rest}", cause.trim_end()),
            None => format!("{} {note}", e.message.trim_end()),
        };
        e
    }

    /// The cause (without its head) and the hint of the end-wall error ([`Self::round_end_walls`])
    /// of a `fillet` of `failing` alone: edges of `part` that fail alone, for which no radius
    /// works. `None` when they do not end against such a wall. Only this diagnosis is asked:
    /// it depends on where the edges end, not on the other selected edges.
    fn alone_diagnosis(
        &self,
        part: &K::Shape,
        failing: &Selection,
        size: f64,
    ) -> Option<(String, String)> {
        let head = fail_head("fillet", &self.stmt, failing);
        let fails_with = |idx: &[usize], s: f64| self.k.fillet(part, idx, s, &self.stmt).is_err();
        let alone = self.round_end_walls(
            Pos { line: 0, col: 0 },
            &head,
            part,
            failing,
            &fails_with,
            "fillet",
            "radius",
            size,
        )?;
        let (cause, _) = alone.message.split_once(NOTE_AT)?;
        let cause = cause
            .strip_prefix(head.as_str())?
            .trim_start_matches([':', ' ']);
        Some((cause.trim_end().to_string(), alone.hint))
    }

    /// The cause and the hint of a failed `draft` of `faces` of `part` by `angle` when a
    /// smaller angle of the same sign works: the drafted faces then meet, or close a face
    /// between them, inside the part. A planar or ruled face drafted about a plane normal to
    /// the pull moves by d·tan θ at the distance d from that plane, so the largest angle θ*
    /// that works for the far end D of the faces gives the meeting distance D·tan θ* / tan θ.
    /// `None` when fewer than two faces are drafted (the kernel's message stays), no smaller
    /// angle works, a trial hung or the run's time window stopped it, or the faces do not
    /// leave the neutral plane. D is measured on the bounding boxes of the faces.
    fn draft_limit(
        &self,
        part: &K::Shape,
        faces: &Selection,
        angle: f64,
        neutral: &Plane,
        pull: [f64; 3],
    ) -> Option<(String, String)> {
        if faces.indices.len() < 2 {
            return None;
        }
        // Signed distance from the neutral plane, positive on the side the pull points to.
        let n = neutral.normal;
        let o = neutral.origin;
        let along = (pull[0] * n[0] + pull[1] * n[1] + pull[2] * n[2]).signum();
        let (ahead, behind) = faces
            .items
            .iter()
            .flat_map(|f| {
                let (lo, hi) = (f.bbox.min, f.bbox.max);
                (0..8).map(move |c| {
                    let p = [
                        if c & 1 == 0 { lo[0] } else { hi[0] },
                        if c & 2 == 0 { lo[1] } else { hi[1] },
                        if c & 4 == 0 { lo[2] } else { hi[2] },
                    ];
                    along * ((p[0] - o[0]) * n[0] + (p[1] - o[1]) * n[1] + (p[2] - o[2]) * n[2])
                })
            })
            .fold((0.0f64, 0.0f64), |(a, b), d| (a.max(d), b.max(-d)));
        // Bounding boxes are a little larger than their faces: a side the faces only touch
        // does not count.
        let side = |d: f64| d.is_finite() && d > 1e-6 * ahead.max(behind).max(1.0);
        if !side(ahead) && !side(behind) {
            return None;
        }
        let sign = angle.signum();
        let size = angle.abs();
        // A trial that hangs in the kernel ends the search (`Largest::Stopped`) without
        // using up the run's time window.
        let _probe = deadline::Probe::start(probe_limit(Duration::ZERO));
        let mut works =
            |t: f64| match self
                .k
                .draft(part, &faces.indices, sign * t, neutral, pull, &self.stmt)
            {
                Ok(_) => Ok(true),
                Err(e) if e.is_deadline() || is_draft_hang(&e) => Err(e),
                Err(_) => Ok(false),
            };
        let (best, complete) = match largest_working(
            &mut works,
            size,
            size / 1024.0,
            &|lo| 0.002 * lo,
            Some(NOTE_SEARCH_BUDGET),
        ) {
            Largest::Found { radius, complete } => (radius, complete),
            _ => return None,
        };
        let scale = best.to_radians().tan() / size.to_radians().tan();
        let more = if complete { "" } else { " or more" };
        let best_text = sig3_down(best);
        let signed = if sign < 0.0 {
            format!("-{best_text}")
        } else {
            best_text.clone()
        };
        let largest =
            format!("the largest angle that works for these faces: about {signed}°{more}.");
        let same_sign = if sign < 0.0 {
            " (keep the minus sign)"
        } else {
            ""
        };
        let way_out = "draft it, then cut or intersect it to the final shape. Nothing was changed.";
        if side(ahead) && side(behind) {
            // The faces cross the neutral plane: the limit is on one of the two sides.
            let (a, b) = (sig3_down(ahead * scale), sig3_down(behind * scale));
            let why = format!(
                "at {}° the drafted faces meet, or close a face between them, inside the part: \
                 at {a}{more} from the neutral plane on the side the pull points to (they \
                 reach {} there), or at {b}{more} on the other side (they reach {}); {largest}",
                short(angle),
                short(ahead),
                short(behind)
            );
            let hint = format!(
                "Use an angle of at most {best_text}°{same_sign}, or make the drafted body only \
                 {a} tall from the neutral plane on the side the pull points to and {b} on the \
                 other side, {way_out}"
            );
            return Some((why, hint));
        }
        let far = ahead.max(behind);
        let meet = sig3_down(far * scale);
        let why = format!(
            "at {}° the drafted faces meet, or close a face between them, {meet}{more} from \
             the neutral plane; they reach {} from it; {largest}",
            short(angle),
            short(far)
        );
        let hint = format!(
            "Use an angle of at most {best_text}°{same_sign}, or make the drafted body only \
             {meet} tall from the neutral plane, {way_out}"
        );
        Some((why, hint))
    }

    /// Whether `fillet` of the edges `edges` of `part` with radius `r` works; `Err` when the
    /// run's time window stopped it. A face that cannot be triangulated comes from one exact
    /// radius, not from a limit, so the statement's retry decides there. A retry that the
    /// window stops counts as failed; [`stopped_in`] then makes the statement an error.
    fn fillet_works(&self, part: &K::Shape, edges: &[usize], r: f64) -> Result<bool, KernelError> {
        match self.k.fillet(part, edges, r, &self.stmt) {
            Ok(_) => Ok(true),
            Err(e) if e.is_deadline() => Err(e),
            Err(e) if e.is_unmeshable() => Ok(self.nudged_fillet(part, edges, r).is_some()),
            Err(_) => Ok(false),
        }
    }

    /// `max_fillet(part, edges, tol)`: the largest radius that `fillet` takes for the sharp
    /// edges of the selection, within `tol` below the limit.
    fn max_fillet(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let part = a.shape(0)?;
        let (edges, src, edges_pos) = a.edges(1)?;
        if !Rc::ptr_eq(&src, &part) {
            return Err(err(
                edges_pos,
                format!(
                    "the edges were selected from another shape ({}), but `max_fillet` \
                     measures {}.",
                    self.name_of(&src),
                    self.name_of(&part)
                ),
                "Select edges of the part you measure: `part.edges(\">Z\").max_fillet()`.",
            ));
        }
        let tol = a.num(2)?;
        let tol_pos = a.slot(2).map_or(a.call, |s| s.1);
        let kernel = |e: KernelError| kernel_err(a.call, "`max_fillet`", e);
        let joins = k.edge_joins(&part).map_err(kernel)?;
        let sharp = sharp_edges(&edges, &joins);
        if sharp.indices.is_empty() {
            return Err(no_corner_error(edges_pos, "max_fillet", &edges, &joins));
        }
        let bbox = k.metrics(&part).map_err(kernel)?.bbox;
        let size = (0..3)
            .map(|i| bbox.max[i] - bbox.min[i])
            .fold(0.0, f64::max);
        if !(tol.is_finite() && tol > 0.0) {
            return Err(err(
                tol_pos,
                format!("`max_fillet` tol = {tol} is not a positive length."),
                "Give the accuracy of the radius as a small positive length, e.g. \
                 `part.edges(\">Z\").max_fillet(tol=0.01)`.",
            ));
        }
        if tol < MAX_FILLET_MIN_TOL * size {
            return Err(err(
                tol_pos,
                format!(
                    "`max_fillet` tol = {} is finer than {MAX_FILLET_MIN_TOL} of the part size \
                     {}; the kernel's own accuracy is coarser than that.",
                    short(tol),
                    short(size)
                ),
                format!("Use tol = {} or more.", short(MAX_FILLET_MIN_TOL * size)),
            ));
        }
        let hi = 2.0 * size;
        let mut works = |r: f64| self.fillet_works(&part, &sharp.indices, r);
        let mut lists = Lists::default();
        lists.edges("Selected", &sharp);
        let count = count_items(&sharp);
        if works(hi).map_err(kernel)? {
            return Err(lists.err(
                a.call,
                format!(
                    "`max_fillet` in `{}`: the {count} round even with radius {}, twice the \
                     part size, so there is no largest radius to find.",
                    self.stmt,
                    short(hi)
                ),
                "",
                "Use the radius the design needs with `fillet`; these edges are no limit.",
            ));
        }
        // Halving goes down to the finest tolerance, not to `tol`: a `tol` coarser than the
        // limit must still find a radius that works.
        let floor = MAX_FILLET_MIN_TOL * size;
        match largest_working(&mut works, hi, floor, &|_| tol, None) {
            Largest::Found { radius, .. } => Ok(Value::Num(radius)),
            Largest::None { smallest } | Largest::OutOfTime { smallest } => Err(lists.err(
                a.call,
                format!(
                    "`max_fillet` in `{}`: no radius from {} up to {} rounds the {count}.",
                    self.stmt,
                    sig2_down(smallest),
                    short(hi),
                ),
                "",
                format!(
                    "Run `fillet` on these edges with the radius you want: its error names the \
                     cause (e.g. a tangent contact or a narrow face). Or select fewer edges: \
                     `{}.max_fillet(<fewer edges>)`.",
                    self.var_of(&part).unwrap_or("part")
                ),
            )),
            Largest::Stopped(e) => Err(kernel(e)),
        }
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
                let offset = a.num_or_vec3(1, 2, 3)?;
                if let Some((face, pl)) = a.profile_slot(0) {
                    let moved = k
                        .translate(&face, offset)
                        .map_err(|e| kernel_err(a.call, "`move` of a profile", e))?;
                    // Only the part of the move along the normal moves the plane: plane
                    // coordinates (`at=` of `fillet2d`) stay those the profile was drawn in.
                    let n = unit3(pl.normal);
                    let origin = add3(pl.origin, scale3(n, dot3(offset, n)));
                    return Ok(Value::Profile(Rc::new(moved), Plane { origin, ..pl }));
                }
                let s = a.shape(0)?;
                shape(k.translate(&s, offset))
            }
            Op::Rotate => {
                let angle = a.num(1)?;
                let axis = a.vec3(2)?;
                let origin = a.vec3(3)?;
                if let Some((face, pl)) = a.profile_slot(0) {
                    let turned = k
                        .rotate(&face, origin, axis, angle)
                        .map_err(|e| kernel_err(a.call, "`rotate` of a profile", e))?;
                    let turn = |v| rotate_vec(v, unit3(axis), angle.to_radians());
                    let plane = Plane {
                        origin: add3(origin, turn(sub3(pl.origin, origin))),
                        x_dir: turn(pl.x_dir),
                        normal: turn(pl.normal),
                    };
                    return Ok(Value::Profile(Rc::new(turned), in_plane_keeps(pl, plane)));
                }
                let s = a.shape(0)?;
                shape(k.rotate(&s, origin, axis, angle))
            }
            Op::Mirror => {
                let plane = a.plane(1)?;
                if let Some((face, pl)) = a.profile_slot(0) {
                    return self.mirror_profile(a, &face, pl, plane);
                }
                let s = a.shape(0)?;
                let image = k
                    .mirror(&s, plane.origin, plane.normal)
                    .map_err(|e| kernel_err(a.call, "`mirror`", e))?;
                if a.bool(2)? {
                    self.fuse_connected(a.call, "`mirror` with keep=true", &s, &image, MIRROR_HINT)
                } else {
                    Ok(Value::Shape(Rc::new(image)))
                }
            }
            Op::PatternLinear => {
                let s = a.shape(0)?;
                let dir = a.vec3(1)?;
                let len = dir.iter().map(|c| c * c).sum::<f64>().sqrt();
                if !(len.is_finite() && len > 1e-12) {
                    return Err(err(
                        a.arg_pos(1),
                        format!("`pattern_linear` direction {dir:?} has no length."),
                        "Give the direction of the row as a non-zero vector, e.g. `X` or \
                         `[1, 1, 0]`; `spacing` sets the distance between copies.",
                    ));
                }
                let count = a.pattern_count(2)?;
                let spacing = a.num(3)?;
                if !(spacing.is_finite() && spacing != 0.0) {
                    return Err(err(
                        a.arg_pos(3),
                        format!(
                            "`pattern_linear` spacing = {spacing} is not valid; it must not be 0."
                        ),
                        "Give the distance between neighbouring copies, e.g. \
                         `part.pattern_linear(X, 3, 20)`; a negative spacing goes against the \
                         direction.",
                    ));
                }
                let step = dir.map(|c| c / len * spacing);
                self.pattern(a, &s, count, |s, i| {
                    k.translate(s, step.map(|c| c * i as f64))
                })
            }
            Op::PatternCircular => {
                let s = a.shape(0)?;
                let count = a.pattern_count(1)?;
                let angle = a.num(2)?;
                if !(angle.is_finite() && angle != 0.0 && angle.abs() <= 360.0) {
                    return Err(err(
                        a.arg_pos(2),
                        format!(
                            "`pattern_circular` angle = {angle} is not valid; it must be \
                             0 < |angle| <= 360 degrees."
                        ),
                        "Leave out `angle` (360) to spread the copies over the full circle, or \
                         give the angle of the last copy, e.g. `angle=90` with 3 copies puts \
                         them at 0, 45 and 90 degrees.",
                    ));
                }
                let axis = a.vec3(3)?;
                if axis.iter().map(|c| c * c).sum::<f64>().sqrt() <= 1e-12 {
                    return Err(err(
                        a.arg_pos(3),
                        format!("`pattern_circular` axis {axis:?} has no direction."),
                        "Give a non-zero axis, e.g. `axis=Z` (default) or `axis=[1, 0, 0]`.",
                    ));
                }
                let origin = a.vec3(4)?;
                let step = if angle.abs() == 360.0 || count == 1 {
                    angle / count as f64
                } else {
                    angle / (count - 1) as f64
                };
                self.pattern(a, &s, count, |s, i| {
                    k.rotate(s, origin, axis, step * i as f64)
                })
            }
            Op::Group => self.group(a),
            Op::Union => {
                let (x, y) = (a.shape(0)?, a.shape(1)?);
                let out = self.fuse_loose(a.call, &format!("`{fname}`"), &x, &y, UNION_HINT);
                self.record_boolean(BooleanOp::Union, &x, &y, out)
            }
            Op::Difference | Op::Intersection => {
                let (x, y) = (a.shape(0)?, a.shape(1)?);
                let what = format!("`{fname}`");
                let out = self.cut_or_common_loose(a.call, &what, op == Op::Difference, &x, &y);
                let kind = if op == Op::Difference {
                    BooleanOp::Difference
                } else {
                    BooleanOp::Intersection
                };
                self.record_boolean(kind, &x, &y, out)
            }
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
                let joins = k
                    .edge_joins(&part)
                    .map_err(|e| kernel_err(a.call, &format!("`{fname}`"), e))?;
                let sharp = sharp_edges(&edges, &joins);
                if sharp.indices.is_empty() {
                    return Err(no_corner_error(edges_pos, fname, &edges, &joins));
                }
                let edge_feature = |indices: &[usize]| {
                    if op == Op::Fillet {
                        k.fillet(&part, indices, size, &self.stmt)
                    } else {
                        k.chamfer(&part, indices, size, &self.stmt)
                    }
                };
                // The output of a working feature on the selection, made with `size`.
                let done_with = |s: K::Shape, size: f64| -> Result<Value<K::Shape>, LangError> {
                    self.changed(a.call, &format!("`{fname}`"), &part, &s)?;
                    self.note_unchecked(a.call, &s);
                    let (chain, _, _) = tangent_chain(k, &part, &sharp.indices);
                    let all = k.edges(&part).unwrap_or_default();
                    let added: Vec<SubShape> = chain
                        .iter()
                        .filter(|i| !sharp.indices.contains(i))
                        .filter(|&&i| joins.get(i) == Some(&EdgeJoin::Sharp))
                        .filter_map(|&i| all.get(i).cloned())
                        .collect();
                    let skipped = edges.indices.len() - sharp.indices.len();
                    self.echo(fname, &sharp, &added, skipped);
                    // The tag marks only the round's faces when the part had none yet
                    // (a primitive of the same statement carries it too).
                    let own_tag = k
                        .edges(&part)
                        .is_ok_and(|edges| !edges.iter().any(|e| e.tags.contains(&self.stmt)));
                    let out = Rc::new(s);
                    if own_tag {
                        self.rounds.borrow_mut().push(Round {
                            stmt: self.stmt.clone(),
                            fname,
                            input: self.name_of(&part),
                            part: Rc::clone(&part),
                            out: Rc::clone(&out),
                            size,
                            edges: sharp.indices.clone(),
                        });
                    }
                    Ok(Value::Shape(out))
                };
                let done = |s: K::Shape| done_with(s, size);
                let started = Instant::now();
                // A window spent before the call refuses it: it did not run, so it did not
                // stall, and its stop is not its own.
                let refused = deadline::window_spent();
                let e = match edge_feature(&sharp.indices) {
                    Ok(s) => return done(s),
                    Err(e) => e,
                };
                let first_call = started.elapsed();
                if e.is_deadline() && !refused {
                    if let Some(stall) =
                        self.stall_at_any_size(a.call, fname, &part, &sharp, op, size, &e)
                    {
                        return Err(stall);
                    }
                }
                // The cause group that the diagnosis names, when the search for the other
                // groups can start from it (`with_cause_groups`).
                let first_group: std::cell::RefCell<Option<CauseGroup>> =
                    std::cell::RefCell::new(None);
                // The retry at the nudged radius and the trial calls of the diagnosis run in a
                // probe: a trial that hangs in the kernel ends the diagnosis, and the error is
                // the failure itself. A diagnosis that finds a way that works (mixed convexity
                // in two steps) returns its result.
                let probe = deadline::Probe::start(probe_limit(started.elapsed()));
                if op == Op::Fillet && !e.is_deadline() {
                    if let Some((s, note)) = self.full_round_limit(a, &part, &sharp, size) {
                        self.call_notes.borrow_mut().push((a.call.line, note));
                        return done(s);
                    }
                    if let Some((s, used)) = self.nudged_fillet(&part, &sharp.indices, size) {
                        let at = radius_text(size);
                        let reason = if e.is_unmeshable() {
                            format!("at exactly R{at} a face of the result cannot be triangulated")
                        } else {
                            format!("OCCT fails at exactly R{at}")
                        };
                        self.call_notes.borrow_mut().push((
                            a.call.line,
                            format!(
                                "fillet in `{}`: R{at} rounded as R{} ({reason})",
                                self.stmt,
                                radius_text(used),
                            ),
                        ));
                        return done_with(s, used);
                    }
                }
                let size_name = a.b.params[2].names[0];
                let head = fail_head(fname, &self.stmt, &sharp);
                if e.is_unmeshable() {
                    return Err(self.unmeshable_error(a.call, &head, &part, &sharp, op, size, &e));
                }
                // The lists of an error that names the selection.
                let selected = || {
                    let mut lists = Lists::default();
                    lists.edges("Selected", &sharp);
                    lists
                };
                let diagnosis = (|| {
                    // A contact or a sliver is the cause only if a much smaller size fails too.
                    let small_fails = std::cell::OnceCell::new();
                    let small_fails = || {
                        *small_fails.get_or_init(|| {
                            let small = size / 10.0;
                            if op == Op::Fillet {
                                k.fillet(&part, &sharp.indices, small, &self.stmt).is_err()
                            } else {
                                k.chamfer(&part, &sharp.indices, small, &self.stmt).is_err()
                            }
                        })
                    };
                    let found = contacts_on_chains(k, &part, &sharp.indices);
                    let contacts: Vec<[f64; 3]> = found.iter().map(|c| c.point).collect();
                    let junctions = junctions_on_chains(k, &part, &sharp.indices);
                    // The concave round where plate sides run tangent into a boss wall, made
                    // as rings about the boss axis (`boss_ring_fillet`; `sides`: only where the
                    // plate runs into the boss). A selection that also holds other edges
                    // rounds those first, then the rings (`rings_after_rest`); the error of
                    // the other edges is the error of the call.
                    let ring_round = |sides: bool| -> Option<Result<K::Shape, LangError>> {
                        if op != Op::Fillet {
                            return None;
                        }
                        let Some(s) = self.boss_ring_fillet(&part, &sharp, size, sides) else {
                            return self.rings_after_rest(a, &part, &sharp, size, sides);
                        };
                        self.call_notes.borrow_mut().push((
                            a.call.line,
                            format!(
                                "fillet in `{}`: the plate sides run tangent into the boss wall \
                                 there; each round was made as a ring about the boss axis, \
                                 clipped to the outline of the plane face",
                                self.stmt
                            ),
                        ));
                        Some(Ok(s))
                    };
                    if !contacts.is_empty() && small_fails() {
                        // A contact on a seam of the convex edges' chains (a rib path's tangent
                        // arc) is gone once these are rounded: the concave edges then work on
                        // that result. The trial runs only where every contact has a plane face
                        // (a round that runs into a line of a path; at a round face touching a
                        // round face, a boss in a concave profile arc, the convex round alone
                        // can run on in the kernel, and the hint's radius change is the way
                        // out), and only when a contact is a seam of convex edges alone (a
                        // contact where a concave selected edge ends stays).
                        let convex = [Concavity::Convex];
                        let on_planes = found
                            .iter()
                            .all(|c| c.surfaces.contains(&ContactSurface::Plane));
                        let trial = || {
                            (on_planes && convex_seam_contact(k, &part, &sharp.indices, &found))
                                .then(|| self.two_steps(&part, &sharp, op, size, &convex))
                                .flatten()
                        };
                        if let Some(s) = trial() {
                            self.call_notes.borrow_mut().push((
                                a.call.line,
                                format!(
                                    "{fname} in `{}`: the selection fails in one call at a \
                                     tangent contact; rounded in two steps: the convex edges \
                                     first, then the concave edges",
                                    self.stmt
                                ),
                            ));
                            return done(s);
                        }
                        let fails = |idx: &[usize]| edge_feature(idx).is_err();
                        // A tangent junction on the same chains, away from every contact, stops
                        // the round whatever the contacts do (a convex edge cannot run on into a
                        // concave one); the contacts may be smooth seams of one profile that a
                        // round passes. The junction diagnosis below names it. A junction at a
                        // contact (a boss tangent to a plate side) is that contact: it keeps
                        // the contact error and its hint. Otherwise the contacts are the cause
                        // only if the selected edges whose chains end at them fail alone too;
                        // else the other diagnoses name the real cause (smooth seams of a rib
                        // path that round fine alone).
                        let cause = !junction_apart_from_contacts(&junctions, &contacts) && {
                            let at = selected_at_contacts(k, &part, &sharp.indices, &found);
                            at.is_empty() || at.len() == sharp.indices.len() || fails(&at)
                        };
                        if cause {
                            // A plate side that cuts into the boss by a rounding error touches
                            // the boss wall at a contact instead of a junction; the ring round
                            // works there as at a junction.
                            if let Some(s) = ring_round(true) {
                                return done(s?);
                            }
                            if let Some(e) = self.contact_at_earlier_round(
                                a.call, &head, &part, &sharp, &found, &fails, fname, size_name,
                                size,
                            ) {
                                return Err(e);
                            }
                            let mut lists = Lists::default();
                            lists.points("tangent contact", &contacts);
                            lists.edges("Selected", &sharp);
                            return Err(lists.err(
                                a.call,
                                format!(
                                    "{head}: the selected edges run into a tangent contact, \
                                     where two faces touch with the same normal (e.g. a cylinder \
                                     tangent to a plane face), and a {fname} cannot end or pass \
                                     there."
                                ),
                                "",
                                format!(
                                    "No {size_name} helps here. {}; then `{fname}` again.",
                                    contact_way_out(&found, &k.faces(&part).unwrap_or_default())
                                ),
                            ));
                        }
                    }
                    let flush: Vec<[f64; 3]> = junctions
                        .iter()
                        .filter(|j| j.flush)
                        .map(|j| j.point)
                        .collect();
                    if !flush.is_empty() && small_fails() {
                        let mut lists = Lists::default();
                        lists.points("tangent junction", &flush);
                        lists.edges("Selected", &sharp);
                        return Err(lists.err(
                            a.call,
                            format!(
                                "{head}: the selected edges run into a tangent junction, where \
                                 a cut face lies on the same plane as an outer face and faces \
                                 the other way."
                            ),
                            &format!(
                                "There a convex edge on the outer face continues into a \
                                 concave edge of the cut face (e.g. a window cut up to a plate \
                                 top that also cuts a wall rising from the plate), and a \
                                 {fname} cannot change from convex to concave."
                            ),
                            format!(
                                "No {size_name} helps here. Move the end of the cut past that \
                             plane by at least twice the {size_name} (the cutting box's top \
                             face 2 × {size_name} above the plate top), or {fname} only the \
                             edges on the outer face and leave the edges of the cut face out \
                             (e.g. `part.edges(created_by=cut, min_z=..., max_x=...)` with \
                             range keys that keep the rim on the outer face); then `{fname}` \
                             again."
                            ),
                        ));
                    }
                    if !junctions.is_empty() && small_fails() {
                        let points: Vec<[f64; 3]> = junctions.iter().map(|j| j.point).collect();
                        let ring = match ring_round(false) {
                            Some(Ok(s)) => return done(s),
                            ring => ring,
                        };
                        // The wall at the junction is a solid joined before these edges were
                        // cut: round them on the part without it, then join it.
                        if op == Op::Fillet {
                            if let Some((s, note)) =
                                self.join_later_fillet(&part, &sharp, size, &points)
                            {
                                self.call_notes.borrow_mut().push((a.call.line, note));
                                return done(s);
                            }
                        }
                        if let Some(Err(e)) = ring {
                            return Err(e);
                        }
                        // The ring round refuses a selection with only some of the edges
                        // between a plane face and a ring wall: name the others.
                        if op == Op::Fillet {
                            if let Some(e) = self.partial_ring_error(a, &head, &part, &sharp, size)
                            {
                                return Err(e);
                            }
                        }
                        // Concave edges beside the junction run out to zero thickness there:
                        // without them the selection may work.
                        if let Some(m) = mixed_convexity(k, &part, &sharp) {
                            let rest: Vec<usize> =
                                m.convex.iter().map(|&i| sharp.indices[i]).collect();
                            if op == Op::Fillet && edge_feature(&rest).is_ok() {
                                let concave = Selection {
                                    entity: sharp.entity,
                                    indices: m.concave.iter().map(|&i| sharp.indices[i]).collect(),
                                    items: m
                                        .concave
                                        .iter()
                                        .map(|&i| sharp.items[i].clone())
                                        .collect(),
                                };
                                let mut lists = Lists::default();
                                lists.edges("Leave out", &concave);
                                lists.points("tangent junction", &points);
                                lists.edges("Selected", &sharp);
                                return Err(lists.err(
                                    a.call,
                                    format!(
                                        "{head}: the selection holds concave edges next to a \
                                         tangent junction, where the two faces of such an edge \
                                         run into each other and leave no room for a round. The \
                                         other {} edges work with radius {}.",
                                        rest.len(),
                                        short(size)
                                    ),
                                    "",
                                    format!(
                                        "Fillet only the convex edges: `((<edges>) & \
                                         {}.edges(convex=true)).fillet({})`.",
                                        self.var_of(&part).unwrap_or("part"),
                                        short(size)
                                    ),
                                ));
                            }
                        }
                        let mut lists = Lists::default();
                        let corners = blocked_corners(k, &part, &sharp, op, &mut lists);
                        // A sharp corner that blocks the round is the more specific cause.
                        if op == Op::Fillet && corners.is_empty() {
                            if let Some(e) = self.junction_at_earlier_round(
                                a.call, &head, &part, &sharp, &points, size_name, size,
                            ) {
                                return Err(e);
                            }
                            if let Some(e) = self.junction_at_joined_wall(
                                a.call, &head, &part, &sharp, &points, size_name, size,
                            ) {
                                return Err(e);
                            }
                        }
                        // The kernel rounds such a selection when its ends allow it.
                        let works = if op == Op::Fillet {
                            " A round of lines and arcs that run into the boss works when every \
                             other end of the selection ends against plane faces at a convex \
                             corner (an arc only against a plane at a right angle to it), \
                             against a plane, cylinder or cone wall that rises from both faces \
                             of the edge, or joins another selected edge tangentially or at a \
                             sharp inner corner of two lines between plane walls; else:"
                        } else {
                            ""
                        };
                        // A selected edge that ends at the junction needs a clear angle there
                        // (T077); a round that only reaches it along the edges that continue
                        // the selection tangentially works with a nudge of 0.001 (T243).
                        let nudge = if op == Op::Fillet
                            && !junction_at_selected_end(k, &part, &sharp.indices, &points)
                        {
                            format!(
                                "No {size_name} helps here. No selected edge ends at the \
                                 junction: the {fname} reaches it along the edges that continue \
                                 the selection tangentially, and there a nudge of 0.001 \
                                 often works.{corners}{works} Try the face that meets the boss \
                                 narrower on each side by 0.001 first, so that it no longer touches \
                                 the boss wall (e.g. the hull circle `circle(r - 0.001, ...)` at \
                                 the boss; if that still fails, by 1% of the boss radius, at \
                                 least 0.1); then `{fname}` again."
                            )
                        } else {
                            format!(
                                "No {size_name} helps here, and a nudge of 0.001 does not \
                                 either.{corners}{works} Make the face that meets the boss \
                                 narrower on each side by 1% of the boss radius, at least 0.1, \
                                 so that it meets the boss wall at a clear angle (e.g. the hull \
                                 circle `circle(r - max(0.1, 0.01 * r), ...)` at the boss); \
                                 then `{fname}` again."
                            )
                        };
                        lists.points("tangent junction", &points);
                        lists.edges("Selected", &sharp);
                        return Err(lists.err(
                            a.call,
                            format!(
                                "{head}: the selected edges run into a tangent junction, where \
                                 a convex edge continues smoothly into a concave edge, and a \
                                 {fname} cannot change from convex to concave."
                            ),
                            "There a face meets another one tangentially or nearly so (e.g. \
                             the side of an arm drawn as the hull of a boss circle runs into \
                             the boss wall).",
                            nudge,
                        ));
                    }
                    // Concave and convex selected edges that meet, when the concave ones work
                    // alone: one fillet cannot change from concave to convex. Kept with the part
                    // after the concave edges.
                    let split = std::cell::OnceCell::new();
                    let split = || {
                        split
                            .get_or_init(|| {
                                mixed_convexity(k, &part, &sharp).and_then(|m| {
                                    let idx: Vec<usize> =
                                        m.concave.iter().map(|&i| sharp.indices[i]).collect();
                                    edge_feature(&idx).ok().map(|first| (m, first))
                                })
                            })
                            .as_ref()
                    };
                    let mut slivers = slivers_on_chains(k, &part, &sharp.indices, size / 2.0);
                    if !slivers.is_empty() && split().is_some() {
                        // A narrow face is often rounded over fine; the edges along it fail here
                        // because their chains run into edges of the other convexity.
                        slivers.clear();
                    }
                    if !slivers.is_empty() && small_fails() {
                        // A sliver is the cause only if the selected edges along it fail alone,
                        // with the size and with a tenth of it (a narrow profile round across a
                        // shallow kink is often rounded over fine).
                        let feature_fails = |idx: &[usize], s: f64| {
                            if op == Op::Fillet {
                                k.fillet(&part, idx, s, &self.stmt).is_err()
                            } else {
                                k.chamfer(&part, idx, s, &self.stmt).is_err()
                            }
                        };
                        let mut tried: Vec<(Vec<usize>, bool)> = Vec::new();
                        slivers.retain(|s| {
                            if s.along.len() == sharp.indices.len() {
                                return true;
                            }
                            if let Some((_, fails)) = tried.iter().find(|(a, _)| *a == s.along) {
                                return *fails;
                            }
                            let fails = !s.along.is_empty()
                                && feature_fails(&s.along, size)
                                && feature_fails(&s.along, size / 10.0);
                            tried.push((s.along.clone(), fails));
                            fails
                        });
                    }
                    if !slivers.is_empty() && small_fails() {
                        // The latest earlier round that made one of the slivers.
                        let round = self.rounds.borrow().iter().rev().find_map(|r| {
                            slivers
                                .iter()
                                .any(|s| s.tags.contains(&r.stmt))
                                .then(|| self.round_names(r))
                                .map(|names| (r.fname, names))
                        });
                        if let Some((round_fname, (maker, input))) = round {
                            let strips = if slivers.len() == 1 {
                                "That strip is a face"
                            } else {
                                "Such a strip is a face"
                            };
                            let mut lists = Lists::default();
                            lists.add("Where", &describe_slivers(&slivers), slivers.len());
                            lists.edges("Selected", &sharp);
                            return Err(lists.err(
                            a.call,
                            format!(
                                "{head}: the selected edges run along a sliver face that \
                                 {maker} made: a round becomes this narrow where the two faces \
                                 it joins meet at a shallow angle, and a {fname} cannot run \
                                 over it."
                            ),
                            &format!("{strips} that {maker} made (a `{round_fname}` before this one)."),
                            format!(
                                "No {size_name} helps here. Swap the order: apply this \
                                 `{fname}` first, to the same edges on {input} (e.g. `{o} = \
                                 (<those edges>).{fname}({s})`, selected with `created_by=` \
                                 and range keys), then {maker} on `{o}`, its edges selected \
                                 there without the edges `{o}` made (`- \
                                 {o}.edges(created_by={o})`).",
                                s = short(size),
                                o = self.fresh_name("o")
                            ),
                        ));
                        }
                        let mut lists = Lists::default();
                        lists.add("Where", &describe_slivers(&slivers), slivers.len());
                        lists.edges("Selected", &sharp);
                        return Err(lists.err(
                            a.call,
                            format!(
                                "{head}: the selected edges run along a sliver face, and a \
                                 {fname} cannot run over it."
                            ),
                            "Such a strip is left where a cut wall passes just past the \
                             tangent line of a smooth face (a wall that grazes a profile \
                             fillet).",
                            format!(
                            "No {size_name} helps here. Move the cut wall so that it stays off \
                             the tangent line (back onto the flat face, e.g. by 0.2) or crosses it \
                             clearly (by 0.5 or more); then `{fname}` again."
                        ),
                        ));
                    }
                    let apart = (op == Op::Fillet)
                        .then(|| {
                            edges_two_radii_apart(&sharp, size, |p, q, d| {
                                self.full_round_face_between(&part, p, q, d)
                            })
                        })
                        .flatten();
                    if let Some(apart) = apart {
                        return Err(selected().err(
                            a.call,
                            format!(
                                "{head}: the {apart} are {} apart, twice the {size_name}: the \
                                 two rounds would use up the whole face between them.",
                                short(2.0 * size)
                            ),
                            &e.to_string(),
                            format!(
                                "For a half round across that face (a rib or wall top), use \
                             `full_round` on the face instead: `part.face(\">Z\").full_round()`. \
                             Otherwise use a {size_name} below {}.",
                                short(size)
                            ),
                        ));
                    }
                    if let Some((e, gap)) =
                        self.overlapping_fillets(a.call, &head, &part, &sharp, op, size)
                    {
                        *first_group.borrow_mut() = pair_group(&sharp, &gap);
                        return Err(e);
                    }
                    if let Some((
                        MixedConvexity {
                            concave: _,
                            convex,
                            meets,
                        },
                        first,
                    )) = split()
                    {
                        let pick = |list: &[usize]| Selection {
                            entity: sharp.entity,
                            indices: list.iter().map(|&i| sharp.indices[i]).collect(),
                            items: list.iter().map(|&i| sharp.items[i].clone()).collect(),
                        };
                        let feature_on = |shape: &K::Shape, idx: &[usize]| {
                            if op == Op::Fillet {
                                k.fillet(shape, idx, size, &self.stmt)
                            } else {
                                k.chamfer(shape, idx, size, &self.stmt)
                            }
                        };
                        let lead = format!(
                            "{head}: the selected edges run from concave edges into convex \
                             edges, and one {fname} cannot change from concave to convex."
                        );
                        let kinds = "Concave edges are inner corners (e.g. a hub wall meeting \
                                     an arm), convex edges outer corners (e.g. the hub wall \
                                     ending at a cut).";
                        let mut lists = Lists::default();
                        lists.add(
                            "They meet",
                            &describe_points("junction", meets),
                            meets.len(),
                        );
                        // The second step: the convex edges again on the result of the first
                        // step (the concave edges). When it works, its result is the output.
                        let again = edges_on(
                            k,
                            &part,
                            &pick(convex).indices,
                            first,
                            Some(cad_kernel::Concavity::Convex),
                        );
                        if !again.is_empty() {
                            if let Ok(s) = feature_on(first, &again) {
                                return done(s);
                            }
                        }
                        // The same size on every sharp edge of the part, when that works.
                        let all: Vec<usize> = (0..joins.len())
                            .filter(|&i| joins[i] == EdgeJoin::Sharp)
                            .collect();
                        let mut selected = sharp.indices.clone();
                        selected.sort_unstable();
                        selected.dedup();
                        let works = self
                            .var_of(&part)
                            .filter(|_| all != selected && feature_on(&part, &all).is_ok());
                        if let Some(p) = works {
                            return Err(lists.err(
                                a.call,
                                lead,
                                &format!(
                                    "{kinds} The two-step way (the concave edges first, then \
                                     the convex edges on that result) does not work here. A \
                                     {fname} of the same {size_name} on all sharp edges of \
                                     `{p}` works."
                                ),
                                format!(
                                    "Apply `{fname}` to all edges of the part in one statement: \
                                 `{p}.edges().{fname}({s})` (cadai ran it; the result is \
                                 valid).",
                                    s = short(size)
                                ),
                            ));
                        }
                    }
                    match self.narrow_side_wall(a.call, &part, &sharp, op, size) {
                        Some(Ok(s)) => return done(s),
                        Some(Err(e)) => return Err(e),
                        None => {}
                    }
                    let fails_with = |idx: &[usize], s: f64| {
                        if op == Op::Fillet {
                            k.fillet(&part, idx, s, &self.stmt).is_err()
                        } else {
                            k.chamfer(&part, idx, s, &self.stmt).is_err()
                        }
                    };
                    if let Some(e) = self.round_end_walls(
                        a.call,
                        &head,
                        &part,
                        &sharp,
                        &fails_with,
                        fname,
                        size_name,
                        size,
                    ) {
                        return Err(e);
                    }
                    if sharp.indices.len() == 1 || sharp.indices.len() > MAX_EDGE_PROBES {
                        let untried = if sharp.indices.len() > MAX_EDGE_PROBES {
                            format!(
                                " cadai tries edges one by one only for up to {MAX_EDGE_PROBES} \
                             edges; select fewer to see which edges fail."
                            )
                        } else {
                            String::new()
                        };
                        return Err(selected().err(
                            a.call,
                            format!("{head}: {e}{untried}"),
                            "",
                            format!(
                                "Change the {size_name} or the edge selection as the message \
                             says, e.g. `part.edges(\"|Z\").{fname}(1)`."
                            ),
                        ));
                    }
                    let failing: Vec<usize> = (0..sharp.indices.len())
                        .filter(|&i| edge_feature(&sharp.indices[i..=i]).is_err())
                        .collect();
                    // An edge that fails alone may work with the selected edges it meets (a
                    // fillet that cannot end on it, but runs on through it). Such an edge is
                    // not a culprit.
                    let mut alone = Vec::new();
                    let mut with_neighbours = Vec::new();
                    if !failing.is_empty() {
                        // Without end points every edge is its own group: the culprits are then
                        // the edges that fail alone.
                        let group = sharp
                            .indices
                            .iter()
                            .map(|&i| k.edge_ends(&part, i).map(|[a, b]| [a.point, b.point]))
                            .collect::<Result<Vec<_>, _>>()
                            .map(|ends| connected_groups(&ends))
                            .unwrap_or_else(|_| (0..sharp.indices.len()).collect());
                        let mut group_works = std::collections::HashMap::new();
                        for &f in &failing {
                            let members: Vec<usize> = (0..sharp.indices.len())
                                .filter(|&i| group[i] == group[f])
                                .collect();
                            if members.len() == 1 {
                                alone.push(f);
                                continue;
                            }
                            let whole = *group_works.entry(group[f]).or_insert_with(|| {
                                let idx: Vec<usize> =
                                    members.iter().map(|&i| sharp.indices[i]).collect();
                                edge_feature(&idx).is_ok()
                            });
                            let works = whole || {
                                let idx: Vec<usize> = members
                                    .iter()
                                    .filter(|&&i| i == f || !failing.contains(&i))
                                    .map(|&i| sharp.indices[i])
                                    .collect();
                                // Equal to the whole group (already failed) when f is its only
                                // failing edge.
                                idx.len() > 1
                                    && idx.len() < members.len()
                                    && edge_feature(&idx).is_ok()
                            };
                            if works {
                                with_neighbours.push(f);
                            } else {
                                alone.push(f);
                            }
                        }
                    }
                    let pick = |list: &[usize]| Selection {
                        entity: sharp.entity,
                        indices: list.iter().map(|&i| sharp.indices[i]).collect(),
                        items: list.iter().map(|&i| sharp.items[i].clone()).collect(),
                    };
                    // The edges that fail alone but work with the selected edges they meet.
                    let needs = |lists: &mut Lists| {
                        if !with_neighbours.is_empty() {
                            lists.tagged(
                                "These fail alone but work together with the selected edges \
                                 they meet; keep them in one selection",
                                &pick(&with_neighbours),
                            );
                        }
                    };
                    if op == Op::Fillet {
                        // A kink is a cause only if the connected selected edges through it
                        // (its rim) fail on their own.
                        let mut kinks = shallow_kinks(k, &part, &sharp);
                        if !kinks.is_empty() {
                            let group = sharp
                                .indices
                                .iter()
                                .map(|&i| k.edge_ends(&part, i).map(|[a, b]| [a.point, b.point]))
                                .collect::<Result<Vec<_>, _>>()
                                .map(|ends| connected_groups(&ends))
                                .unwrap_or_else(|_| (0..sharp.indices.len()).collect());
                            let mut group_fails = std::collections::HashMap::new();
                            kinks.retain(|q| {
                                q.at.iter().any(|&i| {
                                    *group_fails.entry(group[i]).or_insert_with(|| {
                                        let idx: Vec<usize> = (0..sharp.indices.len())
                                            .filter(|&j| group[j] == group[i])
                                            .map(|j| sharp.indices[j])
                                            .collect();
                                        edge_feature(&idx).is_err()
                                    })
                                })
                            });
                        }
                        if !kinks.is_empty() {
                            return Err(self.shallow_kink_error(a.call, &sharp, &kinks, size));
                        }
                    }
                    if alone.is_empty() {
                        let both = [Concavity::Convex, Concavity::Concave];
                        self.steps_tried.borrow_mut().clear();
                        if let Some(s) = self.two_steps(&part, &sharp, op, size, &both) {
                            return done(s);
                        }
                        if let Some(s) = self.chain_steps(&part, &sharp, op, size) {
                            return done(s);
                        }
                        let relieved = (op == Op::Fillet)
                            .then(|| self.relieved_fillet(&part, &sharp, size))
                            .flatten();
                        if let Some(r) = relieved {
                            self.call_notes
                                .borrow_mut()
                                .push((a.call.line, r.note(&self.stmt, size)));
                            return done(r.shape);
                        }
                        let works = if with_neighbours.is_empty() {
                            "works alone"
                        } else {
                            "works alone or with the selected edges it meets"
                        };
                        let steps_tried = self.steps_tried.take();
                        let mut search = (op == Op::Fillet)
                            .then(|| self.order_search(&part, &sharp, size, a.call))
                            .flatten();
                        if let Some(Applied { shape, d1, d2 }) =
                            search.as_mut().and_then(|s| s.applied.take())
                        {
                            self.call_notes.borrow_mut().push((
                                a.call.line,
                                format!(
                                    "fillet in `{}`: the {} edges fail in one call; cadai \
                                     rounded them in two steps, both with the full R{}: first \
                                     {d1}, then {d2}",
                                    self.stmt,
                                    sharp.indices.len(),
                                    radius_text(size)
                                ),
                            ));
                            return done(shape);
                        }
                        let (tried, hint) = match &search {
                            Some(s) => {
                                let n = sharp.indices.len();
                                let mut tried = vec![format!("all {n} edges in one call")];
                                tried.extend(steps_tried);
                                tried.extend(s.tried.iter().cloned());
                                let mut tried = format!(
                                    " cadai tried {} ways, and each fails with {size_name} {}: \
                                     {}.",
                                    tried.len(),
                                    short(size),
                                    tried.join("; ")
                                );
                                if !s.slow.is_empty() {
                                    let (n, they) = if s.slow.len() == 1 {
                                        ("1 order".to_string(), "it works")
                                    } else {
                                        (format!("{} orders", s.slow.len()), "they work")
                                    };
                                    tried.push_str(&format!(
                                        " cadai stopped the trial of {n} that ran too long in \
                                         the kernel: {}. It is not known whether {they}.",
                                        s.slow.join("; ")
                                    ));
                                }
                                let hint = match (&s.recipe, s.spent) {
                                    (Some(r), _) => {
                                        let (these, them) = if r.statements.len() == 1 {
                                            ("this statement", "it")
                                        } else {
                                            ("these statements", "them")
                                        };
                                        let list: Vec<String> =
                                            r.statements.iter().map(|s| format!("`{s}`")).collect();
                                        format!(
                                            "Write {these} in place of line {} (cadai ran {them}; \
                                             the result is valid): {}. {}",
                                            a.call.line,
                                            list.join(" then "),
                                            r.about
                                        )
                                    }
                                    (None, _) if s.unwritable => format!(
                                        "An order or a smaller {size_name} that cadai tried \
                                         works, but no box selector holds exactly its edges. \
                                         Leave some of these edges sharp, or round fewer edges \
                                         in this statement."
                                    ),
                                    (None, true) => format!(
                                        "cadai stopped its search (budget {} kernel fillets) \
                                         before an order or a smaller {size_name} worked. Leave \
                                         some of these edges sharp, or round fewer edges in this \
                                         statement.",
                                        ORDER_BUILDS_LIMIT
                                            .with(Cell::get)
                                            .unwrap_or(MAX_ORDER_BUILDS)
                                    ),
                                    (None, false) if !s.slow.is_empty() => format!(
                                        "No other order that cadai finished and no smaller \
                                         {size_name} down to {} worked. Leave some of these \
                                         edges sharp, or round fewer edges in this statement.",
                                        short(size / 16.0)
                                    ),
                                    (None, false) => format!(
                                        "No other order and no smaller {size_name} down to {} \
                                         worked. Leave some of these edges sharp, or round fewer \
                                         edges in this statement.",
                                        short(size / 16.0)
                                    ),
                                };
                                (tried, hint)
                            }
                            None => (
                                String::new(),
                                format!(
                                    "Apply `{fname}` to the edges in groups, one statement each, \
                                     e.g. first `part.edges(created_by=boss)`, then the rest of \
                                     the result. Keep edges that meet in a closed loop (a pocket \
                                     rim) in one group."
                                ),
                            ),
                        };
                        let mut lists = Lists::default();
                        needs(&mut lists);
                        lists.edges("Selected", &sharp);
                        return Err(lists.err(
                            a.call,
                            format!(
                                "{head}: every edge {works} with {size_name} {}; the edges fail \
                                 only all together.{tried}",
                                short(size)
                            ),
                            &e.to_string(),
                            hint,
                        ));
                    }
                    if let Some(e) = self.ledge_at_edge_ends(a.call, &part, &pick(&alone), op, size)
                    {
                        return Err(e);
                    }
                    let rest = sharp.indices.len() - alone.len();
                    let others = if rest == 0 || rest == with_neighbours.len() {
                        ""
                    } else if with_neighbours.is_empty() {
                        " The other edges work alone."
                    } else {
                        " The other edges work alone or with the selected edges they meet."
                    };
                    let mut lists = Lists::default();
                    lists.tagged("Failing edges", &pick(&alone));
                    needs(&mut lists);
                    if op == Op::Fillet {
                        *self.fail_alone.borrow_mut() = Some(pick(&alone));
                        *first_group.borrow_mut() = Some(CauseGroup {
                            text: format!(
                                "{} that fail alone",
                                describe_items(&pick(&alone), 6, false)
                            ),
                            leave: pick(&alone).indices,
                            named: pick(&alone).indices,
                            widen: false,
                        });
                    }
                    Err(lists.err(
                        a.call,
                        format!(
                            "{head}. {FAIL_ALONE_CAUSE}, {} of them fail with {size_name} {}.",
                            alone.len(),
                            short(size),
                        ),
                        others,
                        fail_alone_hint(fname, size_name),
                    ))
                })();
                let stopped = probe.stopped();
                drop(probe);
                if diagnosis.is_ok() || !stopped {
                    return diagnosis.map_err(|err| {
                        self.with_cause_groups(
                            err,
                            &part,
                            &sharp,
                            size,
                            first_group.take(),
                            first_call,
                        )
                    });
                }
                self.radius_noted.set(false);
                if let Some(faulty) = faulty_contours(k, &part, &e) {
                    let mut leave: Vec<usize> = e
                        .fillet_faults()
                        .into_iter()
                        .flat_map(|f| f.edges)
                        .filter(|i| sharp.indices.contains(i))
                        .collect();
                    leave.sort_unstable();
                    leave.dedup();
                    let first = (op == Op::Fillet && !leave.is_empty()).then(|| CauseGroup {
                        text: format!("{FAULTY_CONTOURS_CAUSE}: {faulty}"),
                        named: leave.clone(),
                        leave,
                        widen: true,
                    });
                    let err = selected().err(
                        a.call,
                        format!(
                            "{head}: {e} cadai stopped its search for the cause: a trial \
                             `{fname}` on some of these edges ran too long in the kernel. \
                             {FAULTY_CONTOURS_CAUSE}: {faulty}.",
                        ),
                        "",
                        format!(
                            "Leave the selected edges of these contours out of this `{fname}` \
                             and round them in a later statement, or with a smaller \
                             {size_name}; the other edges may work without them."
                        ),
                    );
                    return Err(self.with_cause_groups(err, &part, &sharp, size, first, first_call));
                }
                Err(selected().err(
                    a.call,
                    format!(
                        "{head}: {e} cadai stopped its search for the cause: a trial \
                         `{fname}` on some of these edges ran too long in the kernel."
                    ),
                    "",
                    format!(
                        "Try a smaller {size_name}, or {fname} fewer edges per call to find \
                         the edges that fail, e.g. `part.edges(\"|Z\").{fname}(1)`."
                    ),
                ))
            }
            Op::Plane => {
                if let Some((Value::Selection(sel, _), pos)) = a.slot(0) {
                    if let Some((_, npos)) = a.slot(1) {
                        return Err(err(
                            *npos,
                            "`plane` of a face takes no normal (a second positional argument \
                             is the normal); the normal is the outward normal of the face. \
                             To set the local x axis, write it as `x_dir=...`.",
                            "Write `part.face(\">Z\").plane()` or \
                             `part.face(\">Z\").plane(x_dir=Y)`; to flip the direction use a \
                             plane on the opposite face.",
                        ));
                    }
                    return face_plane(sel, *pos, "plane", a.opt_vec3(2)?).map(Value::Plane);
                }
                let origin = a.vec3(0)?;
                let normal = a.vec3(1)?;
                let x_dir = a.opt_vec3(2)?;
                make_plane(origin, normal, x_dir)
                    .map(Value::Plane)
                    .map_err(|m| {
                        err(
                            a.call,
                            format!("`plane`: {m}"),
                            "Give a non-zero normal and an x_dir perpendicular to it, e.g. \
                             `plane(origin=[0, 0, 5], normal=Z, x_dir=X)`.",
                        )
                    })
            }
            Op::Offset => {
                let mut pl = a.plane(0)?;
                let d = a.num(1)?;
                for i in 0..3 {
                    pl.origin[i] += d * pl.normal[i];
                }
                Ok(Value::Plane(pl))
            }
            Op::Rect => {
                let (w, h, pl) = (a.num(0)?, a.num(1)?, a.plane(2)?);
                let [u, v] = a.rect_corner(w, h)?;
                for (i, v) in [(0, w), (1, h)] {
                    if !(v.is_finite() && v > 0.0) {
                        return Err(err(
                            a.slot(i).map_or(a.call, |s| s.1),
                            format!(
                                "`rect` {} = {v} is not a positive size.",
                                a.b.params[i].names[0]
                            ),
                            "Give a positive width and height; to place the rectangle \
                             elsewhere, give its centre: `at=[x, y]`.",
                        ));
                    }
                }
                let segs = [
                    Segment::Line([u + w, v]),
                    Segment::Line([u + w, v + h]),
                    Segment::Line([u, v + h]),
                    Segment::Line([u, v]),
                ];
                self.profile(a, pl, k.make_profile(&pl, [u, v], &segs))
            }
            Op::Circle => {
                let (r, at, pl) = (a.num(0)?, a.vec2(1)?, a.plane(2)?);
                self.profile(a, pl, k.make_circle_profile(&pl, at, r))
            }
            Op::Ellipse => {
                let (rx, ry) = (a.num(0)?, a.num(1)?);
                let (at, angle, pl) = (a.vec2(2)?, a.num(3)?, a.plane(4)?);
                for (i, v) in [(0, rx), (1, ry)] {
                    if !(v.is_finite() && v > MIN_SIZE) {
                        return Err(err(
                            a.slot(i).map_or(a.call, |s| s.1),
                            format!(
                                "`{fname}` {} = {v} is not a positive semi-axis (at least \
                                 {MIN_SIZE}).",
                                a.b.params[i].names[0]
                            ),
                            "Give both semi-axes (half the width and half the height) as \
                             positive numbers, e.g. `ellipse(20, 8)` is 40 × 16; turn it \
                             with `angle=`.",
                        ));
                    }
                }
                self.profile(a, pl, k.make_ellipse_profile(&pl, at, rx, ry, angle))
            }
            Op::Slot | Op::SlotCenter => {
                let (size, w) = (a.num(0)?, a.num(1)?);
                let (at, angle, pl) = (a.vec2(2)?, a.num(3)?, a.plane(4)?);
                let arg_pos = |i: usize| a.slot(i).map_or(a.call, |s| s.1);
                if !(w.is_finite() && w > MIN_SIZE) {
                    return Err(err(
                        arg_pos(1),
                        format!(
                            "`{fname}` width = {w} is not a positive size (at least \
                             {MIN_SIZE})."
                        ),
                        "Give the slot width (the diameter of its round ends) as a positive \
                         number, e.g. `slot(20, 8)`.",
                    ));
                }
                let dist = if op == Op::Slot { size - w } else { size };
                if !(size.is_finite() && dist > MIN_SIZE) {
                    let message = if op == Op::Slot {
                        format!(
                            "`{fname}` length = {size} is not longer than the width {w} (by \
                             at least {MIN_SIZE}); the length is the overall length, end to \
                             end."
                        )
                    } else {
                        format!(
                            "`{fname}` distance = {size} is not positive (at least \
                             {MIN_SIZE}); it is the distance between the centres of the two \
                             round ends."
                        )
                    };
                    return Err(err(
                        arg_pos(0),
                        message,
                        "Give an overall length larger than the width (`slot(20, 8)`), or \
                         the centre distance with `slot_center(12, 8)`; for a round hole \
                         use `circle`.",
                    ));
                }
                let (s, c) = sin_cos_deg(angle);
                let (h, r) = (dist / 2.0, w / 2.0);
                // Point at `along` on the slot axis and `across` to its left.
                let pt = |along: f64, across: f64| {
                    [
                        at[0] + along * c - across * s,
                        at[1] + along * s + across * c,
                    ]
                };
                let segs = [
                    Segment::Line(pt(h, -r)),
                    Segment::Arc {
                        through: pt(h + r, 0.0),
                        to: pt(h, r),
                    },
                    Segment::Line(pt(-h, r)),
                    Segment::Arc {
                        through: pt(-h - r, 0.0),
                        to: pt(-h, -r),
                    },
                ];
                self.profile(a, pl, k.make_profile(&pl, pt(-h, -r), &segs))
            }
            Op::RegularPolygon => {
                let (d, n) = (a.num(0)?, a.num(1)?);
                let (at, angle, flats, pl) = (a.vec2(2)?, a.num(3)?, a.bool(4)?, a.plane(5)?);
                let arg_pos = |i: usize| a.slot(i).map_or(a.call, |s| s.1);
                if !(n.is_finite() && (3.0..=MAX_SIDES as f64).contains(&n) && n.fract() == 0.0) {
                    return Err(err(
                        arg_pos(1),
                        format!(
                            "`{fname}` sides = {n} is not a whole number from 3 to \
                             {MAX_SIDES}."
                        ),
                        "Give the number of sides as a whole number, e.g. \
                         `regular_polygon(11, 6)` for a hexagon; for a round shape use \
                         `circle`.",
                    ));
                }
                let n = n as usize;
                let half_step = 180.0 / n as f64;
                let r = if flats {
                    d / 2.0 / half_step.to_radians().cos()
                } else {
                    d / 2.0
                };
                // Each side must be longer than the kernel can resolve.
                if !(d.is_finite() && 2.0 * r * half_step.to_radians().sin() > MIN_SIZE) {
                    return Err(err(
                        arg_pos(0),
                        format!(
                            "`{fname}` diameter = {d} is not a positive size, or its sides \
                             are shorter than {MIN_SIZE}."
                        ),
                        "Give the diameter through the corners, or the distance across flats \
                         with `across_flats=true`, as a positive number.",
                    ));
                }
                let pts: Vec<[f64; 2]> = (0..n)
                    .map(|i| {
                        let (s, c) = sin_cos_deg(angle + 2.0 * half_step * i as f64);
                        [at[0] + r * c, at[1] + r * s]
                    })
                    .collect();
                let segs: Vec<Segment> = pts[1..]
                    .iter()
                    .chain(std::iter::once(&pts[0]))
                    .map(|&q| Segment::Line(q))
                    .collect();
                self.profile(a, pl, k.make_profile(&pl, pts[0], &segs))
            }
            Op::Polygon | Op::Polyline => {
                let pl = a.plane(1)?;
                let (start, segs) = a.closed_path(0, op == Op::Polyline, k)?;
                self.profile(a, pl, k.make_profile(&pl, start, &segs))
            }
            Op::Arc => {
                let has3 =
                    |i: usize| matches!(a.slot(i), Some((Value::Vector(v), _)) if v.len() == 3);
                if !(has3(0) || has3(1)) {
                    return Ok(Value::Arc(a.vec2(0)?, a.vec2(1)?));
                }
                let p3 = |i: usize| match a.slot(i) {
                    Some((Value::Vector(v), _)) if v.len() == 3 => Ok([v[0], v[1], v[2]]),
                    Some((Value::Vector(v), pos)) => Err(err(
                        *pos,
                        format!(
                            "the two points of `{fname}` must have the same size: both 2 \
                             numbers [x, y] (a profile) or both 3 numbers [x, y, z] (a \
                             `path3d`); this one has {}.",
                            v.len()
                        ),
                        "Give both points as `[x, y]` in a `polyline`, or both as \
                         `[x, y, z]` in a `path3d`.",
                    )),
                    Some((v, pos)) => Err(a.type_err(i, "a 3D point [x, y, z]", v, *pos)),
                    None => unreachable!("arc points are required"),
                };
                Ok(Value::Arc3(p3(0)?, p3(1)?))
            }
            Op::RadiusArc => {
                let to = a.vec2(0)?;
                let r = a.num(1)?;
                if !(r.is_finite() && r != 0.0) {
                    let pos = a.slot(1).map_or(a.call, |(_, p)| *p);
                    return Err(err(
                        pos,
                        format!("the radius of `{fname}` is {r}; it must be a non-zero number."),
                        "Give the radius: r > 0 turns counterclockwise, r < 0 clockwise: \
                         `radius_arc([0, 10], 15)`.",
                    ));
                }
                Ok(Value::RadiusArc(to, r, a.bool(2)?))
            }
            Op::TangentArc => match a.slot(0) {
                Some((Value::Vector(v), _)) if v.len() == 3 => {
                    Ok(Value::TangentArc([v[0], v[1], v[2]], true))
                }
                _ => {
                    let [x, y] = a.vec2(0)?;
                    Ok(Value::TangentArc([x, y, 0.0], false))
                }
            },
            Op::Spline => self.spline(a),
            Op::Outline => {
                let (sel, src, pos) = a.faces(0)?;
                let pl = face_plane(&sel, pos, fname, None)?;
                self.echo(fname, &sel, &[], 0);
                let face = k.face_profile(&src, sel.indices[0]).map_err(|e| {
                    err(
                        a.call,
                        format!("`{fname}` in `{}` failed: {e}", self.stmt),
                        "Pick one planar face, e.g. `part.face(\">Z\").outline()`.",
                    )
                })?;
                Ok(Value::Profile(Rc::new(face), pl))
            }
            Op::Hull => self.hull(a),
            Op::Fillet2d => {
                let (face, pl) = self.one_region(a, 0)?;
                let r = a.num(1)?;
                if !(r.is_finite() && r > 0.0) {
                    return Err(err(
                        a.arg_pos(1),
                        format!("`{fname}` radius = {r} is not a positive size."),
                        "Give a positive radius, e.g. `profile.fillet2d(3)`.",
                    ));
                }
                let what = format!("`{fname}`");
                let corners: Vec<[f64; 2]> = k
                    .profile_corners(&face)
                    .map_err(|e| kernel_err(a.call, &what, e))?
                    .into_iter()
                    .map(|c| plane_local(&pl, c))
                    .collect();
                if corners.is_empty() {
                    return Err(err(
                        a.call,
                        format!(
                            "`{fname}`: the profile has no corners; it is smooth everywhere \
                             (e.g. a circle)."
                        ),
                        "Round only profiles with sharp corners, e.g. `rect(60, 40).fillet2d(5)`.",
                    ));
                }
                let mut picked: Vec<usize> = Vec::new();
                // The `at=` point that picked each corner of `picked`.
                let mut by: Vec<[f64; 2]> = Vec::new();
                match a.slot(2) {
                    None => picked.extend(0..corners.len()),
                    Some((v, at_pos)) => {
                        let points: Vec<(&Value<K::Shape>, Pos)> = match v {
                            Value::List(items) => items.iter().map(|(v, p)| (v, *p)).collect(),
                            v => vec![(v, *at_pos)],
                        };
                        for (v, ppos) in points {
                            let p = a.point(2, v, ppos)?;
                            let dist = |c: &[f64; 2]| (c[0] - p[0]).hypot(c[1] - p[1]);
                            let (i, near) = corners
                                .iter()
                                .enumerate()
                                .min_by(|x, y| dist(x.1).total_cmp(&dist(y.1)))
                                .expect("corners is not empty");
                            let d = dist(near);
                            if d.is_nan() || d > r.max(1.0) {
                                return Err(err(
                                    ppos,
                                    format!(
                                        "`{fname}` point [{}, {}] is not at a corner of the \
                                         profile: the nearest corner is [{}, {}], {} away.",
                                        p[0],
                                        p[1],
                                        tidy(near[0]),
                                        tidy(near[1]),
                                        tidy(d)
                                    ),
                                    format!(
                                        "Give the corner point in the coordinates of the plane \
                                         the profile was drawn on (within max(radius, 1) of \
                                         it); a `move` or `rotate` in that plane does not \
                                         change them. The corners are: {}. Leave out `at=` to \
                                         round every corner.",
                                        corners
                                            .iter()
                                            .map(|c| format!("[{}, {}]", tidy(c[0]), tidy(c[1])))
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    ),
                                ));
                            }
                            if let Some(k) = picked.iter().position(|&j| j == i) {
                                let q = by[k];
                                return Err(err(
                                    ppos,
                                    format!(
                                        "`{fname}` points [{}, {}] and [{}, {}] both pick the \
                                         corner [{}, {}]; each point rounds one corner.",
                                        tidy(q[0]),
                                        tidy(q[1]),
                                        tidy(p[0]),
                                        tidy(p[1]),
                                        tidy(near[0]),
                                        tidy(near[1])
                                    ),
                                    format!(
                                        "Give each corner once, in the coordinates of the \
                                         plane the profile was drawn on. The corners are: {}.",
                                        corners
                                            .iter()
                                            .map(|c| format!("[{}, {}]", tidy(c[0]), tidy(c[1])))
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    ),
                                ));
                            }
                            picked.push(i);
                            by.push(p);
                        }
                    }
                }
                k.fillet_profile(&face, r, &picked)
                    .map(|s| Value::Profile(Rc::new(s), pl))
                    .map_err(|e| {
                        err(
                            a.call,
                            format!("`{fname}` with radius {r} in `{}` failed: {e}", self.stmt),
                            "Use a smaller radius: a fillet needs room on both edges of its \
                             corner, and two fillets on one edge share its length.",
                        )
                    })
            }
            Op::Offset2d | Op::Inset => {
                let (face, pl) = self.one_region(a, 0)?;
                let given = a.num(1)?;
                if !given.is_finite() || given == 0.0 {
                    return Err(err(
                        a.arg_pos(1),
                        format!("`{fname}` distance = {given} changes nothing."),
                        "Give a non-zero distance: `offset2d(profile, 3)` grows the profile by \
                         3, `offset2d(profile, -3)` (or `inset(profile, 3)`) shrinks it by 3.",
                    ));
                }
                let d = if op == Op::Inset { -given } else { given };
                let round = match a.opt_str(2)? {
                    None => true,
                    Some(s) => match s.to_lowercase().as_str() {
                        "arc" | "round" | "rounded" => true,
                        "intersection" | "sharp" | "intersect" | "miter" => false,
                        _ => {
                            return Err(err(
                                a.arg_pos(2),
                                format!("`{fname}` kind = \"{s}\" is not a corner join."),
                                "Use kind=\"arc\" (round corners, the default) or \
                                 kind=\"intersection\" (sharp corners).",
                            ))
                        }
                    },
                };
                let grown = k.offset_profile(&face, d, round).map_err(|e| {
                    err(
                        a.call,
                        format!("`{fname}` by {given} in `{}` failed: {e}", self.stmt),
                        "Read the message for what failed. A positive distance grows the \
                             profile and shrinks its holes; a negative one shrinks the profile \
                             (keep it below half the narrowest width) and grows its holes.",
                    )
                })?;
                let area = |s: &K::Shape| {
                    k.metrics(s)
                        .map(|m| m.area)
                        .map_err(|e| kernel_err(a.call, &format!("`{fname}`"), e))
                };
                let (before, after) = (area(&face)?, area(&grown)?);
                if (after - before).abs() <= NO_EFFECT * before.max(1.0) {
                    return Err(err(
                        a.call,
                        format!(
                            "`{fname}` by {given} in `{}` returned the profile unchanged (same \
                             area {}): the kernel reported success but did nothing.",
                            self.stmt,
                            num(after)
                        ),
                        "Change the distance slightly or simplify the profile, then evaluate \
                         again.",
                    ));
                }
                self.note_unchecked(a.call, &grown);
                Ok(Value::Profile(Rc::new(grown), pl))
            }
            Op::Extrude | Op::Pad => {
                let (base, prof_i) = if op == Op::Pad {
                    (Some(a.shape(0)?), 1)
                } else {
                    (None, 0)
                };
                let (face, pl) = a.profile(prof_i)?;
                let d = a.num(prof_i + 1)?;
                let sym = a.bool(prof_i + 2)?;
                if !d.is_finite() || d == 0.0 {
                    return Err(err(
                        a.slot(prof_i + 1).map_or(a.call, |s| s.1),
                        format!("`{fname}` distance = {d} gives no solid."),
                        "Give a non-zero distance; a negative distance extrudes to the other \
                         side of the plane.",
                    ));
                }
                let span = if sym { (-d / 2.0, d / 2.0) } else { (0.0, d) };
                let tool = self.prism(a, &face, &pl, span)?;
                match base {
                    None => Ok(Value::Shape(Rc::new(tool))),
                    Some(part) => self.fuse_connected(
                        a.call,
                        &format!("`{fname}`"),
                        &part,
                        &tool,
                        "Move the profile onto the part: check `at=` and the plane (origin, \
                         `offset` distance, normal direction; a pad grows along the plane \
                         normal, a negative distance grows the other way). Sketching on a face \
                         of the part (`plane=part.face(\">Z\")`) puts the profile on it.",
                    ),
                }
            }
            Op::Pocket => {
                let part = a.shape(0)?;
                let (face, pl) = a.profile(1)?;
                let depth = a.opt_num(2)?;
                let through = a.bool(3)?;
                let sym = a.bool(4)?;
                let usage = "Give either a depth (`part.pocket(profile, 5)`) or `through=true`.";
                let span = match (depth, through) {
                    (Some(_), true) => {
                        return Err(err(
                            a.call,
                            "`pocket` got both a depth and `through=true`.",
                            usage,
                        ))
                    }
                    (None, false) => {
                        return Err(err(
                            a.call,
                            "`pocket` needs a depth or `through=true`; neither is given.",
                            usage,
                        ))
                    }
                    (Some(d), false) => {
                        if !d.is_finite() || d == 0.0 {
                            return Err(err(
                                a.slot(2).map_or(a.call, |s| s.1),
                                format!("`pocket` depth = {d} cuts nothing."),
                                "Give a non-zero depth; a pocket cuts against the plane \
                                 normal, a negative depth cuts along it.",
                            ));
                        }
                        if sym {
                            (-d / 2.0, d / 2.0)
                        } else if d > 0.0 {
                            (-d, 0.0)
                        } else {
                            (0.0, -d)
                        }
                    }
                    (None, true) => {
                        let bbox = k
                            .metrics(&part)
                            .map_err(|e| kernel_err(a.call, "`pocket`", e))?
                            .bbox;
                        // Signed distances of the part's bbox corners from the plane.
                        let mut lo = f64::INFINITY;
                        let mut hi = f64::NEG_INFINITY;
                        for i in 0..8 {
                            let c = [
                                if i & 1 == 0 { bbox.min[0] } else { bbox.max[0] },
                                if i & 2 == 0 { bbox.min[1] } else { bbox.max[1] },
                                if i & 4 == 0 { bbox.min[2] } else { bbox.max[2] },
                            ];
                            let t: f64 = (0..3).map(|j| (c[j] - pl.origin[j]) * pl.normal[j]).sum();
                            lo = lo.min(t);
                            hi = hi.max(t);
                        }
                        if sym {
                            let l = lo.abs().max(hi.abs()) + 1.0;
                            (-l, l)
                        } else {
                            if lo >= -1e-9 {
                                return Err(err(
                                    a.call,
                                    format!(
                                        "`pocket` with `through=true` cuts against the plane \
                                         normal {:?}, but {} lies entirely on the normal side \
                                         of the profile plane, so nothing is cut.",
                                        pl.normal,
                                        self.name_of(&part)
                                    ),
                                    "Put the profile plane on or above the face to cut into, \
                                     flip the plane, or add `symmetric=true` to cut both ways.",
                                ));
                            }
                            (lo - 1.0, 0.0)
                        }
                    }
                };
                let tool = self.prism(a, &face, &pl, span)?;
                self.cut_some(
                    a,
                    &part,
                    &tool,
                    "the extruded profile",
                    "Check the profile position (`at=`, plane origin) and the cut \
                     direction: a pocket cuts against the plane normal; a negative depth \
                     cuts along it.",
                    "The pocket cuts the part in two: use a smaller depth (not \
                     `through=true`), or change the profile size and position so that material \
                     remains beside it.",
                )
            }
            Op::Revolve | Op::Revolution | Op::Groove => {
                let (base, i) = if op == Op::Revolve {
                    (None, 0)
                } else {
                    (Some(a.shape(0)?), 1)
                };
                let (face, _) = self.one_region(a, i)?;
                let (angle, axis, origin) = (a.num(i + 1)?, a.vec3(i + 2)?, a.vec3(i + 3)?);
                let tool = k
                    .revolve(&face, origin, axis, angle)
                    .and_then(|s| k.tagged(&s, &self.stmt))
                    .map_err(|e| {
                        err(
                            a.call,
                            format!("`{fname}` in `{}` failed: {e}", self.stmt),
                            "The axis (`axis=` direction through `origin=`) must lie in the \
                             profile plane, and the profile must stay on one side of it. For a \
                             turned part, draw half of its cross-section on XZ (local x = \
                             radius, local y = height) and revolve about Z; for a plane moved \
                             with `offset`, move `origin=` by the same distance. Angle: \
                             0 < |angle| <= 360.",
                        )
                    })?;
                match (op, base) {
                    (Op::Groove, Some(part)) => self.cut_some(
                        a,
                        &part,
                        &tool,
                        "the revolved profile",
                        "Check the profile position: it must overlap the part's material \
                         when turned about the axis (radius = distance from the axis).",
                        "The groove cuts the part in two: make it shallower (its depth = how \
                         far the profile reaches toward the axis) or change its position and \
                         width so that material remains around the axis.",
                    ),
                    (_, Some(part)) => self.fuse_connected(
                        a.call,
                        &format!("`{fname}`"),
                        &part,
                        &tool,
                        "Check the profile position: turned about the axis (`axis=` through \
                         `origin=`), it must reach the part's material (radius = distance from \
                         the axis).",
                    ),
                    (_, None) => Ok(Value::Shape(Rc::new(tool))),
                }
            }
            Op::Path3d => Ok(Value::Path3(a.path3(0)?)),
            Op::Helix => self.helix(a),
            Op::Thread | Op::ThreadRod => self.thread(a, op),
            Op::Sweep | Op::SweepAdd | Op::SweepCut => self.sweep(a, op),
            Op::Loft | Op::LoftAdd | Op::LoftCut => self.loft(a, op),
            Op::Shell => {
                let part = a.shape(0)?;
                let (faces, src, faces_pos) = a.faces(1)?;
                self.same_part(fname, &part, &src, faces_pos)?;
                self.echo(fname, &faces, &[], 0);
                let given = a.num(2)?;
                // The walls always grow inward, so the sign carries no information.
                let t = if given < 0.0 { -given } else { given };
                let walls = k.shell(&part, &faces.indices, t, &self.stmt).map_err(|e| {
                    // A contact is the likely cause only if a much thinner wall fails too.
                    // Approximated fillet seams are smooth here: a contact at a round's end
                    // would send the agent to a cavity cut.
                    let found = k.tangent_contacts(&part, true).unwrap_or_default();
                    let contacts: Vec<[f64; 3]> = found.iter().map(|c| c.point).collect();
                    let caused = !contacts.is_empty()
                        && k.shell(&part, &faces.indices, t / 10.0, &self.stmt)
                            .is_err();
                    if caused {
                        return err(
                            a.call,
                            format!(
                                "`shell` in `{}` failed with the open {}: {e} A wall of a \
                                 tenth of this thickness fails too, and the part has a {}: \
                                 there two faces touch with the same normal (e.g. a cylinder \
                                 tangent to a plane face), and the inner walls cannot follow \
                                 it.",
                                self.stmt,
                                describe_selection(&faces),
                                describe_contacts(&contacts)
                            ),
                            format!(
                                "A thinner wall does not help, and neither does a move or size \
                                 change of 0.001: the inner walls meet the feature again. {}\
                                 Or hollow the part with a cavity cut instead of `shell`: \
                                 `part - extrude(outline.offset2d(-t), h - t)` (outline = the \
                                 base profile, t = the wall, h = the height). Nothing was \
                                 changed.",
                                shell_contact_move(&found, t)
                            ),
                        );
                    }
                    let obstacle = k.shell_obstacle(&part, &faces.indices, t).ok().flatten();
                    let all = k.faces(&part).unwrap_or_default();
                    if let Some((cause, hint)) =
                        obstacle.and_then(|o| shell_obstacle_text(&o, &all, t))
                    {
                        return err(
                            a.call,
                            format!(
                                "`shell` in `{}` failed with the open {}: {e} {cause}",
                                self.stmt,
                                describe_selection(&faces)
                            ),
                            hint,
                        );
                    }
                    if let Some((cause, hint)) = self.round_end_cause(&part, &faces.indices, t) {
                        let text = e.to_string().replace(&cad_kernel::shell_guess(t), "");
                        return err(
                            a.call,
                            format!(
                                "`shell` in `{}` failed with the open {}: {} {cause}",
                                self.stmt,
                                describe_selection(&faces),
                                text.trim_end()
                            ),
                            hint,
                        );
                    }
                    let hint = if e.message.contains("the thickness is not the cause") {
                        "A smaller thickness does not help. Change the open faces (e.g. also \
                         open a face that is flush across two parts), or shell each part \
                         before the union and unite the hollow parts. Nothing was changed."
                    } else {
                        "Use a thickness well below half the smallest wall-to-wall size, \
                         and open faces of this part, e.g. \
                         `part.faces(\">Z\").shell(2)`. Nothing was changed."
                    };
                    err(
                        a.call,
                        format!(
                            "`shell` in `{}` failed with the open {}: {e}",
                            self.stmt,
                            describe_selection(&faces)
                        ),
                        hint,
                    )
                })?;
                self.note_unchecked(a.call, &walls);
                self.changed(a.call, "`shell`", &part, &walls)?;
                let made = self.not_split(
                    a.call,
                    "`shell`",
                    &part,
                    walls,
                    "The remaining walls do not share a face: open fewer faces so that the \
                     kept faces stay connected.",
                )?;
                if given < 0.0 {
                    self.call_notes.borrow_mut().push((
                        a.call.line,
                        format!(
                            "shell in `{}`: the wall grows inward with thickness {}; cadai \
                             takes positive values",
                            self.stmt,
                            radius_text(t)
                        ),
                    ));
                }
                Ok(made)
            }
            Op::Draft => {
                let part = a.shape(0)?;
                let (faces, src, faces_pos) = a.faces(1)?;
                self.same_part(fname, &part, &src, faces_pos)?;
                self.echo(fname, &faces, &[], 0);
                let angle = a.num(2)?;
                if !(angle.is_finite() && angle != 0.0 && angle.abs() < 90.0) {
                    return Err(err(
                        a.slot(2).map_or(a.call, |s| s.1),
                        format!("`draft` angle = {angle} is not valid; it must be 0 < |angle| < 90 degrees."),
                        "Give the draft angle in degrees, e.g. `draft(5, XY)`; a negative angle \
                         tilts the faces the other way.",
                    ));
                }
                let neutral = a.plane(3)?;
                let pull = match a.opt_vec3(4)? {
                    None => neutral.normal,
                    Some(v) => {
                        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                        if !(len.is_finite() && len > 1e-12) {
                            return Err(err(
                                a.arg_pos(4),
                                format!(
                                    "`draft` pull = {v:?} is the zero vector; it has no direction."
                                ),
                                "Give the direction the part leaves the mould in, e.g. \
                                 `pull=Z`, or leave `pull` out to pull along the neutral \
                                 plane normal.",
                            ));
                        }
                        let u = [v[0] / len, v[1] / len, v[2] / len];
                        let n = neutral.normal;
                        if (u[0] * n[0] + u[1] * n[1] + u[2] * n[2]).abs() < 1e-6 {
                            return Err(err(
                                a.arg_pos(4),
                                format!(
                                    "`draft` pull = {v:?} is parallel to the neutral plane, so \
                                     the faces cannot be tilted toward it about that plane."
                                ),
                                "Give a pull that crosses the neutral plane, e.g. `pull=Z` \
                                 for a neutral plane `XY.offset(10)` or an inclined plane \
                                 `plane(origin=[0, 0, 20], normal=[0, sin(20), cos(20)])`.",
                            ));
                        }
                        u
                    }
                };
                let drafted = k
                    .draft(&part, &faces.indices, angle, &neutral, pull, &self.stmt)
                    .map_err(|e| {
                        if !e.is_deadline() && !is_draft_hang(&e) {
                            if let Some((why, hint)) =
                                self.draft_limit(&part, &faces, angle, &neutral, pull)
                            {
                                return err(
                                    a.call,
                                    format!(
                                        "`draft` in `{}` failed with the {}: {why}",
                                        self.stmt,
                                        describe_selection(&faces)
                                    ),
                                    hint,
                                );
                            }
                        }
                        err(
                            a.call,
                            format!(
                                "`draft` in `{}` failed with the {}: {e}",
                                self.stmt,
                                describe_selection(&faces)
                            ),
                            "Change what the message names: the angle, the selected faces or \
                             the neutral plane. A working form: \
                             `part.faces(\"#Z\").draft(5, XY)`. Nothing was changed.",
                        )
                    })?;
                self.changed(a.call, "`draft`", &part, &drafted)?;
                let summary = self.draft_summary(&part, &drafted, angle, pull);
                if let Some(e) = self.echoes.borrow_mut().last_mut() {
                    e.line.insert_str(e.short.len(), &summary);
                    e.short.push_str(&summary);
                }
                Ok(Value::Shape(Rc::new(drafted)))
            }
            Op::FullRound => self.full_round(a),
            Op::Rib => self.rib(a),
            Op::MaxFillet => self.max_fillet(a),
            Op::Printability => self.printability(a),
            Op::BestOrientation => self.best_orientation(a),
            Op::Hole => self.hole(a),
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
            Op::Sin => Ok(Value::Num(sin_cos_deg(a.num(0)?).0)),
            Op::Cos => Ok(Value::Num(sin_cos_deg(a.num(0)?).1)),
            Op::Tan => {
                let deg = a.num(0)?;
                let (s, c) = sin_cos_deg(deg);
                if c == 0.0 {
                    return Err(err(
                        a.call,
                        format!("`tan({deg})` is undefined: the angle is 90 degrees plus a multiple of 180."),
                        "The angle is in degrees. For a vertical direction use `sin`/`cos` \
                         instead of a slope, or check the angle expression.",
                    ));
                }
                Ok(Value::Num(s / c))
            }
            Op::Asin | Op::Acos => {
                let x = a.num(0)?;
                if x.is_nan() || x.abs() > 1.0 + 1e-12 {
                    return Err(err(
                        a.call,
                        format!(
                            "`{fname}({x})` is undefined: the argument must be between -1 and 1."
                        ),
                        format!(
                            "Check the ratio inside `{fname}(...)`: it is a side divided by the \
                             hypotenuse, so it is never larger than 1. The result is in degrees."
                        ),
                    ));
                }
                let x = x.clamp(-1.0, 1.0);
                let rad = if matches!(op, Op::Asin) {
                    x.asin()
                } else {
                    x.acos()
                };
                Ok(Value::Num(rad.to_degrees()))
            }
            Op::Atan => Ok(Value::Num(a.num(0)?.atan().to_degrees())),
            Op::Atan2 => {
                let (y, x) = (a.num(0)?, a.num(1)?);
                if y == 0.0 && x == 0.0 {
                    return Err(err(
                        a.call,
                        "`atan2(0, 0)` is undefined: the vector (0, 0) has no direction.",
                        "Give the y and x components of a nonzero vector: `atan2(dy, dx)` \
                         gives its angle from +X in degrees (-180 to 180).",
                    ));
                }
                Ok(Value::Num(y.atan2(x).to_degrees()))
            }
            Op::Radians => Ok(Value::Num(a.num(0)?.to_radians())),
            Op::Degrees => Ok(Value::Num(a.num(0)?.to_degrees())),
            Op::Round => {
                let x = a.num(0)?;
                let digits = a.num(1)?;
                if !(digits.fract() == 0.0 && (0.0..=15.0).contains(&digits)) {
                    return Err(err(
                        a.slot(1).map_or(a.call, |s| s.1),
                        format!(
                            "`round` digits = {digits} is not valid; it must be a whole number \
                             from 0 to 15."
                        ),
                        "Write `round(x)` for a whole number or `round(x, 2)` for two decimals.",
                    ));
                }
                let scale = 10f64.powi(digits as i32);
                let scaled = x * scale;
                if !scaled.is_finite() {
                    // So large that it has no fractional digits left.
                    return Ok(Value::Num(x));
                }
                Ok(Value::Num(scaled.round() / scale))
            }
            Op::Floor => Ok(Value::Num(a.num(0)?.floor())),
            Op::Ceil => Ok(Value::Num(a.num(0)?.ceil())),
            Op::Pow => {
                let (x, y) = (a.num(0)?, a.num(1)?);
                power(x, y).map(Value::Num).ok_or_else(|| {
                    err(
                        a.call,
                        format!("`pow({x}, {y})` has no real finite value."),
                        POWER_HINT,
                    )
                })
            }
        }
    }
}

impl<K: Kernel> Ev<'_, K> {
    /// An error unless the faces given to `fname` were selected from `part`.
    fn same_part(
        &self,
        fname: &str,
        part: &Rc<K::Shape>,
        src: &Rc<K::Shape>,
        pos: Pos,
    ) -> Result<(), LangError> {
        if Rc::ptr_eq(src, part) {
            return Ok(());
        }
        Err(err(
            pos,
            format!(
                "the faces were selected from another shape ({}), but `{fname}` changes {}.",
                self.name_of(src),
                self.name_of(part)
            ),
            format!("Select faces of the part you change: `part.faces(\">Z\").{fname}(...)`."),
        ))
    }

    /// `hole(part, face, at, diameter, depth | through, cbore_*, csk_*)`: one hole per point,
    /// cut against the outward normal of the planar face.
    fn hole(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let part = a.shape(0)?;
        let (faces, src, faces_pos) = a.faces(1)?;
        self.same_part("hole", &part, &src, faces_pos)?;
        self.echo("hole", &faces, &[], 0);
        let pick_one = "Pick one planar face, e.g. `part.face(\">Z\")`, and put the hole \
                        centre on it with `at=[x, y, z]`.";
        if faces.items.len() != 1 {
            return Err(err(
                faces_pos,
                format!(
                    "`hole` needs exactly one face, but the selection has {}.",
                    describe_selection(&faces)
                ),
                pick_one,
            ));
        }
        let face = &faces.items[0];
        let n = match (face.kind, face.normal) {
            (cad_kernel::GeomKind::Plane, Some(n)) => n,
            _ => {
                return Err(err(
                    faces_pos,
                    format!(
                        "`hole` needs a planar face, but the selected face is a {} face.",
                        face.kind.name()
                    ),
                    pick_one,
                ))
            }
        };
        let points = a.points3(2)?;
        let num_at = |i: usize| a.slot(i).map_or(a.call, |s| s.1);
        let positive = |i: usize, v: f64| -> Result<f64, LangError> {
            if v.is_finite() && v > 0.0 {
                Ok(v)
            } else {
                Err(err(
                    num_at(i),
                    format!(
                        "`hole` {} = {v} is not valid; it must be a positive number.",
                        a.b.params[i].names[0]
                    ),
                    "Give sizes as positive numbers, e.g. `diameter=6.6, depth=10`.",
                ))
            }
        };
        let r = positive(3, a.num(3)?)? / 2.0;
        let depth = match (a.opt_num(4)?, a.bool(5)?) {
            (Some(d), false) => Some(positive(4, d)?),
            (None, true) => None,
            (Some(_), true) => {
                return Err(err(
                    a.call,
                    "`hole` got both a depth and `through=true`.",
                    "Give either `depth=...` (blind hole) or `through=true`.",
                ))
            }
            (None, false) => {
                return Err(err(
                    a.call,
                    "`hole` needs a depth or `through=true`; neither is given.",
                    "Give either `depth=...` (blind hole) or `through=true`.",
                ))
            }
        };
        let (cb_d, cb_depth) = (a.opt_num(6)?, a.opt_num(7)?);
        let (csk_d, csk_angle) = (a.opt_num(8)?, a.opt_num(9)?);
        if (cb_d.is_some() || cb_depth.is_some()) && (csk_d.is_some() || csk_angle.is_some()) {
            return Err(err(
                a.call,
                "`hole` got counterbore (cbore_diameter, cbore_depth) and countersink \
                 (csk_diameter, csk_angle) arguments; a hole has one or the other.",
                "Remove the cbore_* or the csk_* arguments.",
            ));
        }
        // The hole tool: half cross-section, u = radius, v = depth below the face.
        let mut corners: Vec<[f64; 2]> = vec![[0.0, 0.0]];
        // Depth the top part (counterbore or countersink) needs below the face.
        let mut top_depth = 0.0;
        match (cb_d, cb_depth, csk_d, csk_angle) {
            (Some(cd), Some(cdep), None, None) => {
                let rc = positive(6, cd)? / 2.0;
                let cdep = positive(7, cdep)?;
                if rc <= r {
                    return Err(err(
                        num_at(6),
                        format!(
                            "`hole` cbore_diameter = {cd} must be larger than the diameter {}.",
                            2.0 * r
                        ),
                        "A counterbore is the wider, shallow bore at the top of the hole.",
                    ));
                }
                corners.extend([[rc, 0.0], [rc, cdep], [r, cdep]]);
                top_depth = cdep;
                if let Some(d) = depth {
                    if cdep >= d {
                        return Err(err(
                            num_at(7),
                            format!(
                                "`hole` cbore_depth = {cdep} must be smaller than the hole \
                                 depth {d}."
                            ),
                            "The depth is the total depth of the hole from the face, \
                             counterbore included.",
                        ));
                    }
                }
            }
            (Some(_), None, None, None) | (None, Some(_), None, None) => {
                let (given, missing) = if cb_d.is_some() {
                    ("cbore_diameter", "cbore_depth")
                } else {
                    ("cbore_depth", "cbore_diameter")
                };
                return Err(err(
                    a.call,
                    format!("`hole` got {given} but no {missing}; a counterbore needs both."),
                    "Give `cbore_diameter=...` and `cbore_depth=...`.",
                ));
            }
            (None, None, Some(kd), angle) => {
                let rk = positive(8, kd)? / 2.0;
                let angle = angle.unwrap_or(82.0);
                if !(angle.is_finite() && angle > 0.0 && angle < 180.0) {
                    return Err(err(
                        num_at(9),
                        format!(
                            "`hole` csk_angle = {angle} is not valid; it is the included cone \
                             angle, 0 < csk_angle < 180."
                        ),
                        "Common countersink angles are 82 (default), 90 and 100 degrees.",
                    ));
                }
                if rk <= r {
                    return Err(err(
                        num_at(8),
                        format!(
                            "`hole` csk_diameter = {kd} must be larger than the diameter {}.",
                            2.0 * r
                        ),
                        "A countersink is the cone at the top of the hole; its diameter is \
                         the diameter at the face.",
                    ));
                }
                let h = (rk - r) / (angle.to_radians() / 2.0).tan();
                if let Some(d) = depth {
                    if h >= d {
                        return Err(err(
                            num_at(8),
                            format!(
                                "the countersink cone (csk_diameter = {kd}, csk_angle = \
                                 {angle}) is {} deep, not less than the hole depth {d}.",
                                short(h)
                            ),
                            "Give a larger depth or a smaller csk_diameter.",
                        ));
                    }
                }
                corners.extend([[rk, 0.0], [r, h]]);
                top_depth = h;
            }
            (None, None, None, Some(_)) => {
                return Err(err(
                    num_at(9),
                    "`hole` got csk_angle but no csk_diameter.",
                    "Give `csk_diameter=...` for a countersink, or remove csk_angle.",
                ))
            }
            (None, None, None, None) => corners.push([r, 0.0]),
            _ => unreachable!("counterbore and countersink together are rejected above"),
        }
        let bbox = k
            .metrics(&part)
            .map_err(|e| kernel_err(a.call, "`hole`", e))?
            .bbox;
        let dot = |p: [f64; 3], q: [f64; 3]| (0..3).map(|i| p[i] * q[i]).sum::<f64>();
        let tol = 1e-6
            * bbox
                .max
                .iter()
                .chain(&bbox.min)
                .fold(1.0f64, |m, v| m.max(v.abs()));
        let x_dir = make_plane([0.0; 3], n, None)
            .map_err(|m| err(a.call, format!("`hole`: {m}"), pick_one))?
            .x_dir;
        let m = [
            n[1] * x_dir[2] - n[2] * x_dir[1],
            n[2] * x_dir[0] - n[0] * x_dir[2],
            n[0] * x_dir[1] - n[1] * x_dir[0],
        ];
        let mut current = Rc::clone(&part);
        for (p, ppos) in points {
            if !p.iter().all(|c| c.is_finite()) {
                return Err(err(
                    ppos,
                    format!("the hole point {p:?} has a non-finite coordinate."),
                    "Use finite numbers.",
                ));
            }
            let off = dot(
                [
                    p[0] - face.center[0],
                    p[1] - face.center[1],
                    p[2] - face.center[2],
                ],
                n,
            );
            if off.abs() > tol {
                return Err(err(
                    ppos,
                    format!(
                        "the hole point [{}, {}, {}] is {} away from the plane of the selected \
                         face (normal {:?}, through ({}, {}, {})).",
                        short(p[0]),
                        short(p[1]),
                        short(p[2]),
                        short(off.abs()),
                        n.map(short),
                        short(face.center[0]),
                        short(face.center[1]),
                        short(face.center[2])
                    ),
                    "Give `at` on the face: its coordinate along the face normal must equal \
                     the face's.",
                ));
            }
            let d = match depth {
                Some(d) => d,
                None => {
                    // Past the far side of the part's bbox, below the face.
                    let mut far: f64 = 0.0;
                    for i in 0..8 {
                        let c = [
                            if i & 1 == 0 { bbox.min[0] } else { bbox.max[0] },
                            if i & 2 == 0 { bbox.min[1] } else { bbox.max[1] },
                            if i & 4 == 0 { bbox.min[2] } else { bbox.max[2] },
                        ];
                        far = far.max(dot([p[0] - c[0], p[1] - c[1], p[2] - c[2]], n));
                    }
                    far.max(top_depth) + 1.0
                }
            };
            let mut path = corners.clone();
            path.extend([[r, d], [0.0, d]]);
            let segs: Vec<Segment> = path[1..]
                .iter()
                .chain(std::iter::once(&path[0]))
                .map(|q| Segment::Line(*q))
                .collect();
            let plane = Plane {
                origin: p,
                x_dir,
                normal: m,
            };
            let tool = k
                .make_profile(&plane, path[0], &segs)
                .and_then(|prof| k.revolve(&prof, p, n, 360.0))
                .and_then(|s| k.tagged(&s, &self.stmt))
                .map_err(|e| kernel_err(a.call, "`hole`", e))?;
            let cut = self
                .cut_some(
                    a,
                    &current,
                    &tool,
                    "the hole",
                    "Put `at` on the selected face, inside the part's material and not on an \
                     earlier hole of the same call; the hole goes against the face's outward \
                     normal.",
                    "The hole cuts the part in two: use a smaller diameter, or move its \
                     position (`at`) so that material remains around it.",
                )
                .map_err(|mut e| {
                    e.line = ppos.line;
                    e.col = ppos.col;
                    e.message = format!(
                        "the hole at [{}, {}, {}]: {}",
                        short(p[0]),
                        short(p[1]),
                        short(p[2]),
                        e.message
                    );
                    e
                })?;
            current = match cut {
                Value::Shape(s) => s,
                _ => unreachable!("cut_some returns a shape"),
            };
        }
        Ok(Value::Shape(current))
    }

    /// Union of `count` copies of `shape`: copy 0 is `shape`, copy i is `place(shape, i)`.
    /// Copies may be disjoint; the result is then one shape of several solids.
    fn pattern(
        &self,
        a: &Args<K::Shape>,
        shape: &Rc<K::Shape>,
        count: usize,
        place: impl Fn(&K::Shape, usize) -> Result<K::Shape, KernelError>,
    ) -> Result<Value<K::Shape>, LangError> {
        let what = format!("`{}`", a.b.names[0]);
        let copies = (1..count)
            .map(|i| place(shape, i).map_err(|e| kernel_err(a.call, &what, e)))
            .collect::<Result<Vec<_>, _>>()?;
        if copies.is_empty() {
            return Ok(Value::Shape(Rc::clone(shape)));
        }
        // All copies in one boolean. Its result counts only with the volume of `count`
        // disjoint copies (to one copy's tolerance, so a lost copy shows); copies that
        // overlap, or a failed run, take the copy-by-copy union with its checks and retries.
        let mut all: Vec<&K::Shape> = vec![shape];
        all.extend(copies.iter());
        match self.k.union_all(&all) {
            Ok(joined) => {
                let one = self.volume_at(a.call, &what, shape)?;
                let got = self.volume_at(a.call, &what, &joined)?;
                let want = one * count as f64;
                if (got - want).abs() <= VOLUME_TOL * one + 1e-6 * want {
                    return Ok(Value::Shape(Rc::new(joined)));
                }
            }
            Err(e) if e.is_deadline() => return Err(kernel_err(a.call, &what, e)),
            Err(_) => {}
        }
        let mut acc = Rc::clone(shape);
        for copy in copies {
            let joined =
                self.boolean_ladder(a.call, &what, BooleanOp::Union, &acc, &copy, |j| {
                    self.check_union(a.call, &what, &acc, &copy, &j, false)?;
                    Ok(j)
                })?;
            acc = Rc::new(joined);
        }
        Ok(Value::Shape(acc))
    }

    /// Union of the listed shapes, or of the listed profiles on one plane; members may be
    /// separate, like the copies of a pattern. The first member decides the kind.
    fn group(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let fname = a.b.names[0];
        let want = "a list of shapes or a list of profiles";
        let items: &[(Value<K::Shape>, Pos)] = match a.slot(0) {
            Some((Value::List(items), _)) => items,
            Some((Value::Vector(v), _)) if v.is_empty() => &[],
            Some((v, pos)) => return Err(a.type_err(0, want, v, *pos)),
            None => unreachable!("group members are required"),
        };
        let wrong_member = |v: &Value<K::Shape>, pos: Pos| {
            let mut e = a.type_err(0, want, v, pos);
            e.message = match (&items[0].0, v) {
                (Value::Shape(_), Value::Profile(..)) | (Value::Profile(..), Value::Shape(_)) => {
                    format!(
                        "`{fname}` cannot mix profiles and shapes (solids): the first member is \
                         {}, this one is {}.",
                        items[0].0.type_name(),
                        v.type_name()
                    )
                }
                _ => format!(
                    "every member of `{fname}` must be a shape, or every member a profile; got \
                     {}.",
                    v.type_name()
                ),
            };
            e
        };
        if let Some((Value::Profile(first, plane), _)) = items.first() {
            let mut acc = Rc::clone(first);
            for (v, pos) in &items[1..] {
                let Value::Profile(p, pl) = v else {
                    return Err(wrong_member(v, *pos));
                };
                acc = Rc::new(self.combine_profiles(
                    *pos,
                    &format!("`{fname}`"),
                    ProfileOp::Union,
                    (&acc, plane),
                    (p, pl),
                )?);
            }
            return Ok(Value::Profile(acc, *plane));
        }
        let mut acc: Option<Rc<K::Shape>> = None;
        for (v, pos) in items {
            let Value::Shape(s) = v else {
                return Err(wrong_member(v, *pos));
            };
            acc = Some(match acc {
                None => Rc::clone(s),
                Some(prev) => {
                    let what = format!("`{fname}`");
                    let joined =
                        self.boolean_ladder(*pos, &what, BooleanOp::Union, &prev, s, |j| {
                            self.check_union(*pos, &what, &prev, s, &j, false)?;
                            Ok(j)
                        })?;
                    Rc::new(joined)
                }
            });
        }
        match acc {
            Some(s) => Ok(Value::Shape(s)),
            None => Err(err(
                a.call,
                format!("`{fname}` needs at least one shape, got an empty list."),
                "List the shapes of the tool: `group([hole1, hole2, hole3])`.",
            )),
        }
    }

    /// `a ∪ b`; an error if some material does not share a face with the rest: the result
    /// has more solids than either operand, or one operand is a single solid and the result
    /// is not (every copy of a pattern must join it). `what` names the operation, `hint`
    /// says what to change.
    fn fuse_connected(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        hint: &str,
    ) -> Result<Value<K::Shape>, LangError> {
        let mark = self.warnings.borrow().len();
        let fused = self.boolean_ladder(pos, what, BooleanOp::Union, a, b, |fused| {
            self.connected_union(pos, what, a, b, fused, hint)
        })?;
        let fused = self.without_slivers(pos, what, a, b, fused, hint, mark);
        self.warn_near_coaxial(pos, what, a, b, &fused);
        Ok(Value::Shape(Rc::new(fused)))
    }

    /// A warning at `pos` when `fused` (= `a ∪ b`) has nearly coaxial circles
    /// ([`cad_kernel::coaxial::near_coaxial`]) that neither operand has, and its STEP file
    /// does not pass the round-trip check: the union is valid in memory, but its export
    /// fails. The round trip runs only when the union made such a pair, so a later union of
    /// the part neither repeats the warning nor the round trip.
    fn warn_near_coaxial(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        fused: &K::Shape,
    ) {
        let found = coaxial::near_coaxial_in(self.k, fused);
        if found.is_empty() {
            return;
        }
        let old: Vec<String> = [a, b]
            .into_iter()
            .flat_map(|s| coaxial::near_coaxial_in(self.k, s))
            .map(|p| coaxial::describe(&p))
            .collect();
        let pairs: Vec<(coaxial::NearCoaxial, String)> = found
            .into_iter()
            .map(|p| {
                let text = coaxial::describe(&p);
                (p, text)
            })
            .filter(|(_, text)| !old.contains(text))
            .collect();
        let Some((p, pair)) = pairs.first() else {
            return;
        };
        if self.step_roundtrip_passes(fused) {
            return;
        }
        let more = match pairs.len() {
            1 => String::new(),
            n => format!(" ({} more pair(s) like it)", n - 1),
        };
        let at = p.at.map(short);
        let message = format!(
            "{what} in `{}` joins nearly coaxial circles: {pair} (axis near ({}, {}, {})){more}. \
             The union is valid, but STEP export of this part fails its round-trip check: the \
             re-read faces on these circles do not close.",
            self.stmt, at[0], at[1], at[2]
        );
        self.warnings
            .borrow_mut()
            .push(err(pos, message, coaxial::NEAR_COAXIAL_FIX));
    }

    /// Whether `shape` written to a scratch STEP file re-reads as the same valid part
    /// ([`cad_kernel::step_check::step_roundtrip`]); `true` when the file cannot be written.
    fn step_roundtrip_passes(&self, shape: &K::Shape) -> bool {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cadai-coaxial-check-{}-{n}.step",
            std::process::id()
        ));
        let passes = match self.k.export_step(shape, &path) {
            Ok(()) => step_check::step_roundtrip(self.k, shape, &path).is_ok(),
            Err(_) => true,
        };
        let _ = std::fs::remove_file(&path);
        passes
    }

    /// `a + b` or `union(a, b)`: [`Self::fuse_connected`], except that a result of separate
    /// solids is a loose union (a tool) instead of an error. It is one when the operands do
    /// not touch, or when an operand is a loose union and not all its members touch the
    /// other one. The error of that union fires where one part is needed.
    fn fuse_loose(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        hint: &str,
    ) -> Result<Value<K::Shape>, LangError> {
        let origin = self.loose_error(a).or_else(|| self.loose_error(b));
        let first = match self.fuse_connected(pos, what, a, b, hint) {
            Ok(v) => return self.still_loose(v, origin),
            Err(e) => e,
        };
        // The retries found no connected result: the plain union, if it is only separate.
        let mark = self.warnings.borrow().len();
        let loose = self.k.union(a, b).ok().and_then(|fused| {
            match self.union_separation(pos, what, a, b, &fused, hint, origin.is_some()) {
                Ok(Some(e)) => Some((fused, e)),
                _ => None,
            }
        });
        let Some((fused, e)) = loose else {
            self.warnings.borrow_mut().truncate(mark);
            return Err(first);
        };
        let v = Value::Shape(Rc::new(fused));
        self.mark_loose(&v, e);
        Ok(v)
    }

    /// `fused` (= `a ∪ b`, checked), or, if it has sliver faces (narrower than
    /// [`SLIVER_WIDTH`] times the model size: two nearly equal surfaces, such as an arc a
    /// few 1e-5 off a boss axis), the first fuzzy union up to that width that has none and
    /// passes the checks of [`Self::connected_union`], with a warning that names it. The
    /// warnings from `mark` on belong to `fused`; a taken retry replaces them with its own.
    #[allow(clippy::too_many_arguments)]
    fn without_slivers(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        fused: K::Shape,
        hint: &str,
        mark: usize,
    ) -> K::Shape {
        let size = self.model_size(a, b);
        if size <= 0.0 {
            return fused;
        }
        let limit = SLIVER_WIDTH * size;
        let slivers = |s: &K::Shape| -> Vec<SubShape> {
            let Ok(faces) = self.k.faces(s) else {
                return Vec::new();
            };
            faces
                .into_iter()
                .filter(|f| {
                    let diag = (0..3)
                        .map(|i| (f.bbox.max[i] - f.bbox.min[i]).powi(2))
                        .sum::<f64>()
                        .sqrt();
                    diag > 0.0 && f.size < limit * diag
                })
                .collect()
        };
        let found = slivers(&fused);
        let Some(first) = found.first() else {
            return fused;
        };
        let own: Vec<LangError> = self.warnings.borrow()[mark..].to_vec();
        for &(rel, label) in FUZZY_STEPS.iter().filter(|(rel, _)| *rel <= SLIVER_WIDTH) {
            let d = rel * size;
            let r = match self
                .k
                .boolean_retry(BooleanOp::Union, a, b, BooleanRetry::Fuzzy(d))
            {
                Ok(r) => r,
                Err(e) if e.is_deadline() => break,
                Err(_) => continue,
            };
            if !slivers(&r).is_empty() {
                continue;
            }
            self.warnings.borrow_mut().truncate(mark);
            match self.connected_union(pos, what, a, b, r, hint) {
                Ok(r) => {
                    self.warnings.borrow_mut().push(err(
                        pos,
                        format!(
                            "{what} in `{}` needed a retry: the plain boolean gave {} sliver \
                             face(s) (the first: area {} at ({}, {}, {})) where two nearly equal \
                             surfaces meet; the run with fuzzy value {} ({label} of the model \
                             size {}) removed them and passed the checks.",
                            self.stmt,
                            found.len(),
                            num(first.size),
                            short(first.center[0]),
                            short(first.center[1]),
                            short(first.center[2]),
                            num(d),
                            num(size)
                        ),
                        format!(
                            "Faces closer than {} were treated as one, so the result may \
                             differ from the exact shapes by up to that distance. To get the \
                             exact union, give the surfaces that should coincide the same \
                             centre and radius (compute tangent points at full precision).",
                            num(d)
                        ),
                    ));
                    return r;
                }
                Err(_) => {
                    let mut w = self.warnings.borrow_mut();
                    w.truncate(mark);
                    w.extend(own.iter().cloned());
                }
            }
        }
        fused
    }

    /// `fused` = `a ∪ b` if it passes the checks of [`Self::fuse_connected`].
    fn connected_union(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        fused: K::Shape,
        hint: &str,
    ) -> Result<K::Shape, LangError> {
        match self.union_separation(pos, what, a, b, &fused, hint, false)? {
            None => Ok(fused),
            Some(e) => Err(e),
        }
    }

    /// The checks of [`Self::connected_union`] on `fused` = `a ∪ b`: `Ok(None)` if it passes
    /// them, `Ok(Some(e))` if it is a valid union of separate solids, with the error `e` that
    /// says so. `loose_operand`: an operand is a loose union, so a single solid joined with
    /// it where not all its members touch is such a union too, not an error at once.
    #[allow(clippy::too_many_arguments)]
    fn union_separation(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        fused: &K::Shape,
        hint: &str,
        loose_operand: bool,
    ) -> Result<Option<LangError>, LangError> {
        let k = self.k;
        let solids = |s: &K::Shape| {
            k.metrics(s)
                .map(|m| m.solids)
                .map_err(|e| kernel_err(pos, what, e))
        };
        let (na, nb, n) = (solids(a)?, solids(b)?, solids(fused)?);
        // A single solid joined with a tool of several solids (a pattern) must stay one
        // solid: every copy has to touch it.
        let partly = n <= na.max(nb) && na.min(nb) == 1 && n > 1;
        if partly && loose_operand {
            self.check_union(pos, what, a, b, fused, true)?;
            return Ok(Some(err(
                pos,
                format!(
                    "{what} in `{}` gives {n} separate solids: one operand is a union of {} \
                     separate solids, and not all of them share a face with the other operand. \
                     One part must be one connected solid.",
                    self.stmt,
                    na.max(nb)
                ),
                "Join the union to a part only where every member touches it: move the \
                 members that do not touch, or add them to the part one by one.",
            )));
        }
        if partly {
            return Err(err(
                pos,
                format!(
                    "{what} in `{}` gives {n} separate solids: one operand has {} solids (a \
                     pattern or a group), and not all of its copies (members) share a face \
                     with the single solid. One part must be one connected solid.",
                    self.stmt,
                    na.max(nb)
                ),
                "Add a pattern or a group to a part only where every member touches it. To \
                 make a bigger tool, build the finished single feature first, then pattern it: \
                 `(bolt + head).pattern_circular(6)`.",
            ));
        }
        self.check_union(pos, what, a, b, fused, true)?;
        if n > na.max(nb) {
            return Ok(Some(err(
                pos,
                format!(
                    "{what} in `{}` gives {n} separate solids: the new material does not touch \
                     the part, or touches it only along an edge or at a point. One part must be \
                     one connected solid.",
                    self.stmt
                ),
                hint,
            )));
        }
        Ok(None)
    }

    /// `op` of `a` and `b`, passed to `accept`, which checks the result. If the plain run
    /// fails or `accept` rejects its result, the retries run in order: fuzzy values of
    /// [`FUZZY_STEPS`] times the model size, glue mode, split seams. The first retry that
    /// `accept` takes wins, with a warning that names it; if none does, the error of the
    /// plain run is returned, except when the plain run gave no shape and `accept` rejected
    /// a retry shape: then the first such rejection, with the plain failure appended.
    /// Warnings of rejected runs are dropped.
    ///
    /// When the kernel returned a plain shape whose volume the checks did not call wrong
    /// (e.g. `accept` refused it as split into pieces), a retry shape must have the same
    /// volume: within the fuzzy value times the operands' surface area for a fuzzy retry,
    /// 1e-6 relative for glue mode and split seams. Glue mode on operands that really
    /// intersect can return a valid but unrelated shape (the whole first operand).
    fn boolean_ladder<T>(
        &self,
        pos: Pos,
        what: &str,
        op: BooleanOp,
        a: &K::Shape,
        b: &K::Shape,
        accept: impl Fn(K::Shape) -> Result<T, LangError>,
    ) -> Result<T, LangError> {
        let k = self.k;
        let mark = self.warnings.borrow().len();
        let plain = match op {
            BooleanOp::Union => k.union(a, b),
            BooleanOp::Difference => k.difference(a, b),
            BooleanOp::Intersection => k.intersection(a, b),
        };
        // The face of the plain result that could not be triangulated, if that refused it.
        let mut unmeshable: Option<String> = None;
        // Volume of the plain shape, when a retry must agree with it.
        let mut reference: Option<f64> = None;
        // Whether the plain run gave a result with no solid.
        let mut plain_empty = false;
        let (first, plain_failed) = match plain {
            Ok(r) => {
                let volume = k.volume(&r).ok();
                match accept(r) {
                    Ok(v) => return Ok(v),
                    Err(e) => {
                        // The volume checks (`check_union`, `check_cut`,
                        // `check_intersection`) give `BOOLEAN_FAULT_HINT`: a plain shape
                        // they call wrong is no reference.
                        if e.hint != BOOLEAN_FAULT_HINT {
                            reference = volume.filter(|v| v.is_finite());
                        }
                        (e, false)
                    }
                }
            }
            // A spent time window stops every retry at once.
            Err(e) if e.is_deadline() => return Err(kernel_err(pos, what, e)),
            Err(e) if e.is_unmeshable() => {
                let face = unmeshable_face(&e.message);
                let error = err(
                    pos,
                    format!(
                        "{what} in `{}` gives a solid with a face that cannot be triangulated: \
                         {face}. Such a solid has no STL, 3MF or PNG and can be broken in STEP; \
                         the retries (fuzzy values up to 1e-4 of the model size, glue mode, \
                         split seams) gave no solid whose faces all triangulate.",
                        self.stmt
                    ),
                    "Faces of the two operands that nearly coincide cause this, e.g. an arc \
                     that follows a cylinder only to 1e-6 because its points were rounded. Make \
                     such faces coincide exactly (the same centre and radius, points computed at \
                     full precision) or move them clearly apart (0.01 or more), or build the \
                     part in another order.",
                );
                unmeshable = Some(face);
                (error, true)
            }
            Err(e) => {
                plain_empty = e.is_empty_result();
                (kernel_err(pos, what, e), true)
            }
        };
        let reason = match &unmeshable {
            Some(face) => {
                format!("a face of the plain result could not be triangulated ({face})")
            }
            None => "the plain boolean failed or gave a wrong result".to_string(),
        };
        // When the plain run gave no shape, the first retry shape that a check rejected
        // says more about the operands than the kernel failure.
        let mut rejected: Option<LangError> = None;
        self.warnings.borrow_mut().truncate(mark);
        let size = self.model_size(a, b);
        let fuzzy = FUZZY_STEPS
            .iter()
            .filter(|_| size > 0.0)
            .map(|&(rel, label)| {
                let d = rel * size;
                (
                    BooleanRetry::Fuzzy(d),
                    format!(
                        "fuzzy value {} ({label} of the model size {})",
                        num(d),
                        num(size)
                    ),
                    format!(
                        "Faces closer than {} were treated as touching, so the result may \
                         differ from the exact shapes by up to that distance. If the operands \
                         must touch exactly, give the faces the same coordinates; if they must \
                         not touch, move them apart.",
                        num(d)
                    ),
                )
            });
        let exact = "The result is exact; no change is needed. If the operands were not meant \
                     to share faces, check their positions.";
        let others = [
            (
                BooleanRetry::Glue,
                "glue mode (for operands that share faces)".to_string(),
                exact.to_string(),
            ),
            (
                BooleanRetry::SplitSeams,
                "the seams of closed faces split first".to_string(),
                exact.to_string(),
            ),
        ];
        let area = || {
            let area = |s: &K::Shape| k.metrics(s).map_or(f64::NAN, |m| m.area);
            area(a) + area(b)
        };
        // The retries that ran, for the error of an empty result.
        let mut tried: Vec<BooleanRetry> = Vec::new();
        for (retry, label, hint) in fuzzy.chain(others) {
            tried.push(retry);
            let r = match k.boolean_retry(op, a, b, retry) {
                Ok(r) => r,
                Err(e) if e.is_deadline() => {
                    tried.pop();
                    break;
                }
                Err(_) => continue,
            };
            if let Some(plain_volume) = reference {
                let tol = match retry {
                    BooleanRetry::Fuzzy(d) => d * area(),
                    _ => 1e-6 * plain_volume.abs(),
                };
                // A NaN volume or area fails the comparison: the retry is not taken.
                let agrees = k.volume(&r).is_ok_and(|v| (v - plain_volume).abs() <= tol);
                if !agrees {
                    continue;
                }
            }
            match accept(r) {
                Ok(v) => {
                    self.warnings.borrow_mut().push(err(
                        pos,
                        format!(
                            "{what} in `{}` needed a retry: {reason}; the run with {label} \
                             passed the checks.",
                            self.stmt
                        ),
                        hint,
                    ));
                    return Ok(v);
                }
                Err(mut e) => {
                    self.warnings.borrow_mut().truncate(mark);
                    if plain_failed && rejected.is_none() {
                        e.message = format!(
                            "{} (This shape came from the retry with {label}; the plain \
                             boolean failed: {})",
                            e.message, first.message
                        );
                        rejected = Some(e);
                    }
                }
            }
        }
        if let Some(e) = rejected {
            return Err(e);
        }
        if plain_empty {
            return Err(self.empty_result_err(pos, what, op, a, b, &tried, size));
        }
        Err(first)
    }

    /// The error of a boolean whose plain run gave no solid and whose `tried` retries
    /// gave no accepted shape. It says why the result is empty only when the operands show
    /// it (an operand with no volume, a tool whose box contains the part's, boxes that do
    /// not overlap); otherwise it calls the empty result a kernel fault (an intersection
    /// of overlapping boxes: a touch only, or a kernel fault).
    #[allow(clippy::too_many_arguments)]
    fn empty_result_err(
        &self,
        pos: Pos,
        what: &str,
        op: BooleanOp,
        a: &K::Shape,
        b: &K::Shape,
        tried: &[BooleanRetry],
        size: f64,
    ) -> LangError {
        let empty = "the result is empty (no solid)";
        let fuzzy: Vec<&str> = FUZZY_STEPS
            .iter()
            .filter(|(rel, _)| {
                tried
                    .iter()
                    .any(|t| matches!(t, BooleanRetry::Fuzzy(d) if *d == rel * size))
            })
            .map(|&(_, label)| label)
            .collect();
        let mut names: Vec<String> = Vec::new();
        if !fuzzy.is_empty() {
            names.push(format!(
                "fuzzy values {} of the model size {}",
                fuzzy.join(", "),
                num(size)
            ));
        }
        if tried.contains(&BooleanRetry::Glue) {
            names.push("glue mode".to_string());
        }
        if tried.contains(&BooleanRetry::SplitSeams) {
            names.push("split seams".to_string());
        }
        let retries = if names.is_empty() {
            "no retry ran".to_string()
        } else {
            format!(
                "the retries ({}) gave no solid that passed the checks either",
                names.join(", ")
            )
        };
        let fault = |why: String| {
            err(
                pos,
                format!(
                    "{what} in `{}` gives no solid ({empty}), although {why}. The kernel \
                     returned an empty result: a kernel fault; {retries}.",
                    self.stmt
                ),
                BOOLEAN_FAULT_HINT,
            )
        };
        let boxes = (self.k.metrics(a).ok(), self.k.metrics(b).ok());
        match op {
            BooleanOp::Union => {
                let volume = |s: &K::Shape| self.k.volume(s).ok().filter(|v| v.is_finite());
                let operand = |s: &K::Shape, nth: &str| {
                    let name = self.name_of_shape(s);
                    let v = volume(s).map_or("unknown".to_string(), num);
                    if name == "an unnamed shape" {
                        format!("the {nth} operand (volume {v})")
                    } else {
                        format!("the {nth} operand {name} (volume {v})")
                    }
                };
                // Only a measured volume of 0 or less makes an operand empty: an operand
                // whose volume cannot be measured is not blamed.
                let hollow = |s: &K::Shape| self.k.volume(s).is_ok_and(|v| v <= 0.0);
                let (ea, eb) = (hollow(a), hollow(b));
                let (which, hint) = match (ea, eb) {
                    (false, false) => {
                        return fault(format!(
                            "both operands are solids: {} and {}",
                            operand(a, "first"),
                            operand(b, "second")
                        ))
                    }
                    (true, true) => (
                        "both operands are empty".to_string(),
                        "Check how the operands were built: a solid has a positive volume.",
                    ),
                    (true, false) => (
                        format!("{} has no volume", operand(a, "first")),
                        "Check how that operand was built: a solid has a positive volume.",
                    ),
                    (false, true) => (
                        format!("{} has no volume", operand(b, "second")),
                        "Check how that operand was built: a solid has a positive volume.",
                    ),
                };
                err(pos, format!("{what} failed: {empty}: {which}."), hint)
            }
            BooleanOp::Difference => {
                let (part, tool) = (self.bbox_text(a), self.bbox_text(b));
                let contains = match boxes {
                    (Some(ma), Some(mb)) => (0..3).all(|i| {
                        let tol = 1e-9 * (ma.bbox.max[i] - ma.bbox.min[i]).abs().max(1.0);
                        mb.bbox.min[i] <= ma.bbox.min[i] + tol
                            && mb.bbox.max[i] >= ma.bbox.max[i] - tol
                    }),
                    _ => false,
                };
                if contains {
                    return err(
                        pos,
                        format!(
                            "{what} failed: {empty}: the tool removes all of the first shape \
                             (the tool's bounding box {tool} contains the part's {part}). \
                             Check the sizes and positions."
                        ),
                        "Check the tool's sizes and `.move(...)` offsets against the part's \
                         sizes, so that material remains.",
                    );
                }
                fault(format!(
                    "the tool's bounding box ({tool}) does not contain the first operand's \
                     ({part}), so some material must remain"
                ))
            }
            BooleanOp::Intersection => {
                let (ta, tb) = (self.bbox_text(a), self.bbox_text(b));
                let overlap = match boxes {
                    (Some(ma), Some(mb)) => (0..3).all(|i| {
                        let depth =
                            ma.bbox.max[i].min(mb.bbox.max[i]) - ma.bbox.min[i].max(mb.bbox.min[i]);
                        let size =
                            (ma.bbox.max[i] - ma.bbox.min[i]).max(mb.bbox.max[i] - mb.bbox.min[i]);
                        depth > 1e-9 * size.max(1.0)
                    }),
                    _ => true,
                };
                if !overlap {
                    return err(
                        pos,
                        format!(
                            "{what} failed: {empty}: the shapes do not overlap (bounding boxes \
                             {ta} and {tb}). Compare their bounding boxes (metrics)."
                        ),
                        "Move or resize one operand so that the two share volume (check the \
                         `.move(...)` offsets).",
                    );
                }
                err(
                    pos,
                    format!(
                        "{what} in `{}` gives no solid ({empty}), although the operands' \
                         bounding boxes overlap ({ta} and {tb}). Either the shapes share no \
                         volume there (they only touch, with faces, edges or points that meet, \
                         or they miss each other inside the overlap of the boxes), or the empty \
                         result is a kernel fault; {retries}.",
                        self.stmt
                    ),
                    "If the shapes must share volume, move or resize one so that they overlap \
                     clearly (check the `.move(...)` offsets). If they already do, this is a \
                     kernel fault: move or resize one operand slightly (coincident faces and \
                     tangent contacts often cause it), or build the part in another order.",
                )
            }
        }
    }

    /// Diagonal of the common bounding box of `a` and `b`; 0 if it cannot be measured.
    fn model_size(&self, a: &K::Shape, b: &K::Shape) -> f64 {
        let (Ok(ma), Ok(mb)) = (self.k.metrics(a), self.k.metrics(b)) else {
            return 0.0;
        };
        let d2: f64 = (0..3)
            .map(|i| {
                let lo = ma.bbox.min[i].min(mb.bbox.min[i]);
                let hi = ma.bbox.max[i].max(mb.bbox.max[i]);
                (hi - lo).powi(2)
            })
            .sum();
        if d2.is_finite() {
            d2.sqrt()
        } else {
            0.0
        }
    }

    /// `part − tool`; an error if that removes nothing (`hint`) or splits the part
    /// (`split_hint`). `tool_desc` names the tool in the message.
    fn cut_some(
        &self,
        a: &Args<K::Shape>,
        part: &Rc<K::Shape>,
        tool: &K::Shape,
        tool_desc: &str,
        hint: &str,
        split_hint: &str,
    ) -> Result<Value<K::Shape>, LangError> {
        let what = format!("`{}`", a.b.names[0]);
        self.boolean_ladder(a.call, &what, BooleanOp::Difference, part, tool, |cut| {
            if self.check_cut(a.call, &what, part, tool, &cut)? {
                return Err(err(
                    a.call,
                    format!(
                        "{what} in `{}` removes nothing from {}: {tool_desc} does not overlap \
                         the part.",
                        self.stmt,
                        self.name_of(part)
                    ),
                    hint,
                ));
            }
            self.not_split(a.call, &what, part, cut, split_hint)
        })
    }

    /// `result` of a cut on `part`; an error if it has more solids than `part`, i.e. the cut
    /// split the part. `what` names the operation, `hint` says what to change.
    fn not_split(
        &self,
        pos: Pos,
        what: &str,
        part: &K::Shape,
        result: K::Shape,
        hint: &str,
    ) -> Result<Value<K::Shape>, LangError> {
        self.not_split_kept(pos, what, part, result, hint, None)
    }

    /// [`Self::not_split`] that keeps the first split result and its error in `split`.
    fn not_split_kept(
        &self,
        pos: Pos,
        what: &str,
        part: &K::Shape,
        result: K::Shape,
        hint: &str,
        split: Option<&SplitResult<K::Shape>>,
    ) -> Result<Value<K::Shape>, LangError> {
        let solids = |s: &K::Shape| {
            self.k
                .metrics(s)
                .map(|m| m.solids)
                .map_err(|e| kernel_err(pos, what, e))
        };
        let (before, after) = (solids(part)?, solids(&result)?);
        if after > before {
            let e = err(
                pos,
                format!(
                    "{what} in `{}` splits the part into {after} separate solids (or leaves \
                     pieces that touch only along an edge or at a point). One part must be one \
                     connected solid.",
                    self.stmt
                ),
                hint,
            );
            if let Some(cell) = split {
                cell.borrow_mut()
                    .get_or_insert_with(|| (Rc::new(result), e.clone()));
            }
            return Err(e);
        }
        Ok(Value::Shape(Rc::new(result)))
    }

    /// "`name`" of the variables that hold `shape`, or "an unnamed shape".
    fn name_of_shape(&self, shape: &K::Shape) -> String {
        let names: Vec<String> = self
            .env
            .iter()
            .filter(|(_, v)| matches!(v, Value::Shape(s) if std::ptr::eq(&**s, shape)))
            .map(|(n, _)| format!("`{n}`"))
            .collect();
        if names.is_empty() {
            "an unnamed shape".to_string()
        } else {
            names.join(" / ")
        }
    }

    fn volume_at(&self, pos: Pos, what: &str, s: &K::Shape) -> Result<f64, LangError> {
        self.k.volume(s).map_err(|e| kernel_err(pos, what, e))
    }

    /// Bounding box of `s` as "x 0..10, y 0..2, z 0..2", or "" if it cannot be measured.
    fn bbox_text(&self, s: &K::Shape) -> String {
        self.k.metrics(s).map_or(String::new(), |m| {
            let b = m.bbox;
            format!(
                "x {}..{}, y {}..{}, z {}..{}",
                short(b.min[0]),
                short(b.max[0]),
                short(b.min[1]),
                short(b.max[1]),
                short(b.min[2]),
                short(b.max[2])
            )
        })
    }

    /// Volume of `a ∩ b`: 0 if their boxes do not overlap with a positive depth or the
    /// intersection is empty; `None` if the kernel cannot tell.
    fn overlap_volume(&self, a: &K::Shape, b: &K::Shape) -> Option<f64> {
        let (ma, mb) = (self.k.metrics(a).ok()?, self.k.metrics(b).ok()?);
        let apart = (0..3).any(|i| {
            let depth = ma.bbox.max[i].min(mb.bbox.max[i]) - ma.bbox.min[i].max(mb.bbox.min[i]);
            let size = (ma.bbox.max[i] - ma.bbox.min[i]).max(mb.bbox.max[i] - mb.bbox.min[i]);
            depth <= 1e-9 * size.max(1.0)
        });
        if apart {
            return Some(0.0);
        }
        // Only the volume counts: the faces need not triangulate.
        match self.k.piece_boolean(BooleanOp::Intersection, a, b, None) {
            Ok(s) => self.k.volume(&s).ok(),
            Err(e) if e.is_empty_result() => Some(0.0),
            Err(_) => None,
        }
    }

    /// Error if the shape value of a statement has no volume: an empty or open result, or
    /// an inverted solid.
    fn not_empty(&self, pos: Pos, s: &K::Shape) -> Result<(), LangError> {
        let v = self.volume_at(pos, &format!("`{}`", self.stmt), s)?;
        if v > 0.0 && v.is_finite() {
            return Ok(());
        }
        Err(err(
            pos,
            format!(
                "`{}` is an empty shape: its volume is {}, so it holds no solid material. The \
                 kernel reported success, but the result is wrong.",
                self.stmt,
                num(v)
            ),
            "Change the last operation of this statement: check its sizes and positions, or \
             build the part in another order. A valid solid always has a positive volume.",
        ))
    }

    /// Checks the union `r` of `a` and `b`: an error if its volume is not V(a) + V(b) −
    /// V(a ∩ b) (the kernel lost or invented material). With `warn`, a union whose smaller
    /// operand lies inside the other is a warning: it adds nothing.
    fn check_union(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        r: &K::Shape,
        warn: bool,
    ) -> Result<(), LangError> {
        let vol = |s: &K::Shape| self.volume_at(pos, what, s);
        let (va, vb, vr) = (vol(a)?, vol(b)?, vol(r)?);
        let tol = VOLUME_TOL * (va + vb);
        let (big, small, vmax, vmin) = if va >= vb {
            (a, b, va, vb)
        } else {
            (b, a, vb, va)
        };
        let wrong = |expected: String| {
            err(
                pos,
                format!(
                    "{what} in `{}` gives a wrong solid: the kernel returned volume {}, but the \
                     union of {} (volume {}) and {} (volume {}) must have volume {expected}. \
                     The result is valid but material is lost or added.",
                    self.stmt,
                    num(vr),
                    self.name_of_shape(a),
                    num(va),
                    self.name_of_shape(b),
                    num(vb)
                ),
                BOOLEAN_FAULT_HINT,
            )
        };
        if vr > va + vb + tol {
            return Err(wrong(format!("at most {}", num(va + vb))));
        }
        if vr - vmax > VOLUME_TOL * vmin {
            return Ok(());
        }
        let Some(common) = self.overlap_volume(a, b) else {
            if vr < vmax - tol {
                return Err(wrong(format!("at least {}", num(vmax))));
            }
            return Ok(());
        };
        // Relative to the smaller operand: in a pattern or group the larger one is the sum
        // of many copies, and one lost copy must still show.
        let expected = va + vb - common;
        if (vr - expected).abs() > VOLUME_TOL * vmin + 1e-6 * vmax {
            return Err(wrong(format!("V(a) + V(b) − V(a ∩ b) = {}", num(expected))));
        }
        let unchanged = (vr - vmax).abs() <= 1e-6 * vmax.max(1.0);
        if warn && unchanged && vmin - common <= VOLUME_TOL * vmin {
            self.warnings.borrow_mut().push(err(
                pos,
                format!(
                    "{what} in `{}` adds nothing: {} lies inside {}, so the part is unchanged.",
                    self.stmt,
                    self.name_of_shape(small),
                    self.name_of_shape(big)
                ),
                format!(
                    "Delete this union if it is not needed, or move or resize {} so that it \
                     sticks out of {} (its bbox {}; the part's bbox {}).",
                    self.name_of_shape(small),
                    self.name_of_shape(big),
                    self.bbox_text(small),
                    self.bbox_text(big)
                ),
            ));
        }
        Ok(())
    }

    /// Checks the cut `r = a − b`: an error if it added material, removed more than the
    /// tool's volume, removed an amount other than V(a ∩ b) (when the intersection
    /// computes), or removed nothing although the tool overlaps `a`. `Ok(true)` if it
    /// removed nothing because the tool does not overlap `a`.
    fn check_cut(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        r: &K::Shape,
    ) -> Result<bool, LangError> {
        let vol = |s: &K::Shape| self.volume_at(pos, what, s);
        let (va, vb, vr) = (vol(a)?, vol(b)?, vol(r)?);
        let tol = VOLUME_TOL * va;
        let wrong = |why: String| {
            err(
                pos,
                format!(
                    "{what} in `{}` gives a wrong solid: {why} The result is valid but wrong.",
                    self.stmt
                ),
                BOOLEAN_FAULT_HINT,
            )
        };
        if vr > va + tol {
            return Err(wrong(format!(
                "the volume grew from {} to {}; a cut only removes material.",
                num(va),
                num(vr)
            )));
        }
        if va - vr > vb + tol {
            return Err(wrong(format!(
                "it removed volume {} from {}, more than the whole tool {} (volume {}).",
                num(va - vr),
                self.name_of_shape(a),
                self.name_of_shape(b),
                num(vb)
            )));
        }
        let removed = va - vr;
        if removed > NO_EFFECT * va.max(1.0) {
            // Relative to the tool and the overlap: a small hole in a large part must still
            // show. A cut that removed the whole tool removed its overlap (V(a ∩ b) ≤ V(b)).
            if (removed - vb).abs() <= VOLUME_TOL * vb + 1e-6 * va {
                return Ok(false);
            }
            let off = |common: f64| (removed - common).abs() > VOLUME_TOL * common + 1e-6 * va;
            // The unchecked volume costs no validity check; a mismatch is confirmed with
            // the checked intersection.
            if !self.k.common_volume(a, b).is_ok_and(off) {
                return Ok(false);
            }
            return match self.overlap_volume(a, b) {
                Some(common) if off(common) => Err(wrong(format!(
                    "it removed volume {} from {} (volume {} → {}), but the kernel's \
                     intersection of it and the tool {} has volume {}. A cut removes \
                     exactly that overlap, so the cut, the intersection or both are wrong.",
                    num(removed),
                    self.name_of_shape(a),
                    num(va),
                    num(vr),
                    self.name_of_shape(b),
                    num(common)
                ))),
                _ => Ok(false),
            };
        }
        match self.overlap_volume(a, b) {
            Some(common) if common > NO_EFFECT * va.max(1.0) => Err(wrong(format!(
                "it removed nothing from {}, although the tool {} overlaps it by volume {}.",
                self.name_of_shape(a),
                self.name_of_shape(b),
                num(common)
            ))),
            _ => Ok(true),
        }
    }

    /// Checks the intersection `r` of `a` and `b`: an error if it is larger than an operand.
    fn check_intersection(
        &self,
        pos: Pos,
        what: &str,
        a: &K::Shape,
        b: &K::Shape,
        r: &K::Shape,
    ) -> Result<(), LangError> {
        let vol = |s: &K::Shape| self.volume_at(pos, what, s);
        let (va, vb, vr) = (vol(a)?, vol(b)?, vol(r)?);
        if vr <= va.min(vb) + VOLUME_TOL * va.max(vb) {
            return Ok(());
        }
        Err(err(
            pos,
            format!(
                "{what} in `{}` gives a wrong solid: the kernel returned volume {}, more than \
                 {} (volume {}) or {} (volume {}). An intersection is never larger than an \
                 operand.",
                self.stmt,
                num(vr),
                self.name_of_shape(a),
                num(va),
                self.name_of_shape(b),
                num(vb)
            ),
            BOOLEAN_FAULT_HINT,
        ))
    }

    /// [`Self::cut_or_common`] where an operand may be a loose union. The result of a cut
    /// from it, or of its common part with another shape, stays loose while it holds several
    /// solids; as the tool of a cut it is used up. A common part is checked against the
    /// loose operand, so that its separate solids do not count as a split. A result that
    /// splits its part, when no retry joins it, is loose too, with the split error: a tool
    /// until it is output or used as a part.
    fn cut_or_common_loose(
        &self,
        pos: Pos,
        what: &str,
        cut: bool,
        a: &Rc<K::Shape>,
        b: &Rc<K::Shape>,
    ) -> Result<Value<K::Shape>, LangError> {
        let (mut a, mut b) = (a, b);
        let mut origin = self.loose_error(a);
        if !cut && origin.is_none() {
            origin = self.loose_error(b);
            if origin.is_some() {
                std::mem::swap(&mut a, &mut b);
            }
        }
        let split = SplitResult::default();
        let v = match self.cut_or_common(pos, what, cut, a, b, &split) {
            Ok(v) => v,
            Err(e) => {
                // Only the plain result's own split error: a retry's error, or another
                // check's, is no loose tool.
                let Some((s, first)) = split.into_inner() else {
                    return Err(e);
                };
                if (first.line, first.col, &first.message) != (e.line, e.col, &e.message) {
                    return Err(e);
                }
                let v = Value::Shape(s);
                self.mark_loose(&v, origin.unwrap_or(first));
                return Ok(v);
            }
        };
        self.still_loose(v, origin)
    }

    /// `a − b` (`cut`) or `a ∩ b`, written as an operator or a call (`what`), run through
    /// the retry ladder and checked. `split` keeps the first result that split `a`.
    fn cut_or_common(
        &self,
        pos: Pos,
        what: &str,
        cut: bool,
        a: &Rc<K::Shape>,
        b: &Rc<K::Shape>,
        split: &SplitResult<K::Shape>,
    ) -> Result<Value<K::Shape>, LangError> {
        if cut {
            // The faces of the tool are what the cut statement makes.
            let tool = self
                .tool_marked(b, &self.stmt)
                .map_err(|e| kernel_err(pos, what, e))?;
            return self.boolean_ladder(pos, what, BooleanOp::Difference, a, &tool, |r| {
                self.difference_result(pos, what, a, b, r, split)
            });
        }
        self.boolean_ladder(pos, what, BooleanOp::Intersection, a, b, |r| {
            self.check_intersection(pos, what, a, b, &r)?;
            self.not_split_kept(pos, what, a, r, INTERSECT_HINT, Some(split))
        })
    }

    /// `r` of a cut `a − b` written as `-` or `difference`: checked, and a warning if it
    /// removed nothing.
    fn difference_result(
        &self,
        pos: Pos,
        what: &str,
        a: &Rc<K::Shape>,
        b: &Rc<K::Shape>,
        r: K::Shape,
        split: &SplitResult<K::Shape>,
    ) -> Result<Value<K::Shape>, LangError> {
        if self.check_cut(pos, what, a, b, &r)? {
            let part = self.name_of(a);
            let tool = self.name_of(b);
            self.warnings.borrow_mut().push(err(
                pos,
                format!(
                    "{what} in `{}` removed nothing from {part}: the tool {tool} (bbox {}) does \
                     not overlap it.",
                    self.stmt,
                    self.bbox_text(b)
                ),
                format!(
                    "Move the tool onto the part (the part's bbox {}): check its `.move(...)` \
                     offsets against the sizes. Delete the cut if it is not needed.",
                    self.bbox_text(a)
                ),
            ));
        }
        self.not_split_kept(pos, what, a, r, CUT_HINT, Some(split))
    }

    /// Error if a finishing feature returned its input: same face count and volume.
    fn changed(
        &self,
        pos: Pos,
        what: &str,
        before: &K::Shape,
        after: &K::Shape,
    ) -> Result<(), LangError> {
        let m = |s: &K::Shape| self.k.metrics(s).map_err(|e| kernel_err(pos, what, e));
        let (mb, ma) = (m(before)?, m(after)?);
        let moved = |x: f64, y: f64| (x - y).abs() > NO_EFFECT * x.abs().max(1.0);
        if mb.faces != ma.faces || moved(mb.volume, ma.volume) || moved(mb.area, ma.area) {
            return Ok(());
        }
        Err(err(
            pos,
            format!(
                "{what} in `{}` returned the part unchanged (same {} faces, same volume {}, \
                 same area {}): the kernel reported success but did nothing.",
                self.stmt,
                ma.faces,
                num(ma.volume),
                num(ma.area)
            ),
            "Change the size slightly or select fewer items, then evaluate again; a kernel \
             that skips a feature silently often succeeds with other values.",
        ))
    }

    /// `sweep`, `sweep_add` and `sweep_cut`.
    fn sweep(&self, a: &Args<K::Shape>, op: Op) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let fname = a.b.names[0];
        let (base, i) = if op == Op::Sweep {
            (None, 0)
        } else {
            (Some(a.shape(0)?), 1)
        };
        let (face, pl) = self.one_region(a, i)?;
        let path = a.path3(i + 1)?;
        let (t0, _) = path3::tangents(path.start, &path.segs[0]);
        if path3::dot(t0, pl.normal).abs() < 1e-3 {
            return Err(err(
                a.arg_pos(i + 1),
                format!(
                    "the path starts along the profile plane (direction [{}], plane normal \
                     [{}]), so the swept profile has no volume.",
                    t0.map(short).join(", "),
                    pl.normal.map(short).join(", ")
                ),
                "Draw the profile on a plane perpendicular to the path start: `XY` for a path \
                 that starts along Z, `XZ` along Y, `YZ` along X, or \
                 `plane(origin=<path start>, normal=<start direction>)`.",
            ));
        }
        let what = format!("`{fname}`");
        let reach = k
            .farthest_distance(&face, path.start)
            .map_err(|e| kernel_err(a.call, &what, e))?;
        let mut from = path.start;
        for (seg, pos) in path.segs.iter().zip(&path.pos) {
            let bend = match *seg {
                PathSegment::Arc { through, to } => {
                    Some((path3::arc_radius(from, through, to), "arc"))
                }
                PathSegment::Helix { pitch, radius, .. } => {
                    Some((path3::helix_bend_radius(pitch, radius), "helix"))
                }
                PathSegment::Line(_) => None,
            };
            if let Some((r, piece)) = bend {
                if reach >= r {
                    return Err(err(
                        *pos,
                        format!(
                            "the profile reaches {} from the path start, but this {piece} \
                             bends with radius {}, so the swept solid would fold over itself \
                             on the inside of the bend.",
                            short(reach),
                            short(r)
                        ),
                        "Use a bend radius larger than the profile reach (for a tube: bend \
                         radius > outer radius), or a smaller profile. The reach is measured \
                         from the path start, so draw the profile around that point.",
                    ));
                }
            }
            from = seg.end();
        }
        let tool = k
            .sweep(&face, path.start, &path.segs)
            .and_then(|s| {
                self.note_unchecked(a.call, &s);
                k.tagged(&s, &self.stmt)
            })
            .map_err(|e| {
                err(
                    a.call,
                    format!("`{fname}` in `{}` failed: {e}", self.stmt),
                    "Draw the profile around the path start on a plane perpendicular to it, \
                     keep it smaller than every bend radius, and make the path smooth.",
                )
            })?;
        match (op, base) {
            (Op::SweepCut, Some(part)) => self.cut_some(
                a,
                &part,
                &tool,
                "the swept profile",
                "Check the profile and the path position: the swept profile must overlap \
                 the part's material.",
                "The sweep cuts the part in two: make the profile smaller or move the path so \
                 that material remains around it.",
            ),
            (_, Some(part)) => self.fuse_connected(
                a.call,
                &what,
                &part,
                &tool,
                "Start the path on the part (e.g. on a face, with the profile drawn on that \
                 face: `plane=part.face(\">Z\")`) so the swept solid shares a face with it.",
            ),
            (_, None) => Ok(Value::Shape(Rc::new(tool))),
        }
    }

    /// `loft`, `loft_add` and `loft_cut`. Before the kernel, the sections are checked: no
    /// holes, neighbours not on one plane and not crossing each other's plane, and no
    /// section that goes back past the one before (the kernel returns valid but wrong solids
    /// for these).
    fn loft(&self, a: &Args<K::Shape>, op: Op) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let fname = a.b.names[0];
        let what = format!("`{fname}`");
        let (base, i) = if op == Op::Loft {
            (None, 0)
        } else {
            (Some(a.shape(0)?), 1)
        };
        let ruled = a.bool(i + 1)?;
        let items: &[(Value<K::Shape>, Pos)] = match a.slot(i) {
            Some((Value::List(items), _)) => items,
            Some((Value::Vector(v), _)) if v.is_empty() => &[],
            Some((v, pos)) => return Err(a.type_err(i, "a list of profiles", v, *pos)),
            None => unreachable!("loft sections are required"),
        };
        let mut secs = Vec::new();
        for (v, pos) in items {
            match v {
                Value::Profile(face, pl) => secs.push((Rc::clone(face), *pl, *pos)),
                v => {
                    let mut e = a.type_err(i, "a list of profiles", v, *pos);
                    e.message = format!(
                        "every section of `{fname}` must be a profile (a closed planar face), \
                         got {}.",
                        v.type_name()
                    );
                    return Err(e);
                }
            }
        }
        if secs.len() < 2 {
            return Err(err(
                a.call,
                format!("`{fname}` needs at least two profiles, got {}.", secs.len()),
                "Give the sections in order, each on its own plane: \
                 `loft([rect(20, 20, center=true), circle(8, plane=XY.offset(25))])`.",
            ));
        }
        for (face, _, pos) in &secs {
            self.check_one_region(face, fname, *pos)?;
            let holes = k
                .profile_holes(face)
                .map_err(|e| kernel_err(*pos, &what, e))?;
            if holes > 0 {
                return Err(err(
                    *pos,
                    format!(
                        "this section of `{fname}` has {holes} hole(s); a loft through \
                         profiles with holes is not supported."
                    ),
                    "Loft the outer outlines, then cut the hole through the result: \
                     `loft([...]).pocket(circle(3, plane=...), through=true)`, or `loft_cut` \
                     a second loft through the hole outlines.",
                ));
            }
        }
        // Side of section `j` relative to the plane of section `p`: +1, −1, or 0 when it
        // touches or crosses that plane. `None` when it lies on the plane.
        let side = |j: usize, p: usize| -> Result<Option<i8>, LangError> {
            let (face, _, pos) = &secs[j];
            let pl = &secs[p].1;
            let [lo, hi] = k
                .extent(face, pl.origin, pl.normal)
                .map_err(|e| kernel_err(*pos, &what, e))?;
            let eps = 1e-6 * (hi - lo).abs().max(lo.abs()).max(hi.abs()).max(1.0);
            Ok(if lo.abs() <= eps && hi.abs() <= eps {
                None
            } else if lo > eps {
                Some(1)
            } else if hi < -eps {
                Some(-1)
            } else {
                Some(0)
            })
        };
        // Side of each section relative to the plane of the one before / after it.
        let mut before = vec![0i8; secs.len()];
        let mut after = vec![0i8; secs.len()];
        for j in 1..secs.len() {
            let pos = secs[j].2;
            let fwd = side(j, j - 1)?;
            let back = side(j - 1, j)?;
            if fwd.is_none() || back.is_none() {
                return Err(err(
                    pos,
                    format!(
                        "this section of `{fname}` lies on the same plane as the section \
                         before it, so the loft between them has no volume."
                    ),
                    "Put each section on its own plane, e.g. `plane=XY.offset(20)` for the \
                     next one along Z, or `plane=plane(origin=[x, y, z], normal=[...])`.",
                ));
            }
            let (fwd, back) = (fwd.unwrap_or(0), back.unwrap_or(0));
            if fwd == 0 || back == 0 {
                return Err(err(
                    pos,
                    format!(
                        "this section of `{fname}` and the section before it cross each \
                         other's plane, so the loft between them would cut through itself."
                    ),
                    "Place the sections one after another along the loft: each section must \
                     lie fully on one side of the plane of its neighbour (e.g. parallel \
                     planes `XY`, `XY.offset(20)`, or planes that tilt only a little).",
                ));
            }
            after[j - 1] = fwd;
            before[j] = back;
        }
        for j in 1..secs.len() - 1 {
            // The previous section lies on the `before[j]` side of plane j; the next one must
            // lie on the other side.
            if before[j] == after[j] {
                return Err(err(
                    secs[j + 1].2,
                    format!(
                        "this section of `{fname}` goes back to the same side of the previous \
                         section's plane as the one before it, so the loft would fold back \
                         over itself."
                    ),
                    "List the sections in the order the loft passes through them, e.g. by \
                     increasing height: z 0, 10, 20.",
                ));
            }
        }
        let refs: Vec<&K::Shape> = secs.iter().map(|(f, _, _)| f.as_ref()).collect();
        let tool = k
            .loft(&refs, ruled)
            .and_then(|s| {
                self.note_unchecked(a.call, &s);
                k.tagged(&s, &self.stmt)
            })
            .map_err(|e| {
                err(
                    a.call,
                    format!("`{fname}` in `{}` failed: {e}", self.stmt),
                    "Check that the sections follow each other along the loft and do not \
                     touch; try `ruled=true`, or fewer sections.",
                )
            })?;
        // Empty when the volume is tiny against the bounding box (relative, so micro-scale
        // lofts pass).
        let m = k.metrics(&tool).map_err(|e| kernel_err(a.call, &what, e))?;
        let volume = m.volume;
        let bbox_volume: f64 = (0..3).map(|d| m.bbox.max[d] - m.bbox.min[d]).product();
        if volume.is_nan() || volume <= 1e-9 * bbox_volume || volume <= 0.0 {
            return Err(err(
                a.call,
                format!(
                    "`{fname}` in `{}` gave a solid with volume {}; the sections do not \
                     enclose material.",
                    self.stmt,
                    short(volume)
                ),
                "Place the sections one after another on separate planes, in order.",
            ));
        }
        match (op, base) {
            (Op::LoftCut, Some(part)) => self.cut_some(
                a,
                &part,
                &tool,
                "the loft",
                "Check the section positions: the loft must overlap the part's material.",
                "The loft cuts the part in two: make the sections smaller or move them so \
                 that material remains around the loft.",
            ),
            (_, Some(part)) => self.fuse_connected(
                a.call,
                &what,
                &part,
                &tool,
                "Start the loft on the part: draw the first section on a face of it (e.g. \
                 `plane=part.face(\">Z\")`) so the loft shares a face with the part.",
            ),
            (_, None) => Ok(Value::Shape(Rc::new(tool))),
        }
    }

    /// `spline(points, tangents=)`: a polyline item; `path` joins it to the previous point.
    fn spline(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let fname = a.b.names[0];
        let items: Vec<(&Value<K::Shape>, Pos)> = match a.slot(0) {
            Some((Value::List(items), _)) => items.iter().map(|(v, p)| (v, *p)).collect(),
            Some((Value::Vector(v), _)) if v.is_empty() => Vec::new(),
            Some((v, pos)) => vec![(v, *pos)],
            None => unreachable!("spline points are required"),
        };
        if items.is_empty() {
            return Err(err(
                a.call,
                format!("`{fname}` needs at least one point, got none."),
                "Give the points the curve passes through; the last one is its end: \
                 `polyline([[0, 0], [20, 0], spline([[25, 8], [0, 12]]), [0, 0]])`.",
            ));
        }
        let points = items
            .into_iter()
            .map(|(v, pos)| Ok((a.point(0, v, pos)?, pos)))
            .collect::<Result<Vec<_>, LangError>>()?;
        const TANGENT_HINT: &str = "Give the start and the end direction as two 2D vectors: \
                                    `spline([[25, 8], [0, 12]], tangents=[[1, 0], [-1, 0]])`.";
        let tangents = match a.slot(1) {
            None => None,
            Some((Value::List(items), _)) if items.len() == 2 => {
                let mut t = [[0.0; 2]; 2];
                for (k, (v, pos)) in items.iter().enumerate() {
                    t[k] = a.point(1, v, *pos)?;
                    if t[k][0].hypot(t[k][1]) <= 1e-12 {
                        return Err(err(
                            *pos,
                            format!(
                                "the {} tangent of `{fname}` is [{}, {}], which has zero length \
                                 and no direction.",
                                if k == 0 { "start" } else { "end" },
                                t[k][0],
                                t[k][1]
                            ),
                            TANGENT_HINT,
                        ));
                    }
                }
                Some(t)
            }
            Some((v, pos)) => {
                let got = match v {
                    Value::List(items) => format!("{} items", items.len()),
                    Value::Vector(c) => format!("a vector of {} numbers", c.len()),
                    v => v.type_name().to_string(),
                };
                return Err(err(
                    *pos,
                    format!(
                        "`tangents` of `{fname}` must be two directions [start, end], got \
                         {got}."
                    ),
                    TANGENT_HINT,
                ));
            }
        };
        Ok(Value::Spline(Rc::new(SplineItem { points, tangents })))
    }

    /// The parts of the profile `face` for a hull on `plane`: a full disk for a full circle,
    /// else the end points of the edges and the arcs. An edge that is neither a line nor an arc
    /// is an error at `pos`.
    fn hull_items(
        &self,
        face: &K::Shape,
        plane: &Plane,
        fname: &str,
        pos: Pos,
    ) -> Result<Vec<hull::Item>, LangError> {
        use cad_kernel::GeomKind;
        let what = format!("`{fname}`");
        let edges = self.k.edges(face).map_err(|e| kernel_err(pos, &what, e))?;
        let mut parts = Vec::new();
        for (k, e) in edges.iter().enumerate() {
            let circle = match (e.kind, e.radius, e.origin) {
                (GeomKind::Line, ..) => None,
                (GeomKind::Circle, Some(r), Some(c)) => Some((plane_local(plane, c), r)),
                (kind, ..) => {
                    return Err(err(
                        pos,
                        format!(
                            "an item of `{fname}` is a profile with an edge of type {}; \
                             `{fname}` takes points and profiles whose edges are lines and \
                             circular arcs.",
                            kind.name()
                        ),
                        "Use `rect`, `polygon`, `circle`, `slot`, `regular_polygon` or a \
                         `polyline` of lines and arcs, or put a few circles or points on the \
                         curve instead. Combine other shapes with the hull afterwards: \
                         `hull([...]) + ellipse(...)`.",
                    ))
                }
            };
            if let Some((c, r)) = circle {
                if (e.size - TAU * r).abs() <= 1e-6 * r.max(1.0) {
                    parts.push(hull::Item::disk(c, r));
                    continue;
                }
            }
            let ends = self
                .k
                .edge_ends(face, k)
                .map_err(|e| kernel_err(pos, &what, e))?;
            let [p, q] = [0, 1].map(|i| plane_local(plane, ends[i].point));
            if let Some((c, r)) = circle {
                let t = ends[0].tangent;
                let ahead = plane_local(plane, [0, 1, 2].map(|i| ends[0].point[i] + t[i]));
                let tangent = [ahead[0] - p[0], ahead[1] - p[1]];
                parts.push(hull::Item::arc(c, r, p, tangent, q));
            }
            parts.push(hull::Item::point(p));
            parts.push(hull::Item::point(q));
        }
        Ok(parts)
    }

    /// `hull(items, radius=, plane=)`: the convex hull profile of profiles and 2D points.
    fn hull(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let fname = a.b.names[0];
        const ITEM_HINT: &str = "Give profiles of lines and arcs and points `[x, y]`, e.g. \
                                 `hull([circle(20), circle(8, at=[80, 0])])` or \
                                 `hull([rect(10, 30), circle(8, at=[80, 0])])`.";
        let items: Vec<(Value<K::Shape>, Pos)> = match a.slot(0) {
            Some((Value::List(items), _)) => items.clone(),
            Some((Value::Vector(v), _)) if v.is_empty() => Vec::new(),
            Some((v, pos)) => {
                return Err(a.type_err(0, "a list of profiles and 2D points", v, *pos));
            }
            None => unreachable!("hull items are required"),
        };
        if items.len() < 2 {
            return Err(err(
                a.call,
                format!(
                    "`{fname}` needs at least two items (profiles or points), got {}.",
                    items.len()
                ),
                ITEM_HINT,
            ));
        }
        // The hull plane: `plane=`, else the plane of the first profile, else XY.
        let radius_at = a.slot(1).map_or(a.call, |s| s.1);
        let radius = a.opt_num(1)?;
        if let Some(r) = radius.filter(|r| !(r.is_finite() && *r > 0.0)) {
            return Err(err(
                radius_at,
                format!("`{fname}` radius = {r} is not valid; it must be a positive number."),
                "Give the radius of the concave side arcs, e.g. `hull([circle(10), circle(20, \
                 at=[70, 0])], radius=80)`, or drop `radius=` for tangent lines.",
            ));
        }
        let given = match a.slot(2) {
            Some(_) => Some((a.plane(2)?, "the plane given with `plane=`")),
            None => None,
        };
        let mut base = given.or_else(|| {
            items.iter().find_map(|(v, _)| match v {
                Value::Profile(_, pl) => Some((*pl, "the plane of the first profile")),
                _ => None,
            })
        });
        let mut parts_of_hull = Vec::new();
        for (v, pos) in &items {
            match v {
                Value::Profile(face, pl) => {
                    self.check_one_region(face, fname, *pos)?;
                    let (bp, from) = *base.get_or_insert((*pl, "the plane of the first profile"));
                    // With `plane=`, a profile drawn on the default plane XY is in the
                    // coordinates of the given plane, as points are.
                    let drawn_on = if given.is_some() && same_plane(pl, &PLANE_XY) {
                        PLANE_XY
                    } else {
                        bp
                    };
                    if !same_plane(&drawn_on, pl) {
                        return Err(err(
                            *pos,
                            format!(
                                "this profile of `{fname}` is on the plane {}, but the hull is \
                                 on {from}, {}.",
                                describe_plane(pl),
                                describe_plane(&bp)
                            ),
                            if given.is_some() {
                                "Draw the profiles without their own `plane=`: `plane=` of the \
                                 hull places items drawn on the default plane, e.g. \
                                 `hull([circle(20), circle(8, at=[80, 0])], plane=XZ)`. Or \
                                 remove the `plane=` argument of the hull (the profiles bring \
                                 their plane)."
                            } else {
                                "Draw every profile on the same plane: give each the same \
                                 `plane=`, e.g. `p = XY.offset(5)` then `hull([circle(10, \
                                 plane=p), circle(5, at=[40, 0], plane=p)])`."
                            },
                        ));
                    }
                    let parts = self.hull_items(face, &drawn_on, fname, *pos)?;
                    // The concave sides need one circle or point per item.
                    if radius.is_some() && parts.len() != 1 {
                        return Err(err(
                            *pos,
                            format!(
                                "`{fname}` with `radius=` takes circles and points only; this \
                                 item is a profile that is not a circle."
                            ),
                            "Drop `radius=` for straight tangent sides, or give a circle at \
                             each corner of the profile, e.g. `hull([circle(10), circle(20, \
                             at=[70, 0])], radius=80)`, and join the profile afterwards: \
                             `hull([...], radius=80) + rect(...)`.",
                        ));
                    }
                    parts_of_hull.extend(parts);
                }
                Value::Vector(_) => parts_of_hull.push(hull::Item::point(a.point(0, v, *pos)?)),
                v => {
                    return Err(err(
                        *pos,
                        format!(
                            "an item of `{fname}` must be a profile or a 2D point [x, y], got {}.",
                            v.type_name()
                        ),
                        ITEM_HINT,
                    ))
                }
            }
        }
        let pl = base.map_or(PLANE_XY, |(p, _)| p);
        // Only errors of `radius=` name items; there each item is one part.
        let item = |k: usize| {
            let d = &parts_of_hull[k].disk;
            if d.r > 0.0 {
                format!(
                    "item {} (circle r {} at {})",
                    k + 1,
                    short(d.r),
                    short_pt(d.center)
                )
            } else {
                format!("item {} (point {})", k + 1, short_pt(d.center))
            }
        };
        let r_text = radius.map_or(String::new(), short);
        let built = match hull::hull(&parts_of_hull, radius) {
            Ok(Hull::Circle(d)) => k.make_circle_profile(&pl, d.center, d.r),
            Ok(Hull::Path(start, segs)) => k.make_profile(&pl, start, &segs),
            Err(HullError::NoArea) => {
                return Err(err(
                    a.call,
                    format!(
                        "`{fname}` of these items has no area: the points lie on one line \
                         (or are one point)."
                    ),
                    "Add a circle with a radius or a point off the line, e.g. \
                     `hull([[0, 0], [40, 0], [0, 30]])`.",
                ))
            }
            Err(HullError::Open) => {
                return Err(err(
                    a.call,
                    format!("`{fname}` could not trace the hull boundary of these items."),
                    "Items that nearly touch or nearly line up make the tangents ambiguous; \
                     move them apart by more than 1e-6, or build the outline from profile \
                     booleans (`+`, `-`).",
                ))
            }
            Err(HullError::TooSmall { a: i, b: j, min }) => {
                return Err(err(
                    radius_at,
                    format!(
                        "`{fname}` radius {r_text} is too small for the side between {} and \
                         {}: no arc of that radius touches both. The radius must be above {}.",
                        item(i),
                        item(j),
                        short(min)
                    ),
                    "Raise `radius=` above that value (the concave arc must reach both \
                     items), or drop `radius=` for tangent lines.",
                ))
            }
            Err(HullError::CutsInto {
                item: m,
                a: i,
                b: j,
            }) => {
                return Err(err(
                    items[m].1,
                    format!(
                        "the concave arc of radius {r_text} of `{fname}` between {} and {} cuts \
                         into {}.",
                        item(i),
                        item(j),
                        item(m)
                    ),
                    "Raise `radius=` until the arc clears that item, drop `radius=` for \
                     tangent lines, or add the item afterwards with a profile boolean \
                     (`hull([...], radius=r) + circle(...)`).",
                ))
            }
            Err(HullError::Cross) => {
                return Err(err(
                    radius_at,
                    format!(
                        "the concave arcs of radius {r_text} of `{fname}` cross each other: the \
                         outline pinches through itself."
                    ),
                    "Raise `radius=` (flatter arcs stay apart), or drop `radius=` for tangent \
                     lines.",
                ))
            }
        };
        self.profile(a, pl, built)
    }

    /// Wraps a built profile face, or reports why the profile is invalid.
    fn profile(
        &self,
        a: &Args<K::Shape>,
        pl: Plane,
        built: Result<K::Shape, KernelError>,
    ) -> Result<Value<K::Shape>, LangError> {
        let fname = a.b.names[0];
        let hint = match a.b.op {
            Op::Polygon | Op::Polyline => {
                "A profile is one closed region: `polygon` and `polyline` close themselves \
                 with a straight side from the last point to the first; sides must not cross \
                 and the points must enclose an area."
            }
            _ => "Change the arguments as the message says; sizes must be positive and finite.",
        };
        built.map(|s| Value::Profile(Rc::new(s), pl)).map_err(|e| {
            err(
                a.call,
                format!("`{fname}` in `{}` failed: {e}", self.stmt),
                hint,
            )
        })
    }

    /// Parameter `i` as a profile of one region, for operations that cannot take several.
    fn one_region(&self, a: &Args<K::Shape>, i: usize) -> Result<(Rc<K::Shape>, Plane), LangError> {
        let (face, pl) = a.profile(i)?;
        self.check_one_region(&face, a.b.names[0], a.call)?;
        Ok((face, pl))
    }

    /// An error at `pos` when `profile` has several separate regions (one face each).
    fn check_one_region(&self, profile: &K::Shape, fname: &str, pos: Pos) -> Result<(), LangError> {
        let n = self
            .k
            .faces(profile)
            .map_err(|e| kernel_err(pos, &format!("`{fname}`"), e))?
            .len();
        if n <= 1 {
            return Ok(());
        }
        Err(err(
            pos,
            format!(
                "`{fname}` takes a profile of one region; this profile has {n} separate regions \
                 (its `+` joins profiles that do not touch, or a `-` or `&` split it)."
            ),
            format!(
                "Split the profile and use `{fname}` on each region: draw each region as its \
                 own profile, or apply `{fname}` before the `+`, `-` or `&` that gives several \
                 regions. If the regions must be one, move or resize the profiles so that they \
                 overlap. `extrude`, `pad` and `pocket` take several regions."
            ),
        ))
    }

    /// `rib(part, points, thickness, plane, draft, direction)`: grow-and-trim. The growth
    /// body runs from the open path along the growth direction past the part; minus the
    /// part, the pieces that hold the path are the rib. Without `direction` the rib grows
    /// perpendicular to the chord start → end, first to the side where the part reaches
    /// farther; a side whose piece reaches past the part (it misses the part or leaks around
    /// it) is rejected.
    fn rib(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let what = "`rib`";
        let part = a.shape(0)?;
        let (start, segs) = a.path(1, true, k)?;
        let thickness = a.num(2)?;
        let pl = a.plane(3)?;
        let draft = a.num(4)?;
        let dir = match a.slot(5) {
            Some(_) => Some(a.vec2(5)?),
            None => None,
        };
        let Some(end) = segs.last().map(Segment::end) else {
            return Err(err(
                a.arg_pos(1),
                "the `rib` path has one point; a rib needs an open path of at least 2 points.",
                "Give the rib's free edge as points on the plane: `[[0, 25], [100, 25]]`.",
            ));
        };
        if (end[0] - start[0]).hypot(end[1] - start[1]) <= 1e-7 {
            return Err(err(
                a.arg_pos(1),
                "the `rib` path is closed: it ends at its first point. A rib takes an open \
                 path, its free edge; the material grows from it to the part.",
                "Give only the free edge of the rib, e.g. `[[0, 25], [100, 25]]` above a \
                 plate; leave out the sides that lie on the part.",
            ));
        }
        if !(thickness.is_finite() && thickness > 0.0) {
            return Err(err(
                a.arg_pos(2),
                format!(
                    "`rib` thickness = {} is not valid; it must be > 0.",
                    short(thickness)
                ),
                "Give the rib width across the plane, e.g. `rib(part, [[0, 25], [100, 25]], 6, \
                 plane=XZ)`.",
            ));
        }
        if !(0.0..45.0).contains(&draft) {
            return Err(err(
                a.arg_pos(4),
                format!(
                    "`rib` draft = {} is not valid; it must be 0 <= draft < 45 (degrees per \
                     side).",
                    short(draft)
                ),
                "Give the draft angle of each rib side in degrees, e.g. `draft=4`; 0 for \
                 straight sides.",
            ));
        }
        let ext = |s: &K::Shape, origin: [f64; 3], d: [f64; 3]| {
            k.extent(s, origin, d)
                .map_err(|e| kernel_err(a.call, what, e))
        };
        let [lo, hi] = ext(&part, pl.origin, pl.normal)?;
        let size = (hi - lo).abs().max(1.0);
        if !(lo < -1e-7 * size && hi > 1e-7 * size) {
            return Err(err(
                a.arg_pos(3),
                format!(
                    "the `rib` plane {} does not cut the part: the part lies {} to {} from it \
                     along the plane normal, all on one side. The rib lies in its plane, so \
                     the plane must pass through the part.",
                    describe_plane(&pl),
                    short(lo),
                    short(hi)
                ),
                "Use a plane through the part's material, e.g. `plane=XZ` for a part centred \
                 on y = 0, or `XZ.offset(<y>)`.",
            ));
        }
        let y_dir = cross3(pl.normal, pl.x_dir);
        let global =
            |u: [f64; 2]| add3(pl.origin, add3(scale3(pl.x_dir, u[0]), scale3(y_dir, u[1])));
        // Points along the path in order (every named point, arcs and splines sampled
        // densely), and points inside its pieces.
        let mut named = vec![start];
        let mut inner = Vec::new();
        let mut from = start;
        for s in &segs {
            match s {
                Segment::Line(to) => inner.push([(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0]),
                Segment::Arc { through, to } => {
                    named.extend(arc_samples(from, *through, *to, 64));
                    inner.push(*through);
                }
                Segment::Spline { through, .. } => {
                    named.extend(
                        k.spline_samples(from, s, 128)
                            .map_err(|e| kernel_err(a.call, what, e))?,
                    );
                    inner.extend(through.iter().copied());
                }
            }
            named.push(s.end());
            from = s.end();
        }
        if inner.is_empty() {
            inner = named.clone();
        }
        let p0 = global(start);
        let sides: Vec<[f64; 2]> = match dir {
            Some(d) => {
                let len = d[0].hypot(d[1]);
                if !(len.is_finite() && len > 1e-12) {
                    return Err(err(
                        a.arg_pos(5),
                        "the `rib` direction has zero length, so it gives no growth direction.",
                        "Give the growth direction in plane coordinates, e.g. `direction=[0, \
                         -1]` to grow down the plane's local y axis.",
                    ));
                }
                vec![[d[0] / len, d[1] / len]]
            }
            None => {
                let (cx, cy) = (end[0] - start[0], end[1] - start[1]);
                let len = cx.hypot(cy);
                let m = [-cy / len, cx / len];
                let mut reach = Vec::new();
                for m in [m, [-m[0], -m[1]]] {
                    let m3 = add3(scale3(pl.x_dir, m[0]), scale3(y_dir, m[1]));
                    let [_, far] = ext(&part, p0, m3)?;
                    let path_far = named
                        .iter()
                        .map(|p| dot3(sub3(global(*p), p0), m3))
                        .fold(f64::MIN, f64::max);
                    reach.push((far - path_far, m));
                }
                reach.sort_by(|x, y| y.0.total_cmp(&x.0));
                reach.into_iter().map(|(_, m)| m).collect()
            }
        };
        let mut failure = None;
        for m in sides {
            // The path must run across the growth direction without turning back.
            let across: Vec<f64> = named.iter().map(|p| p[1] * m[0] - p[0] * m[1]).collect();
            let rising = across.windows(2).all(|w| w[1] > w[0]);
            let falling = across.windows(2).all(|w| w[1] < w[0]);
            if !(rising || falling) {
                return Err(err(
                    a.arg_pos(1),
                    format!(
                        "the `rib` path turns back across the growth direction [{}, {}]: the \
                         rib grows from every path point along that direction, so a path \
                         that turns back would overlap itself.",
                        short(m[0]),
                        short(m[1])
                    ),
                    "Give a path that runs across the direction the rib grows, or set \
                     `direction=[u, v]` (plane coordinates) toward the part.",
                ));
            }
            let m3 = add3(scale3(pl.x_dir, m[0]), scale3(y_dir, m[1]));
            let [_, far] = ext(&part, p0, m3)?;
            let near = named
                .iter()
                .map(|p| dot3(sub3(global(*p), p0), m3))
                .fold(f64::MAX, f64::min);
            if far <= near {
                failure.get_or_insert("the part lies on the other side of the path");
                continue;
            }
            let depth = far - near + 0.1 * (far - near) + 1.0;
            let body = k
                .rib_body(&pl, start, &segs, m, depth, thickness, draft)
                .map_err(|e| kernel_err(a.call, what, e))?;
            let rest =
                self.boolean_ladder(a.call, what, BooleanOp::Difference, &body, &part, Ok)?;
            let mut kept = Vec::new();
            for piece in k.solids(&rest).map_err(|e| kernel_err(a.call, what, e))? {
                let mut touches = false;
                for p in &inner {
                    let v = k
                        .make_vertex(global(*p))
                        .map_err(|e| kernel_err(a.call, what, e))?;
                    let d = k
                        .min_distance(
                            &piece,
                            cad_kernel::DistPart::Whole,
                            &v,
                            cad_kernel::DistPart::Whole,
                        )
                        .map_err(|e| kernel_err(a.call, what, e))?;
                    if d <= 1e-6 * size {
                        touches = true;
                        break;
                    }
                }
                if touches {
                    kept.push(piece);
                }
            }
            if kept.is_empty() {
                failure.get_or_insert("the path lies inside the part");
                continue;
            }
            let refs: Vec<&K::Shape> = kept.iter().collect();
            let tool = if refs.len() == 1 {
                kept.pop().unwrap()
            } else {
                k.union_all(&refs)
                    .map_err(|e| kernel_err(a.call, what, e))?
            };
            let [_, tool_far] = ext(&tool, p0, m3)?;
            if tool_far > far + 1e-6 * (1.0 + depth) {
                failure = Some(
                    "on each side the material grows past the part: the region misses the \
                     part, runs past the part's ends, or the rib (thickness plus draft) is \
                     wider than the part across the plane",
                );
                continue;
            }
            let tool = k
                .tagged(&tool, &self.stmt)
                .map_err(|e| kernel_err(a.call, what, e))?;
            return self.fuse_connected(
                a.call,
                what,
                &part,
                &tool,
                "Draw the rib path so that the region between it and the part is closed by \
                 the part's faces.",
            );
        }
        Err(err(
            a.call,
            format!(
                "the `rib` region is not closed by the part: {}. The rib fills the plane \
                 region between its open path and the part, so the part must meet it along \
                 the whole path.",
                failure.unwrap_or("no side works")
            ),
            "Put the path next to the part with its ends over the part (e.g. 20 above a \
             plate's top face, ends at the plate's ends), keep the rib narrower than the part \
             across the plane, or set `direction=[u, v]` (plane coordinates) toward the part.",
        ))
    }

    /// Solid of `face` swept from `span.0` to `span.1` along the plane normal, tagged with
    /// the statement name.
    fn prism(
        &self,
        a: &Args<K::Shape>,
        face: &K::Shape,
        pl: &Plane,
        span: (f64, f64),
    ) -> Result<K::Shape, LangError> {
        let k = self.k;
        let n = pl.normal;
        let built = (|| {
            let moved;
            let start = if span.0 == 0.0 {
                face
            } else {
                moved = k.translate(face, n.map(|c| c * span.0))?;
                &moved
            };
            let solid = k.extrude(start, n.map(|c| c * (span.1 - span.0)))?;
            k.tagged(&solid, &self.stmt)
        })();
        built.map_err(|e| kernel_err(a.call, &format!("`{}`", a.b.names[0]), e))
    }
}

/// The hint of a `full_round` whose kernel steps fail.
const FULL_ROUND_FAILED: &str = "Round the face before fillets and other features next to it, \
                                 or build the rib with its round directly (e.g. extrude a \
                                 profile with an arc); for a slot end, cut the slot with round \
                                 ends (e.g. a `slot` profile).";

/// What `full_round` needs, for its error messages.
const FULL_ROUND_NEEDS: &str = "`full_round` needs a planar face between two side faces that \
     are parallel planes facing away from each other (the top of a rib or wall), each \
     perpendicular to the face, or planes drafted by the same angle (at most 10°) about the \
     face, with the face at least as long as its width; or a slot or window end: a face \
     between two parallel planes facing each other, each perpendicular to the face; or the \
     radial end of a tube wall: a face between two coaxial cylinders in a plane through \
     their axis";

/// The largest side draft (degrees) that `full_round` takes. Moulding drafts are 0.5–10°;
/// a steeper section is a wedge, not a drafted rib.
const FULL_ROUND_MAX_DRAFT: f64 = 10.0;

/// A planar face of a part: its outward unit normal and plane offset `normal · p`.
#[derive(Clone, Copy)]
struct FlatFace {
    normal: [f64; 3],
    offset: f64,
}

/// The two side faces of a `full_round` face.
struct SidePair {
    /// Outward unit normal of the face.
    normal: [f64; 3],
    side: FlatFace,
    other: FlatFace,
    /// Width of the face between the side planes, measured in the face plane.
    width: f64,
    /// Unit direction across the face, in its plane, from `other` toward `side`.
    across: [f64; 3],
    /// Point in the face plane halfway between the side planes.
    middle: [f64; 3],
    /// Sine of the side draft: `side` normal · face normal (0 for parallel sides, > 0 when
    /// the rib gets wider away from the face).
    sin_draft: f64,
    /// Unit direction of the round's axis: face normal × `across`.
    t: [f64; 3],
    /// Extent of the face along `t`, measured from the face centre.
    span: [f64; 2],
    /// The face's other neighbours (its ends): the round ends on their surfaces.
    clips: Vec<EndFace>,
    /// The sides face each other (a slot or window end): the round lies in the void in
    /// front of the face and adds material; the sides are parallel (`sin_draft` = 0).
    concave: bool,
}

impl SidePair {
    /// Radius of the circle tangent to the face at its middle and to both side planes:
    /// (w/2)·cos α / (1 − sin α).
    fn radius(&self) -> f64 {
        let s = self.sin_draft;
        self.width / 2.0 * (1.0 - s * s).sqrt() / (1.0 - s)
    }

    /// Distance from the face to where the round touches the side planes (below the face
    /// for a rib, in front of it for a slot end): R·(1 − sin α).
    fn tangent_depth(&self) -> f64 {
        self.radius() * (1.0 - self.sin_draft)
    }
}

/// The side faces of a `full_round` face at the radial end of a tube wall: two coaxial
/// cylinders, the face in a plane through their axis.
struct CoaxialSides {
    /// Point on the cylinder axis, the foot of the face centre.
    origin: [f64; 3],
    /// Unit direction of the cylinder axis.
    axis: [f64; 3],
    inner: f64,
    outer: f64,
    /// Unit direction in the face plane from the axis toward the face.
    radial: [f64; 3],
    /// Unit direction from the face into the wall (minus the face normal).
    into: [f64; 3],
    /// Extent of the face along `axis`, measured from `origin`.
    span: [f64; 2],
    /// The face's other neighbours (its ends): the round ends on their planes.
    clips: Vec<FlatFace>,
}

impl CoaxialSides {
    /// Radius of the round: half the wall thickness.
    fn radius(&self) -> f64 {
        (self.outer - self.inner) / 2.0
    }

    /// A point on the round's axis: at distance inner + R from the cylinder axis and R from
    /// the face plane, inside the wall.
    fn round_axis_point(&self) -> [f64; 3] {
        let r = self.radius();
        let mid = self.inner + r;
        add3(
            self.origin,
            add3(
                scale3(self.radial, (mid * mid - r * r).sqrt()),
                scale3(self.into, r),
            ),
        )
    }
}

/// An end neighbour of a `full_round` face: the round ends on its surface.
enum EndFace {
    Plane(FlatFace),
    /// A cylinder (a boss, tube or hole wall): unit `axis`, `origin` on the axis.
    Cylinder {
        origin: [f64; 3],
        axis: [f64; 3],
        radius: f64,
    },
}

/// The face `f` as a [`FlatFace`], if it is planar.
fn flat_face(f: &cad_kernel::SubShape) -> Option<FlatFace> {
    match (f.kind, f.normal) {
        (cad_kernel::GeomKind::Plane, Some(n)) => Some(FlatFace {
            normal: n,
            offset: dot3(n, f.center),
        }),
        _ => None,
    }
}

impl<K: Kernel> Ev<'_, K> {
    /// The side faces of face `index` of `part` for `full_round` (`all` = the part's faces),
    /// or why the face cannot be rounded (`Ok(Err(why))`).
    fn round_sides(
        &self,
        part: &K::Shape,
        index: usize,
        all: &[cad_kernel::SubShape],
    ) -> Result<Result<SidePair, String>, KernelError> {
        let k = self.k;
        let face = &all[index];
        let Some(top) = flat_face(face) else {
            return Ok(Err(format!("it is a {} face", face.kind.name())));
        };
        let (n, c) = (top.normal, face.center);
        let neighbours = k.face_neighbours(part, index)?;
        let profile = k.face_profile(part, index)?;
        let flats: Vec<FlatFace> = neighbours
            .iter()
            .filter_map(|&i| flat_face(&all[i]))
            .collect();
        let degrees = |s: f64| s.clamp(-1.0, 1.0).asin().to_degrees();
        let mut best: Option<SidePair> = None;
        let mut slot: Option<SidePair> = None;
        let mut drafted_slot: Option<f64> = None;
        let mut unequal: Option<(f64, f64)> = None;
        let mut steep: Option<f64> = None;
        for (i, &p) in flats.iter().enumerate() {
            for &q in &flats[i + 1..] {
                // Parts of the side normals across the face; opposite for a rib or wall.
                let (sp, sq) = (dot3(p.normal, n), dot3(q.normal, n));
                let hp = sub3(p.normal, scale3(n, sp));
                let hq = sub3(q.normal, scale3(n, sq));
                let (lp, lq) = (dot3(hp, hp).sqrt(), dot3(hq, hq).sqrt());
                if lp < 1e-9 || lq < 1e-9 || dot3(hp, hq) / (lp * lq) > -1.0 + 1e-9 {
                    continue;
                }
                let m = scale3(hp, 1.0 / lp);
                // Where the side planes cross the face plane, along m from the face centre.
                let at_p = (p.offset - dot3(p.normal, c)) / lp;
                let at_q = (dot3(q.normal, c) - q.offset) / lq;
                // Facing away: the face lies between the side planes. Facing each other
                // (negative): a slot end, used only with sides perpendicular to the face.
                let signed = at_p - at_q;
                let concave = signed < -1e-9;
                if concave && (sp.abs() > 1e-7 || sq.abs() > 1e-7) {
                    drafted_slot = Some(degrees(sp).abs().max(degrees(sq).abs()));
                    continue;
                }
                if (sp - sq).abs() > 1e-7 {
                    unequal = Some((degrees(sp), degrees(sq)));
                    continue;
                }
                if degrees(sp).abs() > FULL_ROUND_MAX_DRAFT + 1e-9 {
                    steep = Some(degrees(sp));
                    continue;
                }
                let width = signed.abs();
                if width <= 1e-9 {
                    continue;
                }
                let t = unit3(cross3(n, m));
                let span = k.extent(&profile, c, t)?;
                if !concave && span[1] - span[0] < width * (1.0 - 1e-9) {
                    continue;
                }
                let found = if concave { &mut slot } else { &mut best };
                if found.as_ref().is_none_or(|b| width < b.width) {
                    *found = Some(SidePair {
                        normal: n,
                        side: p,
                        other: q,
                        width,
                        across: m,
                        middle: add3(c, scale3(m, (at_p + at_q) / 2.0)),
                        sin_draft: sp,
                        t,
                        span,
                        clips: Vec::new(),
                        concave,
                    });
                }
            }
        }
        let Some(mut pair) = best.or(slot) else {
            return Ok(Err(if let Some(a) = drafted_slot {
                format!(
                    "its side faces face each other (a slot or pocket end) but lean by up to \
                     {}° from the face normal; the round of a slot end needs parallel sides \
                     perpendicular to the face, so round the end before any draft, or cut the \
                     slot with parallel sides",
                    short(a.abs())
                )
            } else if let Some((a, b)) = unequal.filter(|(a, b)| (a + b).abs() < 1e-6) {
                format!(
                    "the rib leans to one side: its side faces are parallel but tilted by {}° \
                     from the face normal, so they are not symmetric about the face; stand the \
                     rib upright (sides perpendicular to the face) or draft both sides by the \
                     same angle",
                    short(a.abs().max(b.abs()))
                )
            } else if let Some((a, b)) = unequal {
                format!(
                    "its side faces are drafted by different angles ({}° and {}° about the \
                     face); the round needs both sides drafted by the same angle, so draft \
                     both sides together (one `draft` of both faces) or make them parallel",
                    short(a),
                    short(b)
                )
            } else if let Some(a) = steep {
                format!(
                    "its side faces lean by {}°, more than the {FULL_ROUND_MAX_DRAFT}° draft \
                     that the round takes (a tapered wedge, not a drafted rib)",
                    short(a.abs())
                )
            } else {
                "no two of its neighbour faces are parallel or equally drafted planes on both \
                 sides of it"
                    .into()
            }));
        };
        let (m, width) = (pair.across, pair.width);
        let across = k.extent(&profile, c, m)?;
        if across[1] - across[0] > width * (1.0 + 1e-9) + 1e-9 {
            return Ok(Err(format!(
                "it is {} wide across its side faces but they are only {} apart, so it reaches \
                 past them (it merged with a neighbouring top)",
                short(across[1] - across[0]),
                short(width)
            )));
        }
        // Farthest point of each side plane's faces from the face: below it (along −n) for a
        // rib, in front of it (along +n) for a slot end.
        let mut depth = [0.0f64; 2];
        for &g in &neighbours {
            let Some(f) = flat_face(&all[g]) else {
                let s = &all[g];
                // A cylinder end across the round's axis (a boss, tube or hole wall). Its
                // axis must stay out of the region the round replaces: a hole in the face or
                // a fillet at its end has the axis inside, and is no end of the round.
                if let (cad_kernel::GeomKind::Cylinder, Some(radius), Some(axis), Some(origin)) =
                    (s.kind, s.radius, s.axis, s.origin)
                {
                    let r = pair.radius();
                    let depth = if pair.concave { [0.0, r] } else { [-r, 0.0] };
                    let w = pair.width / 2.0;
                    let region = [
                        (pair.t, pair.span),
                        (pair.across, [-w, w]),
                        (pair.normal, depth),
                    ];
                    let crosses = line_crosses_box(sub3(origin, pair.middle), axis, &region);
                    if dot3(axis, pair.t).abs() < 1.0 - 1e-6 && !crosses {
                        pair.clips.push(EndFace::Cylinder {
                            origin,
                            axis: unit3(axis),
                            radius,
                        });
                        continue;
                    }
                }
                let one = Selection {
                    entity: Entity::Face,
                    indices: vec![g],
                    items: vec![s.clone()],
                };
                if s.kind == cad_kernel::GeomKind::Cylinder {
                    return Ok(Err(format!(
                        "its neighbour {} is a cylinder whose axis runs through the region \
                         the round replaces (a hole in the face, or a fillet or round at its \
                         end), so the round cannot end on it; make the full round first, \
                         then cut the hole or round that edge",
                        describe_items(&one, 1, false)
                    )));
                }
                return Ok(Err(format!(
                    "its neighbour {} has the surface type {}: not planar and not a cylinder \
                     across the round; the round ends only at planar faces and at cylindrical \
                     faces across it (a boss, tube or hole wall), so round the rib before the \
                     boss or other part is added (the rib then ends at a plane) and add that \
                     part after the round; if the round end is the rib's own (a slot), build \
                     the rib with flat ends",
                    describe_items(&one, 1, false),
                    s.kind.name()
                )));
            };
            let on = [pair.side, pair.other].iter().position(|s| {
                dot3(f.normal, s.normal) > 1.0 - 1e-9 && (f.offset - s.offset).abs() < 1e-7
            });
            match on {
                Some(s) => {
                    let ext = k.extent(&k.face_profile(part, g)?, c, n)?;
                    let far = if pair.concave { ext[1] } else { -ext[0] };
                    depth[s] = depth[s].max(far);
                }
                None => pair.clips.push(EndFace::Plane(f)),
            }
        }
        let r = pair.radius();
        let reach = pair.tangent_depth();
        let low = depth[0].min(depth[1]);
        if pair.concave && low < reach * (1.0 - 1e-9) {
            return Ok(Err(format!(
                "it is a slot end, but the slot's side faces reach only {} in front of it, \
                 less than the radius {} of the round (slot width {}); the slot must be at \
                 least {} long past this end",
                short(low),
                short(r),
                short(width),
                short(reach)
            )));
        }
        if low < reach * (1.0 - 1e-9) {
            return Ok(Err(format!(
                "its side faces reach only {} below it, less than {}, where the round (radius \
                 {}, width {}) meets them; the rib or wall must be at least {} high",
                short(low),
                short(reach),
                short(r),
                short(width),
                short(reach)
            )));
        }
        Ok(Ok(pair))
    }

    /// The side faces of face `index` of `part` when it is the radial end of a tube wall: a
    /// planar face whose cylinder neighbours are coaxial with exactly two radii, the face in
    /// a plane through their axis and reaching from the inner to the outer radius, and whose
    /// other neighbours are planes. `None` when the face is not such an end. (That the wall
    /// reaches past the round is checked on the built corners.)
    fn coaxial_sides(
        &self,
        part: &K::Shape,
        index: usize,
        all: &[cad_kernel::SubShape],
    ) -> Result<Option<CoaxialSides>, KernelError> {
        let k = self.k;
        let face = &all[index];
        let Some(top) = flat_face(face) else {
            return Ok(None);
        };
        let (n, c) = (top.normal, face.center);
        let scale = 1.0 + dot3(c, c).sqrt();
        let mut radii: Vec<f64> = Vec::new();
        let mut clips = Vec::new();
        let mut axis: Option<([f64; 3], [f64; 3])> = None;
        let own = k.face_edges(part, index)?;
        let kinds = k.edge_concavity(part)?;
        for g in k.face_neighbours(part, index)? {
            let s = &all[g];
            if let Some(p) = flat_face(s) {
                clips.push(p);
                continue;
            }
            let (cad_kernel::GeomKind::Cylinder, Some(r), Some(d), Some(o)) =
                (s.kind, s.radius, s.axis, s.origin)
            else {
                return Ok(None);
            };
            let d = unit3(d);
            match axis {
                None => axis = Some((o, d)),
                Some((o0, d0)) => {
                    let v = sub3(o, o0);
                    let off = sub3(v, scale3(d0, dot3(v, d0)));
                    if dot3(d, d0).abs() < 1.0 - 1e-9 || dot3(off, off).sqrt() > 1e-7 * scale {
                        return Ok(None);
                    }
                }
            }
            // The wall lies behind the face: it meets each side at a convex edge (an arc
            // slot's end meets them at concave edges, with the slot in front).
            let convex = k
                .face_edges(part, g)?
                .iter()
                .filter(|e| own.contains(e))
                .all(|&e| kinds.get(e).copied().flatten() == Some(Concavity::Convex));
            if !convex {
                return Ok(None);
            }
            radii.push(r);
        }
        let Some((o, a)) = axis else {
            return Ok(None);
        };
        radii.sort_by(f64::total_cmp);
        radii.dedup_by(|x, y| (*x - *y).abs() <= 1e-7 * y.max(1.0));
        let [inner, outer] = radii[..] else {
            return Ok(None);
        };
        // The face plane holds the axis.
        if dot3(n, a).abs() > 1e-7 || (dot3(n, o) - top.offset).abs() > 1e-7 * scale {
            return Ok(None);
        }
        let origin = add3(o, scale3(a, dot3(sub3(c, o), a)));
        let to_face = sub3(c, origin);
        if dot3(to_face, to_face).sqrt() < 1e-9 {
            return Ok(None);
        }
        let radial = unit3(to_face);
        let profile = k.face_profile(part, index)?;
        let across = k.extent(&profile, origin, radial)?;
        let tol = 1e-6 * outer.max(1.0);
        if (across[0] - inner).abs() > tol || (across[1] - outer).abs() > tol {
            return Ok(None);
        }
        let into = scale3(n, -1.0);
        let span = k.extent(&profile, origin, a)?;
        Ok(Some(CoaxialSides {
            origin,
            axis: a,
            inner,
            outer,
            radial,
            into,
            span,
            clips,
        }))
    }

    /// An earlier round as the text names it: its statement, or the round inside the failing
    /// statement ("the first `fillet` in `x`"); and the part it changes ("`body`, the part
    /// `a` changes").
    fn round_names(&self, round: &Round<K::Shape>) -> (String, String) {
        let maker = if round.stmt == self.stmt {
            format!("the first `{}` in `{}`", round.fname, round.stmt)
        } else {
            format!("`{}`", round.stmt)
        };
        let input = if round.input.starts_with('`') {
            format!("{}, the part {maker} changes", round.input)
        } else {
            format!("the part {maker} changes")
        };
        (maker, input)
    }

    /// The error for tangent `contacts` (on the chains of `sharp`) where a face made by an
    /// earlier fillet or chamfer statement ends. It names that statement and the selected
    /// edges to round before it: those whose chains run into its contacts and that `fails`
    /// alone, with the selected edges they meet at a corner. When the faces that touch at
    /// those contacts are not the round's own and a later statement made one of them, the
    /// error is the one of [`Self::later_solid_contact`]. `None` when no contact is at an
    /// edge of an earlier round.
    #[allow(clippy::too_many_arguments)]
    fn contact_at_earlier_round(
        &self,
        pos: Pos,
        head: &str,
        part: &K::Shape,
        sharp: &Selection,
        found: &[TangentContact],
        fails: &dyn Fn(&[usize]) -> bool,
        fname: &str,
        size_name: &str,
        size: f64,
    ) -> Option<LangError> {
        let rounds = self.rounds.borrow();
        if rounds.is_empty() {
            return None;
        }
        let contacts: Vec<[f64; 3]> = found.iter().map(|c| c.point).collect();
        let k = self.k;
        let edges = k.edges(part).ok()?;
        let (_, ends, tol) = tangent_chain(k, part, &[]);
        let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
        let at =
            |c: &[f64; 3], i: usize| ends[i].is_some_and(|e| e.iter().any(|x| near(&x.point, c)));
        // The latest round whose edges end at a contact, and the contacts at its edges.
        let (round, points) = rounds.iter().rev().find_map(|r| {
            let points: Vec<[f64; 3]> = contacts
                .iter()
                .filter(|c| {
                    edges
                        .iter()
                        .enumerate()
                        .any(|(i, e)| e.tags.contains(&r.stmt) && at(c, i))
                })
                .copied()
                .collect();
            (!points.is_empty()).then_some((r, points))
        })?;
        let into: Vec<usize> = (0..sharp.indices.len())
            .filter(|&i| {
                chain_from(&ends, tol, &sharp.indices[i..=i])
                    .iter()
                    .any(|&j| points.iter().any(|c| at(c, j)))
            })
            .collect();
        if into.is_empty() {
            return None;
        }
        let at_round: Vec<TangentContact> = found
            .iter()
            .filter(|c| points.contains(&c.point))
            .copied()
            .collect();
        if let Some(e) =
            self.later_solid_contact(pos, head, part, sharp, round, &at_round, fname, size_name)
        {
            return Some(e);
        }
        // The edges that run into a contact and fail alone; all of them when none fails
        // alone (they fail only together).
        let mut group: Vec<usize> = if into.len() <= MAX_EDGE_PROBES {
            into.iter()
                .copied()
                .filter(|&i| fails(&sharp.indices[i..=i]))
                .collect()
        } else {
            Vec::new()
        };
        if group.is_empty() {
            group = into;
        }
        // Grow by the selected edges that meet one of them at a corner: rounded later,
        // such an edge would end on the new round.
        let corner = |i: usize, j: usize| match (ends[sharp.indices[i]], ends[sharp.indices[j]]) {
            (Some(a), Some(b)) => a.iter().any(|p| b.iter().any(|q| near(&p.point, &q.point))),
            _ => false,
        };
        let mut next = 0;
        while next < group.len() {
            let g = group[next];
            for i in 0..sharp.indices.len() {
                if !group.contains(&i) && corner(g, i) {
                    group.push(i);
                }
            }
            next += 1;
        }
        group.sort_unstable();
        let indices: Vec<usize> = group.iter().map(|&i| sharp.indices[i]).collect();
        let reached = chain_from(&ends, tol, &indices);
        let points: Vec<[f64; 3]> = points
            .into_iter()
            .filter(|c| reached.iter().any(|&j| at(c, j)))
            .collect();
        let pick = Selection {
            entity: sharp.entity,
            indices,
            items: group.iter().map(|&i| sharp.items[i].clone()).collect(),
        };
        // The earlier round as the text names it: its statement, or the round inside the
        // failing statement.
        let (maker, input) = self.round_names(round);
        let others = if group.len() < sharp.indices.len() {
            format!(
                " Keep the other {} selected edges in a statement after {maker}.",
                sharp.indices.len() - group.len()
            )
        } else {
            String::new()
        };
        let o = self.fresh_name("o");
        let edge_refs: Vec<&SubShape> = pick.indices.iter().filter_map(|&i| edges.get(i)).collect();
        // The booleans applied to the round's output on the way to `part`, when a statement
        // after the round makes some of these edges. When cadai cannot spell them (no
        // recorded boolean, an unnamed operand), the hint gives the generic order.
        let applied = if round.stmt == self.stmt || self.joined_after(round, &edge_refs).is_empty()
        {
            None
        } else {
            self.applied_after(part, &round.out)
                .filter(|ops| !ops.is_empty())
        };
        let mut earlier_fails = false;
        let order = if let Some(applied) = applied {
            let joined: Vec<String> = applied.iter().map(|(_, n)| n.clone()).collect();
            let names: Vec<String> = joined.iter().map(|t| format!("`{t}`")).collect();
            let (makes, is) = if joined.len() == 1 {
                ("makes", "is")
            } else {
                ("make", "are")
            };
            let names = names.join(", ");
            let j = self.fresh_name("j");
            let base = if round.input.starts_with('`') {
                round.input.trim_matches('`').to_string()
            } else {
                "<the part before ".to_string() + &maker + ">"
            };
            let plus: String = applied
                .iter()
                .map(|(op, t)| match op {
                    BooleanOp::Difference => format!(" - {t}"),
                    _ => format!(" + {t}"),
                })
                .collect();
            // The other parts these edges come from that a joined solid also has (a cut
            // that both `boss` and the input had): their edges next to the joined solid end
            // at the contact too. A part only the input is built from stays: every edge of
            // the input carries one of those. The parts a cut tool is built from do not
            // count: the cut marks what it makes with its own name.
            let named = round.input.trim_matches('`');
            let shared: Vec<String> = applied
                .iter()
                .filter(|(op, _)| *op == BooleanOp::Union)
                .filter_map(|(_, n)| match self.env.iter().rev().find(|(m, _)| m == n) {
                    Some((_, Value::Shape(s))) => self.shape_tags(s.as_ref()),
                    _ => None,
                })
                .flatten()
                .collect();
            let mut skip = joined.clone();
            for t in edge_refs.iter().flat_map(|e| &e.tags) {
                if *t != round.stmt
                    && *t != self.stmt
                    && t != named
                    && !skip.contains(t)
                    && shared.contains(t)
                    && self
                        .env
                        .iter()
                        .any(|(n, v)| n == t && matches!(v, Value::Shape(_)))
                {
                    skip.push(t.clone());
                }
            }
            let minus: String = skip
                .iter()
                .map(|t| format!(" - {j}.edges(created_by={t})"))
                .collect();
            let also = if skip.len() > joined.len() {
                let rest: Vec<String> = skip[joined.len()..]
                    .iter()
                    .map(|t| format!("`{t}`"))
                    .collect();
                format!(" and those of {}", rest.join(", "))
            } else {
                String::new()
            };
            let has = if round.input.starts_with('`') {
                format!("{} does not have them", round.input)
            } else {
                format!("the part {maker} changes does not have them")
            };
            let (applied_text, verb) = if applied.iter().all(|(op, _)| *op == BooleanOp::Union) {
                ("joined".to_string(), "Join")
            } else {
                let how: Vec<String> = applied
                    .iter()
                    .map(|(op, t)| match op {
                        BooleanOp::Difference => format!("`{t}` cut"),
                        _ => format!("`{t}` joined"),
                    })
                    .collect();
                (format!("applied ({})", how.join(", ")), "Apply")
            };
            // The applied statements whose tag is on these edges; the others (a cut away from
            // them) are applied after the round but make none of them.
            let makers: Vec<String> = joined
                .iter()
                .filter(|t| edge_refs.iter().any(|e| e.tags.contains(t)))
                .map(|t| format!("`{t}`"))
                .collect();
            let lead = if makers.len() == joined.len() {
                format!("{names} {makes} these edges and {is} {applied_text}")
            } else if makers.is_empty() {
                format!("{names} {is} {applied_text}")
            } else {
                let m = if makers.len() == 1 { "makes" } else { "make" };
                format!(
                    "{} {m} these edges; {names} {is} {applied_text}",
                    makers.join(", ")
                )
            };
            format!(
                "{lead} after {maker}: {has}. \
                 {verb} {names} before {maker} rounds: `{j} = {base}{plus}`; then the `{}` of \
                 {maker} on `{j}`, without the edges {names} {makes}{also} (add `{minus}` to its \
                 selection); then these edges on that result.",
                round.fname,
                minus = minus.trim_start_matches(' '),
            )
        } else if round.stmt == self.stmt {
            format!(
                "Split `{}`: apply `{fname}` to those edges on {input}, in a statement of \
                 their own (e.g. `{o} = (<those edges>).{fname}({s})`, selected with \
                 `created_by=` and range keys); then the first `{}` on `{o}`.",
                round.stmt,
                round.fname,
                s = short(size)
            )
        } else if self.earlier_order_fails(round, part, &pick.indices, size, fname) == Some(true) {
            earlier_fails = true;
            let together =
                if round.fname == fname && round.size == size && round.input.starts_with('`') {
                    format!(
                        " Select the edges of {maker} and these together in one `{fname}` on {} \
                     instead: when that fails, its error names the orders cadai tried and, when \
                     it finds one, a way out that works.",
                        round.input
                    )
                } else {
                    String::new()
                };
            format!(
                "Rounding those edges before {maker} fails too: cadai rounded them on {input}, \
                 then the edges of {maker} on that result, and that fails.{together}"
            )
        } else {
            format!(
                "Round those edges before {maker}: apply `{fname}` to them on {input} (e.g. \
                 `{o} = (<those edges>).{fname}({s})`, selected with `created_by=` and range \
                 keys), then {maker} on `{o}` instead.",
                s = short(size)
            )
        };
        let others = if earlier_fails { String::new() } else { others };
        let mut lists = Lists::default();
        lists.points("tangent contact", &points);
        lists.tagged(
            "The edges that cannot be rounded after it (they run into it, or meet those at a \
             corner)",
            &pick,
        );
        lists.edges("Selected", sharp);
        Some(lists.err(
            pos,
            format!(
                "{head}: the selected edges run into a tangent contact. There a face that \
                 {maker} made (a `{}` before this one) ends tangent to the face next to it, \
                 and a {fname} cannot end or pass there.",
                round.fname,
            ),
            "",
            format!(
                "No {size_name} helps here, and there is nothing to move by 0.001: the \
                 contact is the end of a face that {maker} made. {order}{others}"
            ),
        ))
    }

    /// The statements whose solids make some of `edges` and are joined after `round`: their
    /// tags are on no face or edge of the round's input, and their own shapes hold nothing
    /// that `round` made. Those edges do not exist on the round's input.
    fn joined_after(&self, round: &Round<K::Shape>, edges: &[&SubShape]) -> Vec<String> {
        let tags = |s: &K::Shape| self.shape_tags(s);
        let Some(before) = tags(&round.part) else {
            return Vec::new();
        };
        let mut out: Vec<String> = Vec::new();
        for t in edges.iter().flat_map(|e| &e.tags) {
            if *t == round.stmt || *t == self.stmt || before.contains(t) || out.contains(t) {
                continue;
            }
            let Some((_, Value::Shape(s))) = self.env.iter().rev().find(|(n, _)| n == t) else {
                continue;
            };
            if tags(s.as_ref()).is_some_and(|own| !own.contains(&round.stmt)) {
                out.push(t.clone());
            }
        }
        out
    }

    /// The booleans that turned `out` into `s`, from `out` up, each as its operation and the
    /// name of its other operand (`yoke_r + boss - notch` gives `+ boss`, `- notch`). `None`
    /// when no chain of recorded booleans leads from `out` to `s`, when `out` is in a cut
    /// tool, in an intersection or on both sides, or when an other operand has no name.
    fn applied_after(&self, s: &K::Shape, out: &Rc<K::Shape>) -> Option<Vec<(BooleanOp, String)>> {
        if std::ptr::eq(s, &**out) {
            return Some(Vec::new());
        }
        let Boolean { op, a, b, .. } = self.boolean_of(s)?;
        let (path, other) = match (op, self.holds(&a, out), self.holds(&b, out)) {
            (BooleanOp::Union | BooleanOp::Difference, true, false) => (a, b),
            (BooleanOp::Union, false, true) => (b, a),
            _ => return None,
        };
        let mut ops = self.applied_after(&path, out)?;
        ops.push((op, self.var_of(&other)?.to_string()));
        Some(ops)
    }

    /// The tags on the faces and edges of `s`; `None` when the kernel cannot list them.
    fn shape_tags(&self, s: &K::Shape) -> Option<Vec<String>> {
        let mut t: Vec<String> = self
            .k
            .faces(s)
            .ok()?
            .into_iter()
            .flat_map(|f| f.tags)
            .collect();
        t.extend(self.k.edges(s).ok()?.into_iter().flat_map(|e| e.tags));
        Some(t)
    }

    /// The error for tangent `contacts` at the end of a face that `round` made, where two
    /// other faces touch and a statement after `round` made one of them (a boss added after
    /// the round whose top line lies in the rounded face's plane). It names that face and a
    /// 0.001 nudge of it. `None` when a contact face is the round's own, when no face of a
    /// contact was made after the round (its statements made no face of the round's output),
    /// or when the faces are unknown.
    #[allow(clippy::too_many_arguments)]
    fn later_solid_contact(
        &self,
        pos: Pos,
        head: &str,
        part: &K::Shape,
        sharp: &Selection,
        round: &Round<K::Shape>,
        contacts: &[TangentContact],
        fname: &str,
        size_name: &str,
    ) -> Option<LangError> {
        if contacts.is_empty() {
            return None;
        }
        let k = self.k;
        let faces = k.faces(part).ok()?;
        let before: Vec<String> = k
            .faces(&round.out)
            .ok()?
            .into_iter()
            .flat_map(|f| f.tags)
            .collect();
        let later_tags = |f: &SubShape| -> Vec<String> {
            f.tags
                .iter()
                .filter(|t| !before.contains(t))
                .cloned()
                .collect()
        };
        // Per contact: the index (0 or 1) of the face a later statement made.
        let later: Vec<usize> = contacts
            .iter()
            .map(|c| {
                let f = [faces.get(c.faces[0])?, faces.get(c.faces[1])?];
                if f.iter().any(|f| f.tags.contains(&round.stmt)) {
                    return None;
                }
                (0..2).find(|&i| !later_tags(f[i]).is_empty())
            })
            .collect::<Option<_>>()?;
        let name = |f: &SubShape, tags: &[String]| {
            let kind = match f.radius {
                Some(r) => format!("{} face (radius {})", f.kind.name(), short(r)),
                None => format!("{} face", f.kind.name()),
            };
            let by: Vec<String> = tags.iter().map(|t| format!("`{t}`")).collect();
            if by.is_empty() {
                kind
            } else {
                format!("{kind} that {} made", by.join(", "))
            }
        };
        let mut touching: Vec<String> = Vec::new();
        let mut touched: Vec<String> = Vec::new();
        let mut makers: Vec<String> = Vec::new();
        for (c, &i) in contacts.iter().zip(&later) {
            let (f, g) = (&faces[c.faces[i]], &faces[c.faces[1 - i]]);
            let own = later_tags(f);
            for t in &own {
                let t = format!("`{t}`");
                if !makers.contains(&t) {
                    makers.push(t);
                }
            }
            let a = name(f, &own);
            if !touching.contains(&a) {
                touching.push(a);
            }
            let b = name(g, &g.tags);
            if !touched.contains(&b) {
                touched.push(b);
            }
        }
        let makers = makers.join(", ");
        let (maker, _) = self.round_names(round);
        // A convex cylinder on a plane: its radius 0.001 smaller takes it off too.
        let radii: Vec<f64> = contacts
            .iter()
            .zip(&later)
            .filter_map(|(c, &i)| match (c.surfaces[i], c.surfaces[1 - i]) {
                (
                    ContactSurface::Cylinder {
                        radius,
                        concave: false,
                    },
                    ContactSurface::Plane,
                ) => Some(radius),
                _ => None,
            })
            .collect();
        let one_radius = (radii.len() == contacts.len())
            .then(|| radii[0])
            .filter(|r| radii.iter().all(|q| (q - r).abs() <= 1e-9 * (1.0 + r)));
        let way = match shared_plane_normal(contacts) {
            Some(n) => {
                let radius = one_radius.map_or(String::new(), |r| {
                    format!(
                        ", or make its radius {} → {} (the radius of its circle or cylinder \
                         0.001 smaller)",
                        short(r),
                        short(r - 0.001)
                    )
                });
                format!(
                    "Move the solid that {makers} adds there (the one with the {}) off the \
                     tangency by 0.001, e.g. `{}` on that solid alone (in `a + b`, on `b`), \
                     not on the part it joins (against \
                     the shared normal; the volume changes by a negligible amount){radius}",
                    touching.join(" and the "),
                    move_off(n)
                )
            }
            None => contact_way_out(contacts, &faces),
        };
        let points: Vec<[f64; 3]> = contacts.iter().map(|c| c.point).collect();
        let mut lists = Lists::default();
        lists.points("tangent contact", &points);
        lists.edges("Selected", sharp);
        Some(lists.err(
            pos,
            format!(
                "{head}: the selected edges run into a tangent contact of a solid added after \
                 an earlier round ({maker}), and a {fname} cannot end or pass there."
            ),
            &format!(
                "There the {} touches the {} with the same normal, at the end of a face that \
                 {maker} made (a `{}` before this one).",
                touching.join(" and the "),
                touched.join(" and the "),
                round.fname,
            ),
            format!(
                "No {size_name} helps here, and the order of {maker} does not matter: {makers} \
                 touches there. {way}; then `{fname}` again."
            ),
        ))
    }

    /// The error for tangent `junctions` (on the chains of `sharp`) where a face made by an
    /// earlier fillet statement ends tangent to the face next to it (e.g. a foot round of a
    /// hub that a later cut opens). It names that statement and the order that works: the
    /// cut first, then the edges of both selections in one fillet statement. `None` when no
    /// junction is at an edge of a face an earlier fillet statement made (a face it only
    /// trimmed does not count).
    #[allow(clippy::too_many_arguments)]
    fn junction_at_earlier_round(
        &self,
        pos: Pos,
        head: &str,
        part: &K::Shape,
        sharp: &Selection,
        junctions: &[[f64; 3]],
        size_name: &str,
        size: f64,
    ) -> Option<LangError> {
        let rounds = self.rounds.borrow();
        let k = self.k;
        let edges = k.edges(part).ok()?;
        let (_, ends, tol) = tangent_chain(k, part, &[]);
        let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
        let at =
            |c: &[f64; 3], i: usize| ends[i].is_some_and(|e| e.iter().any(|x| near(&x.point, c)));
        let faces = k.faces(part).ok()?;
        let (round, points) = rounds
            .iter()
            .rev()
            .filter(|r| r.stmt != self.stmt && r.fname == "fillet")
            .find_map(|r| {
                // Only an edge of a face the round made counts: a face it merely trimmed
                // keeps its earlier tags and carries the round's tag too.
                let tagged = |i: usize| edges[i].tags.contains(&r.stmt);
                if !junctions
                    .iter()
                    .any(|c| (0..edges.len()).any(|i| tagged(i) && at(c, i)))
                {
                    return None;
                }
                let earlier: Vec<String> = k
                    .faces(&r.part)
                    .ok()?
                    .into_iter()
                    .flat_map(|f| f.tags)
                    .collect();
                let own: Vec<usize> = faces
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| {
                        f.tags.contains(&r.stmt) && !f.tags.iter().any(|t| earlier.contains(t))
                    })
                    .filter_map(|(fi, _)| k.face_edges(part, fi).ok())
                    .flatten()
                    .collect();
                let points: Vec<[f64; 3]> = junctions
                    .iter()
                    .filter(|c| own.iter().any(|&i| tagged(i) && at(c, i)))
                    .copied()
                    .collect();
                (!points.is_empty()).then_some((r, points))
            })?;
        let (maker, input) = self.round_names(round);
        let o = self.fresh_name("o");
        let radii = if (round.size - size).abs() > 1e-9 {
            format!(
                " One statement gives one radius to both: {maker} rounds with radius {}, this \
                 `fillet` with radius {}. Pick the radius the part needs.",
                short(round.size),
                short(size)
            )
        } else {
            String::new()
        };
        let mut lists = Lists::default();
        lists.points("tangent junction", &points);
        lists.edges("Selected", sharp);
        Some(lists.err(
            pos,
            format!(
                "{head}: the selected edges run into a tangent junction at the end of a face \
                 that {maker} made (an earlier `fillet`); a fillet cannot change from convex \
                 to concave there."
            ),
            "",
            format!(
                "No {size_name} helps here, and there is nothing to move by 0.001: the \
                 junction is the end of a face that {maker} made. Cut first, then round both \
                 in one statement: apply the cuts to {input}, not to the result of {maker}; \
                 then select these edges and the edges {maker} rounds on the cut part and \
                 `fillet` them together (e.g. `{o} = (<these edges> + <the edges {r} \
                 rounds, selected on the cut part>).fillet({s})`). One fillet ends both rounds \
                 on each other.{radii}",
                r = round.stmt,
                s = short(size)
            ),
        ))
    }

    /// The boolean that made `s`; `None` when no boolean made it.
    fn boolean_of(&self, s: &K::Shape) -> Option<Boolean<K::Shape>> {
        self.booleans
            .borrow()
            .iter()
            .rev()
            .find(|b| std::ptr::eq(&*b.out, s))
            .map(|b| Boolean {
                out: Rc::clone(&b.out),
                op: b.op,
                a: Rc::clone(&b.a),
                b: Rc::clone(&b.b),
                stmt: b.stmt.clone(),
            })
    }

    /// The operands of the unions in the boolean tree of `s` (the booleans that made it,
    /// down to shapes no boolean made) that a later cut cuts: unions inside the part side of
    /// a difference (`cut_after`: `s` is there), each once, added to `out`. Unions inside a
    /// cutting tool do not count.
    fn joined_before_cut(&self, s: &K::Shape, cut_after: bool, out: &mut Vec<Rc<K::Shape>>) {
        let Some(Boolean { op, a, b, .. }) = self.boolean_of(s) else {
            return;
        };
        match op {
            BooleanOp::Difference => self.joined_before_cut(&a, true, out),
            BooleanOp::Intersection => {
                self.joined_before_cut(&a, cut_after, out);
                self.joined_before_cut(&b, cut_after, out);
            }
            BooleanOp::Union => {
                for x in [&a, &b] {
                    if cut_after && !out.iter().any(|o| Rc::ptr_eq(o, x)) {
                        out.push(Rc::clone(x));
                    }
                    self.joined_before_cut(x, cut_after, out);
                }
            }
        }
    }

    /// `s` built again by its boolean tree without the operand `j`: a union with `j` gives
    /// its other operand, a cut by `j` its part, and the booleans above run again (a cut with
    /// its tool marked by its statement, as the cut did). `Ok(None)`: nothing is left (`s`
    /// is `j`). `Err`: a boolean failed, or `j` is the part of a cut or in an intersection.
    fn without_operand(
        &self,
        s: &Rc<K::Shape>,
        j: &Rc<K::Shape>,
    ) -> Result<Option<Rc<K::Shape>>, ()> {
        if Rc::ptr_eq(s, j) {
            return Ok(None);
        }
        let Some(Boolean { op, a, b, stmt, .. }) = self.boolean_of(s) else {
            return Ok(Some(Rc::clone(s)));
        };
        let (x, y) = (self.without_operand(&a, j)?, self.without_operand(&b, j)?);
        let same = |n: &Option<Rc<K::Shape>>, o: &Rc<K::Shape>| {
            n.as_ref().is_some_and(|n| Rc::ptr_eq(n, o))
        };
        if same(&x, &a) && same(&y, &b) {
            return Ok(Some(Rc::clone(s)));
        }
        let k = self.k;
        let r = match (op, x, y) {
            (BooleanOp::Union, Some(x), Some(y)) => k.union(&x, &y),
            (BooleanOp::Union, x, None) | (BooleanOp::Union, None, x) => return Ok(x),
            (BooleanOp::Difference, Some(x), None) => return Ok(Some(x)),
            (BooleanOp::Difference, Some(x), Some(y)) => self
                .tool_marked(&y, &stmt)
                .and_then(|t| k.difference(&x, &t)),
            _ => return Err(()),
        };
        r.map(|r| Some(Rc::new(r))).map_err(|_| ())
    }

    /// True when `j` is `s` or an operand in the boolean tree of `s`.
    fn holds(&self, s: &Rc<K::Shape>, j: &Rc<K::Shape>) -> bool {
        Rc::ptr_eq(s, j)
            || self
                .boolean_of(s)
                .is_some_and(|b| self.holds(&b.a, j) || self.holds(&b.b, j))
    }

    /// The tree of `s` without the operand `j` as program text (`plate - cutout`): shapes
    /// by their names, a shape without a name as `<...>`. `None` when nothing is left.
    fn spell_without(&self, s: &Rc<K::Shape>, j: &Rc<K::Shape>, top: bool) -> Option<String> {
        if Rc::ptr_eq(s, j) {
            return None;
        }
        // A name stands for its subtree only when that subtree does not hold `j`.
        if !top && !self.holds(s, j) {
            if let Some(n) = self.var_of(s) {
                return Some(n.to_string());
            }
        }
        let Some(Boolean { op, a, b, .. }) = self.boolean_of(s) else {
            return Some("<...>".to_string());
        };
        let x = self.spell_without(&a, j, false);
        let y = self.spell_without(&b, j, false).map(|t| {
            if t.contains(' ') {
                format!("({t})")
            } else {
                t
            }
        });
        match (op, x, y) {
            (BooleanOp::Union, Some(x), Some(y)) => Some(format!("{x} + {y}")),
            (BooleanOp::Union, x, None) | (BooleanOp::Union, None, x) => x,
            (BooleanOp::Difference, Some(x), None) => Some(x),
            (BooleanOp::Difference, Some(x), Some(y)) => Some(format!("{x} - {y}")),
            (BooleanOp::Intersection, Some(x), Some(y)) => Some(format!("{x} & {y}")),
            _ => None,
        }
    }

    /// The part that the fillet and chamfer statements leading to `part` started from (the
    /// statements, each on the output of the one before), and those statements in program
    /// order. `part` itself and no statement when no such statement made it.
    fn rounds_back(&self, part: &Rc<K::Shape>) -> (Rc<K::Shape>, Vec<Round<K::Shape>>) {
        let rounds = self.rounds.borrow();
        let mut base = Rc::clone(part);
        let mut chain = Vec::new();
        while let Some(r) = rounds.iter().rev().find(|r| Rc::ptr_eq(&r.out, &base)) {
            base = Rc::clone(&r.part);
            chain.push(Round {
                stmt: r.stmt.clone(),
                fname: r.fname,
                input: r.input.clone(),
                part: Rc::clone(&r.part),
                out: Rc::clone(&r.out),
                size: r.size,
                edges: r.edges.clone(),
            });
        }
        chain.reverse();
        (base, chain)
    }

    /// The operand `j` of the boolean tree of `s` as `s` holds it: cut by every cut above
    /// its union (each tool marked by its statement, as the cut did). `None` when `j` is not
    /// in the part side of the tree, lies in an intersection, or a cut fails.
    fn as_joined(&self, s: &Rc<K::Shape>, j: &Rc<K::Shape>) -> Option<Rc<K::Shape>> {
        if Rc::ptr_eq(s, j) {
            return Some(Rc::clone(j));
        }
        let Boolean { op, a, b, stmt, .. } = self.boolean_of(s)?;
        match op {
            BooleanOp::Union => {
                let (x, y) = (self.holds(&a, j), self.holds(&b, j));
                match (x, y) {
                    (true, false) => self.as_joined(&a, j),
                    (false, true) => self.as_joined(&b, j),
                    _ => None,
                }
            }
            BooleanOp::Difference if self.holds(&a, j) && !self.holds(&b, j) => {
                let inner = self.as_joined(&a, j)?;
                let k = self.k;
                self.tool_marked(&b, &stmt)
                    .and_then(|t| k.difference(&inner, &t))
                    .ok()
                    .map(Rc::new)
            }
            _ => None,
        }
    }

    /// The solids joined into `part` by a union of its boolean tree before a cut
    /// ([`Self::joined_before_cut`]) whose faces make the wall at the tangent `junctions` of
    /// `sharp`: a face there that holds no convex selected edge (the concave wall the rim
    /// runs into) carries one of their tags. A solid that holds a selected convex edge or
    /// every selected edge does not count (the part without it lacks them). The solids whose
    /// wall lies where a selected edge itself ends come first; when there are such walls but
    /// none counts, none does. A `part` made by fillet or chamfer statements counts with the
    /// tree of the part they started from ([`Self::rounds_back`]).
    fn junction_wall_solids(
        &self,
        part: &Rc<K::Shape>,
        sharp: &Selection,
        junctions: &[[f64; 3]],
    ) -> Vec<Rc<K::Shape>> {
        let (base, _) = self.rounds_back(part);
        let mut operands = Vec::new();
        self.joined_before_cut(&base, false, &mut operands);
        if operands.is_empty() {
            return operands;
        }
        let k = self.k;
        let (Ok(faces), Ok(kinds)) = (k.faces(part), k.edge_concavity(part)) else {
            return Vec::new();
        };
        let tol = |p: &[f64; 3]| 1e-4 * (1.0 + dot3(*p, *p).sqrt());
        // A junction where a selected edge itself ends (not one farther along a tangent
        // chain): the solids whose wall is there come first.
        let ends: Vec<EdgeEnd> = sharp
            .indices
            .iter()
            .filter_map(|&e| k.edge_ends(part, e).ok())
            .flatten()
            .collect();
        let at_end = |p: &[f64; 3]| {
            ends.iter()
                .any(|e| (0..3).all(|i| (e.point[i] - p[i]).abs() <= tol(p)))
        };
        let mut wall: Vec<String> = Vec::new();
        let mut first: Vec<String> = Vec::new();
        for (fi, f) in faces.iter().enumerate() {
            let near: Vec<&[f64; 3]> = junctions
                .iter()
                .filter(|p| {
                    (0..3).all(|i| f.bbox.min[i] - tol(p) <= p[i] && p[i] <= f.bbox.max[i] + tol(p))
                })
                .collect();
            if near.is_empty() {
                continue;
            }
            let Ok(own) = k.face_edges(part, fi) else {
                continue;
            };
            let convex = |e: &usize| kinds.get(*e).copied().flatten() == Some(Concavity::Convex);
            if own.iter().any(|e| sharp.indices.contains(e) && convex(e)) {
                continue;
            }
            let touches = near.iter().any(|p| {
                k.make_vertex(**p).is_ok_and(|v| {
                    use cad_kernel::DistPart;
                    k.min_distance(part, DistPart::Face(fi), &v, DistPart::Whole)
                        .is_ok_and(|d| d <= tol(p))
                })
            });
            if touches {
                wall.extend(f.tags.iter().cloned());
                if near.iter().any(|p| at_end(p)) {
                    first.extend(f.tags.iter().cloned());
                }
            }
        }
        let on = |j: &Rc<K::Shape>, tags: &[String]| {
            self.shape_tags(j)
                .is_some_and(|t| t.iter().any(|t| tags.contains(t)))
        };
        // The tags of the faces at each selected edge. The part without a solid that holds a
        // selected convex edge (a face at it carries the solid's tag), or every selected
        // edge, has no edges to round before the join.
        let at_edge: Vec<(bool, Vec<String>)> = sharp
            .indices
            .iter()
            .map(|&e| {
                let tags = faces
                    .iter()
                    .enumerate()
                    .filter(|&(fi, _)| k.face_edges(part, fi).is_ok_and(|own| own.contains(&e)))
                    .flat_map(|(_, f)| f.tags.iter().cloned())
                    .collect();
                (
                    kinds.get(e).copied().flatten() == Some(Concavity::Convex),
                    tags,
                )
            })
            .collect();
        let holds = |j: &Rc<K::Shape>| {
            at_edge.iter().any(|(convex, tags)| *convex && on(j, tags))
                || at_edge.iter().all(|(_, tags)| on(j, tags))
        };
        let (out, rest): (Vec<_>, Vec<_>) = operands
            .into_iter()
            .filter(|j| on(j, &wall) && !holds(j))
            .partition(|j| on(j, &first));
        if out.is_empty() && !first.is_empty() {
            // Every wall where a selected edge ends belongs to a solid that holds selected
            // edges; a wall farther along a tangent chain is no way out then.
            return Vec::new();
        }
        let mut out = out;
        out.extend(rest);
        out
    }

    /// The fillet of `sharp` on `part` where its edges run into tangent `junctions` at the
    /// wall of a solid that a union of the part's boolean tree joins
    /// ([`Self::junction_wall_solids`]): the selected edges that the part without that solid
    /// has are rounded there, the solid is joined, then the other selected edges (those
    /// along its wall) are rounded on that result. Earlier fillet/chamfer statements that
    /// made `part` ([`Self::rounds_back`]) are made again (a fillet by the kernel, else by
    /// the boss-ring round): first on the part without the solid where it has their edges,
    /// and if no result comes of that, all of them after the join. Only when the part
    /// without the solid, joined to it (with the earlier rounds made again), has the volume
    /// of the part as written: the order changes nothing else. The result and its note;
    /// `None` when no such solid gives one valid solid.
    fn join_later_fillet(
        &self,
        part: &Rc<K::Shape>,
        sharp: &Selection,
        size: f64,
        junctions: &[[f64; 3]],
    ) -> Option<(K::Shape, String)> {
        let walls = self.junction_wall_solids(part, sharp, junctions);
        if walls.is_empty() {
            return None;
        }
        let k = self.k;
        let (base, chain) = self.rounds_back(part);
        let (v_base, v) = (k.volume(&base).ok()?, k.volume(part).ok()?);
        let same = |s: &K::Shape, v: f64| k.volume(s).is_ok_and(|w| (w - v).abs() <= 1e-6 * v);
        // `idx` (edges of `from`) found on `on` within `slack`; `None` when one is missing.
        let found = |from: &K::Shape, idx: &[usize], on: &K::Shape, slack: f64| {
            let (edges, kinds) = (k.edges(from).ok()?, k.edge_concavity(from).ok()?);
            let (on_edges, on_kinds) = (k.edges(on).ok()?, k.edge_concavity(on).ok()?);
            idx.iter()
                .map(|&i| {
                    let kind = kinds.get(i).copied().flatten();
                    same_edge(edges.get(i)?, kind, &on_edges, &on_kinds, slack)
                })
                .collect::<Option<Vec<usize>>>()
        };
        // `idx` (edges of `from`) split into those `on` has as they are and the others.
        let split = |from: &K::Shape, idx: &[usize], on: &K::Shape| {
            idx.iter()
                .partition::<Vec<usize>, _>(|&&i| found(from, &[i], on, 0.0).is_some())
        };
        let feature = |fname: &str, s: &K::Shape, idx: &[usize], size: f64, stmt: &str| {
            if fname == "fillet" {
                k.fillet(s, idx, size, stmt).ok()
            } else {
                k.chamfer(s, idx, size, stmt).ok()
            }
        };
        // An earlier round made again on `s` at its edges `idx`: the plain kernel call, and
        // for a fillet where that fails, the boss-ring round its statement may have used.
        let redo = |r: &Round<K::Shape>, s: &K::Shape, idx: &[usize]| {
            feature(r.fname, s, idx, r.size, &r.stmt).or_else(|| {
                if r.fname != "fillet" {
                    return None;
                }
                let all = k.edges(s).ok()?;
                let sel = Selection {
                    entity: Entity::Edge,
                    items: idx
                        .iter()
                        .map(|&i| all.get(i).cloned())
                        .collect::<Option<_>>()?,
                    indices: idx.to_vec(),
                };
                self.boss_ring_fillet(s, &sel, r.size, false)
                    .or_else(|| self.boss_ring_fillet(s, &sel, r.size, true))
            })
        };
        // The earlier rounds' edges that only the joined part has, rounded on `s`.
        let rounds_after = |s: K::Shape, after: &[(&Round<K::Shape>, Vec<usize>)]| {
            after.iter().try_fold(s, |s, (r, idx)| {
                let on = found(&r.part, idx, &s, 2.0 * r.size)?;
                redo(r, &s, &on)
            })
        };
        for j in walls {
            let Ok(Some(rest)) = self.without_operand(&base, &j) else {
                continue;
            };
            // The solid as the part holds it: cut by the cuts after its join, when they
            // change it.
            let Some(cut_j) = self.as_joined(&base, &j) else {
                continue;
            };
            let cut_j = match k.volume(&j) {
                Ok(w) if same(&cut_j, w) => Rc::clone(&j),
                _ => cut_j,
            };
            if !k.union(&rest, &cut_j).is_ok_and(|u| same(&u, v_base)) {
                continue;
            }
            // Two orders of the earlier rounds: first on the part without the solid where it
            // has their edges (after the join for the others, and for a round that fails
            // there); then all of them after the join, where their statements made them.
            'orders: for postpone in [false, true] {
                if postpone && chain.is_empty() {
                    continue;
                }
                let mut cur = Rc::clone(&rest);
                let mut before = Vec::new();
                let mut after = Vec::new();
                for r in &chain {
                    let (now, mut later) = split(&r.part, &r.edges, &cur);
                    if postpone {
                        later = r.edges.clone();
                    } else if !now.is_empty() {
                        let Some(on) = found(&r.part, &now, &cur, 0.0) else {
                            continue 'orders;
                        };
                        match redo(r, &cur, &on) {
                            Some(s) => {
                                cur = Rc::new(s);
                                before.push(r);
                            }
                            None => later = r.edges.clone(),
                        }
                    }
                    if !later.is_empty() {
                        after.push((r, later));
                    }
                }
                if !chain.is_empty() {
                    let plain = k
                        .union(&cur, &cut_j)
                        .ok()
                        .and_then(|u| rounds_after(u, &after));
                    if !plain.is_some_and(|p| same(&p, v)) {
                        continue;
                    }
                }
                let (first, later) = split(part, &sharp.indices, &cur);
                if first.is_empty() {
                    continue;
                }
                let Some(first_on) = found(part, &first, &cur, 0.0) else {
                    continue;
                };
                let Some(rounded) = feature("fillet", &cur, &first_on, size, &self.stmt) else {
                    continue;
                };
                let Some(joined) = k
                    .union(&rounded, &cut_j)
                    .ok()
                    .and_then(|u| rounds_after(u, &after))
                else {
                    continue;
                };
                let out = if later.is_empty() {
                    joined
                } else {
                    let Some(later_on) = found(part, &later, &joined, 2.0 * size) else {
                        continue;
                    };
                    let Some(out) = feature("fillet", &joined, &later_on, size, &self.stmt) else {
                        continue;
                    };
                    out
                };
                let one =
                    k.is_valid(&out).unwrap_or(false) && k.solids(&out).is_ok_and(|s| s.len() == 1);
                if !one {
                    continue;
                }
                let name = self.name_of(&j);
                let names = |rs: &mut dyn Iterator<Item = &Round<K::Shape>>| {
                    rs.map(|r| format!("`{}`", r.stmt))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let redone = if before.is_empty() {
                    String::new()
                } else {
                    format!(
                        " (with the rounds of {} made again on it)",
                        names(&mut before.iter().copied())
                    )
                };
                let cut = if Rc::ptr_eq(&cut_j, &j) {
                    ""
                } else {
                    " (cut by the cuts after its join)"
                };
                let rounds_then = if after.is_empty() {
                    String::new()
                } else {
                    format!(
                        ", then the rounds of {} on that result",
                        names(&mut after.iter().map(|(r, _)| *r))
                    )
                };
                let then = match later.len() {
                    0 => String::new(),
                    1 => ", then the selected edge along its wall on that result".to_string(),
                    n => format!(", then the {n} selected edges along its wall on that result"),
                };
                let note = format!(
                    "fillet in `{}`: the edges run into a tangent junction at the wall of {name}, \
                 which is joined before they were cut; rounded on the part without {name} \
                 first{redone}, then {name} joined{cut}{rounds_then}{then}",
                    self.stmt
                );
                return Some((out, note));
            }
        }
        None
    }

    /// The error for tangent `junctions` of `sharp` at the wall of a named solid that a union
    /// of the part's boolean tree joins ([`Self::junction_wall_solids`]), when
    /// [`Self::join_later_fillet`] found no route: it names that solid and the order that
    /// avoids the junction (round on the part without it, then join it). `None` when no such
    /// solid has a name.
    #[allow(clippy::too_many_arguments)]
    fn junction_at_joined_wall(
        &self,
        pos: Pos,
        head: &str,
        part: &Rc<K::Shape>,
        sharp: &Selection,
        junctions: &[[f64; 3]],
        size_name: &str,
        size: f64,
    ) -> Option<LangError> {
        let (j, name) = self
            .junction_wall_solids(part, sharp, junctions)
            .into_iter()
            .find_map(|j| Some((Rc::clone(&j), self.var_of(&j)?.to_string())))?;
        let (base, chain) = self.rounds_back(part);
        let without = self
            .spell_without(&base, &j, true)
            .unwrap_or_else(|| "<the part without it>".to_string());
        let p = self.fresh_name("p");
        let o = self.fresh_name("o");
        // With earlier rounds: they are made again on the part without the solid, as `q`,
        // except their edges along its wall, which come back after the join.
        let (on, redo, back) = if chain.is_empty() {
            (p.clone(), String::new(), String::new())
        } else {
            let q = self.fresh_name("q");
            let names: Vec<String> = chain.iter().map(|r| format!("`{}`", r.stmt)).collect();
            let names = names.join(", ");
            (
                q.clone(),
                format!(
                    ", then `{q} = <{p} with the rounds of {names} made again on it>` (leave \
                     out their edges along the wall of `{name}`; or keep `{q} = {p}` and make \
                     all rounds of {names} after the join)"
                ),
                format!(" and the left-out edges of {names}"),
            )
        };
        let mut lists = Lists::default();
        lists.points("tangent junction", junctions);
        lists.edges("Selected", sharp);
        Some(lists.err(
            pos,
            format!(
                "{head}: the selected edges run into a tangent junction at the wall of \
                 `{name}`, a solid joined to the part before these edges were cut; there a \
                 convex edge continues smoothly into the concave edge along that wall, and a \
                 fillet cannot change from convex to concave."
            ),
            "",
            format!(
                "No {size_name} helps here. Round these edges on the part without `{name}`, \
                 then join `{name}`: `{p} = {without}`{redo}, then `{o} = (<these edges, \
                 selected on {on}>).fillet({s})`, then `{o} + {name}` (cut `{name}` first by \
                 each cut after its join that also cuts it: `{o} + ({name} - <that cut>)`; \
                 round the edges along its wall{back} on that result). cadai tried this \
                 order itself, but the round fails on {on} or the order changes the part as \
                 written.",
                s = short(size)
            ),
        ))
    }

    /// The error for a selection that holds some, but not all, of the concave edges between a
    /// plane face and a boss or ring wall square to it (`boss_ring_pair`): the ring round
    /// rounds every edge between those two faces, so it refuses such a selection. It names
    /// the unselected edges and a selector of them, when the fillet of this call (OCCT and
    /// every fallback) works on the selection with them added. `None` when the selection
    /// holds no such pair or the fillet fails with those edges too.
    fn partial_ring_error(
        &self,
        a: &Args<K::Shape>,
        head: &str,
        part: &Rc<K::Shape>,
        sharp: &Selection,
        size: f64,
    ) -> Option<LangError> {
        let k = self.k;
        let faces = k.faces(part).ok()?;
        let edges = k.edges(part).ok()?;
        let concavity = k.edge_concavity(part).ok()?;
        let bounds: Vec<Vec<usize>> = (0..faces.len())
            .map(|f| k.face_edges(part, f))
            .collect::<Result<_, _>>()
            .ok()?;
        // The ring edges: concave circles between a plane face and a wall on their circle's
        // cylinder. A cut can split the wall or the plane face into several faces; the ring
        // still rounds every ring edge on its circle.
        let ring: Vec<bool> = (0..edges.len())
            .map(|e| boss_ring_pair(&faces, &edges, &concavity, &bounds, e).is_some())
            .collect();
        let same_circle = |c: &SubShape, e: &SubShape| {
            let (Some(r), Some(axis), Some(o)) = (c.radius, c.axis, c.origin) else {
                return false;
            };
            let (Some(s), Some(t), Some(q)) = (e.radius, e.axis, e.origin) else {
                return false;
            };
            let d = sub3(o, q);
            (r - s).abs() <= 1e-7 * r
                && 1.0 - dot3(unit3(axis), unit3(t)).abs() <= 1e-9
                && dot3(d, d).sqrt() <= 1e-7 * r
        };
        let mut missing: Vec<usize> = Vec::new();
        let mut walls: Vec<f64> = Vec::new();
        for &e in &sharp.indices {
            if !ring[e] {
                continue;
            }
            for g in 0..edges.len() {
                if ring[g]
                    && !sharp.indices.contains(&g)
                    && !missing.contains(&g)
                    && same_circle(&edges[e], &edges[g])
                {
                    missing.push(g);
                    if let Some(r) = edges[g].radius {
                        if !walls.iter().any(|&q| (q - r).abs() <= 1e-7 * r) {
                            walls.push(r);
                        }
                    }
                }
            }
        }
        if missing.is_empty() {
            return None;
        }
        let mut indices = sharp.indices.clone();
        indices.extend(&missing);
        let wider = Selection {
            entity: sharp.entity,
            items: indices.iter().map(|&i| edges[i].clone()).collect(),
            indices,
        };
        let mut slots = a.slots.clone();
        let pos = slots.get(1)?.as_ref()?.1;
        slots[1] = Some((Value::Selection(Rc::new(wider), Rc::clone(part)), pos));
        let args = Args {
            b: a.b,
            slots,
            call: a.call,
        };
        // A trial: the call records nothing of it.
        let echoes = self.echoes.borrow().len();
        let rounds = self.rounds.borrow().len();
        let notes = self.call_notes.borrow().len();
        let unchecked = self.unchecked.borrow().len();
        let booleans = self.booleans.borrow().len();
        let fail_alone = self.fail_alone.borrow().clone();
        let radius_noted = self.radius_noted.get();
        let out = self.apply(Op::Fillet, &args);
        self.echoes.borrow_mut().truncate(echoes);
        self.rounds.borrow_mut().truncate(rounds);
        self.call_notes.borrow_mut().truncate(notes);
        self.unchecked.borrow_mut().truncate(unchecked);
        self.booleans.borrow_mut().truncate(booleans);
        *self.fail_alone.borrow_mut() = fail_alone;
        self.radius_noted.set(radius_noted);
        let Ok(Value::Shape(s)) = out else {
            return None;
        };
        if !(k.is_valid(&s).unwrap_or(false) && k.solids(&s).is_ok_and(|v| v.len() == 1)) {
            return None;
        }
        let var = self.var_of(part).unwrap_or("part");
        let all = Selection {
            entity: Entity::Edge,
            indices: (0..edges.len()).collect(),
            items: edges.clone(),
        };
        let selectors = leave_out_selectors(var, &edges, &all, &missing, &missing);
        // One box per edge holds only its edge when no other edge's centre lies within 0.02
        // of it; else the selector would add more than cadai tried.
        let crowded = selectors.len() > 1
            && missing.iter().any(|&m| {
                (0..edges.len()).any(|g| {
                    !missing.contains(&g)
                        && (0..3).all(|c| (edges[g].center[c] - edges[m].center[c]).abs() <= 0.02)
                })
            });
        let unselected = Selection {
            entity: sharp.entity,
            items: missing.iter().map(|&i| edges[i].clone()).collect(),
            indices: missing,
        };
        let radii: Vec<String> = walls.iter().map(|&r| short(r)).collect();
        let n = unselected.items.len();
        let (them, edge_s) = if n == 1 {
            ("it", "edge")
        } else {
            ("them", "edges")
        };
        let add = if crowded {
            "(<edges>) + <the edges listed under Not selected>".to_string()
        } else {
            format!("(<edges>) + {}", selectors.join(" + "))
        };
        let mut lists = Lists::default();
        lists.edges("Not selected", &unselected);
        lists.edges("Selected", sharp);
        Some(lists.err(
            a.call,
            format!(
                "{head}: the selected edges run into a tangent junction at a boss or ring wall \
                 (radius {}), where a round can only be made as a ring about the wall's axis; \
                 such a ring rounds every concave edge between the plane face and that wall, \
                 and the selection leaves out {n} {edge_s} there.",
                radii.join(", ")
            ),
            "",
            format!(
                "Select {them} too: `{add}`; then `fillet` again. cadai tried that \
                 selection, and the round works with radius {}.",
                short(size)
            ),
        ))
    }

    /// The kernel fillet of the edges `idx` of `shape` with `radius`. Inside a search for the
    /// cause groups of a failed fillet ([`Self::with_cause_groups`]) it counts against the
    /// search's build budget, and once that is spent it fails without a build.
    fn fillet_build(
        &self,
        shape: &K::Shape,
        idx: &[usize],
        radius: f64,
    ) -> Result<K::Shape, KernelError> {
        if let Some(search) = CAUSE_SEARCH.with(Cell::get) {
            if search.done >= search.cap {
                CAUSE_SEARCH.with(|c| {
                    c.set(Some(SearchBuilds {
                        refused: true,
                        ..search
                    }))
                });
                return Err(KernelError {
                    op: "fillet".to_string(),
                    message: format!(
                        "cadai's search for the causes spent its budget of {} kernel fillets",
                        search.cap
                    ),
                });
            }
            let done = search.done + 1;
            CAUSE_SEARCH.with(|c| c.set(Some(SearchBuilds { done, ..search })));
            CAUSE_BUILDS.with(|c| c.set(c.get() + 1));
            if CAUSE_STOP_AT.with(Cell::get) == Some(done) {
                cad_kernel::testing::inject_window_end_at("fillet", 1);
            }
        }
        self.k.fillet(shape, idx, radius, &self.stmt)
    }

    /// The kernel fillet of the edges `idx` of `shape` with `radius` inside an order search or
    /// order trial ([`Self::with_order_budget`]): it counts against the budget, and once the
    /// budget is spent (or, while the time limits hold, [`ORDER_SEARCH_BUDGET`] has passed) it
    /// fails without a build.
    fn order_build(
        &self,
        shape: &K::Shape,
        idx: &[usize],
        radius: f64,
    ) -> Result<K::Shape, KernelError> {
        if let Some(search) = ORDER_SEARCH.with(Cell::get) {
            let late = !deadline::limits_lifted() && search.start.elapsed() >= ORDER_SEARCH_BUDGET;
            if search.done >= search.cap || late {
                ORDER_SEARCH.with(|c| {
                    c.set(Some(OrderBuilds {
                        refused: true,
                        ..search
                    }))
                });
                return Err(KernelError {
                    op: "fillet".to_string(),
                    message: format!(
                        "cadai's order search spent its budget of {} kernel fillets",
                        search.cap
                    ),
                });
            }
            let done = search.done + 1;
            ORDER_SEARCH.with(|c| c.set(Some(OrderBuilds { done, ..search })));
            ORDER_BUILDS.with(|c| c.set(c.get() + 1));
            if ORDER_STOP_AT.with(Cell::get) == Some(done) {
                cad_kernel::testing::inject_probe_stop_at("fillet", 1);
            }
        }
        self.k.fillet(shape, idx, radius, &self.stmt)
    }

    /// Runs `f` with a budget of `cap` kernel builds for [`Self::order_build`] (the test hook
    /// [`with_order_search_builds`] overrides it); also whether a build was refused.
    fn with_order_budget<R>(&self, cap: usize, f: impl FnOnce() -> R) -> (R, bool) {
        let cap = ORDER_BUILDS_LIMIT.with(Cell::get).unwrap_or(cap);
        let budget = OrderBuilds {
            done: 0,
            cap,
            refused: false,
            start: Instant::now(),
        };
        with_cell(&ORDER_SEARCH, Some(budget), || {
            let out = f();
            let refused = ORDER_SEARCH.with(Cell::get).is_some_and(|s| s.refused);
            (out, refused)
        })
    }

    /// For a fillet of `sharp` on `part` with `size` whose edges fail only all together, and
    /// that neither the two-step nor the chain-by-chain way rounds: an order that works. It
    /// splits the selection into two groups by the faces the edges lie on (each tangent chain
    /// stays in one group; at most [`MAX_ORDER_SPLITS`] splits, the smallest group first) and
    /// tries each split in both orders with `size`. Then it tries at most
    /// [`MAX_OPEN_SPLITS`] open face groups first (the selected edges on one face whose
    /// tangent chains reach selected edges off it; the largest face first), each followed by
    /// the edges still sharp after it, then at most [`MAX_CHAIN_SPLITS`] single tangent
    /// chains of those groups first (the fewest selected edges first). The first order whose
    /// two steps work with `size` ends the search: its result is the fillet's. Then, on the
    /// orders whose first step works, it searches the largest radius for the second step;
    /// then one smaller radius for the whole selection. Every build counts against
    /// [`MAX_ORDER_BUILDS`]. A way out with a smaller radius is written as statements that
    /// replace the failing one; when none can be written (the part has no variable name, or
    /// the fillet call at `call` is not the whole value of a named statement), the search
    /// tries only the orders with `size`. `None` when another search runs, or when no
    /// statement can be written and no order works with `size`.
    fn order_search(
        &self,
        part: &Rc<K::Shape>,
        sharp: &Selection,
        size: f64,
        call: Pos,
    ) -> Option<OrderSearch<K::Shape>> {
        let k = self.k;
        let var = self.var_of(part).map(str::to_string);
        let writable = var.is_some() && self.stmt_value == Some(call);
        let n = sharp.indices.len();
        if n < 2 || ORDER_SEARCH.with(Cell::get).is_some() || CAUSE_SEARCH.with(Cell::get).is_some()
        {
            return None;
        }
        let faces = k.faces(part).ok()?;
        let all = k.edges(part).ok()?;
        let joins = k.edge_joins(part).ok()?;
        let (_, ends, tol) = tangent_chain(k, part, &[]);
        let chain: Vec<Vec<usize>> = (0..n)
            .map(|i| {
                let c = chain_from(&ends, tol, &sharp.indices[i..=i]);
                (0..n).filter(|&j| c.contains(&sharp.indices[j])).collect()
            })
            .collect();
        // A split: its first group (positions in the selection, the selected edges on one
        // face), the face, and how many selected edges the group's tangent chains hold (more
        // than the group for an open face group).
        let mut plain: Vec<(Vec<usize>, usize, usize)> = Vec::new();
        let mut open: Vec<(Vec<usize>, usize, usize)> = Vec::new();
        for f in 0..faces.len() {
            let Ok(on) = k.face_edges(part, f) else {
                continue;
            };
            let g: Vec<usize> = (0..n).filter(|&i| on.contains(&sharp.indices[i])).collect();
            let reach = (0..n)
                .filter(|j| g.iter().any(|&i| chain[i].contains(j)))
                .count();
            if g.is_empty() || reach == n {
                continue;
            }
            if reach == g.len() {
                plain.push((g, f, reach));
            } else {
                open.push((g, f, reach));
            }
        }
        plain.sort_by_key(|(g, f, _)| (g.len().min(n - g.len()), *f));
        open.sort_by(|(_, a, _), (_, b, _)| {
            faces[*b].size.total_cmp(&faces[*a].size).then(a.cmp(b))
        });
        let mut splits: Vec<(Vec<usize>, usize, usize)> = Vec::new();
        for (list, cap) in [(plain, MAX_ORDER_SPLITS), (open, MAX_OPEN_SPLITS)] {
            let mut taken = 0;
            for (g, f, reach) in list {
                if taken == cap {
                    break;
                }
                let rest: Vec<usize> = (0..n).filter(|i| !g.contains(i)).collect();
                // A plain split is tried in both orders, an open one with its group first.
                if splits
                    .iter()
                    .any(|(h, _, r)| *h == g || (*r == h.len() && *h == rest))
                {
                    continue;
                }
                splits.push((g, f, reach));
                taken += 1;
            }
        }
        // The single tangent chains of the open face groups taken: the group's edges on one
        // chain, the chain with the fewest selected edges first.
        let face_splits = splits.len();
        let mut chains: Vec<(Vec<usize>, usize, usize)> = Vec::new();
        for (g, f, reach) in &splits {
            if *reach == g.len() {
                continue;
            }
            for &i in g {
                let first: Vec<usize> = g
                    .iter()
                    .copied()
                    .filter(|&j| chain[j] == chain[i])
                    .collect();
                if first.len() == g.len() || chains.iter().any(|(h, _, _)| *h == first) {
                    continue;
                }
                chains.push((first, *f, chain[i].len()));
            }
        }
        chains.sort_by_key(|(_, _, reach)| *reach);
        let mut taken = 0;
        for c in chains {
            if taken == MAX_CHAIN_SPLITS {
                break;
            }
            // A plain split's other side first was tried already, too.
            let rest: Vec<usize> = (0..n).filter(|i| !c.0.contains(i)).collect();
            if splits
                .iter()
                .any(|(h, _, r)| *h == c.0 || (*r == h.len() && *h == rest))
            {
                continue;
            }
            splits.push(c);
            taken += 1;
        }
        let idx = |g: &[usize]| -> Vec<usize> { g.iter().map(|&i| sharp.indices[i]).collect() };
        let lhs = format!("{} = ", self.stmt);
        let o = self.fresh_name("o");
        // The statements of an order: the first group with `size`, the second (`again`, edges
        // of `r1`) with `r2`. `None` when no selector holds exactly one of the groups.
        let two = |first: &[usize], r1: &K::Shape, again: &[usize], r2: &str| {
            let var = var.as_deref().filter(|_| writable)?;
            let sel1 = exact_selector(var, &all, &joins, &idx(first))?;
            let (Ok(all1), Ok(joins1)) = (k.edges(r1), k.edge_joins(r1)) else {
                return None;
            };
            let sel2 = exact_selector(&o, &all1, &joins1, again)?;
            Some(vec![
                format!("{o} = {var}.fillet({sel1}, {})", short(size)),
                format!("{lhs}{o}.fillet({sel2}, {r2})"),
            ])
        };
        // The text of a radius that works (`works` holds for `r`): 2 significant digits when
        // that radius works too, else all digits.
        let radius_text = |r: f64, works: &mut dyn FnMut(f64) -> bool| {
            let down = round_down_2(r);
            if down == r || (down > 0.0 && works(down)) {
                sig2_down(r)
            } else {
                format!("{r}")
            }
        };
        // A build was refused, or the time window stopped one.
        let stopped = Cell::new(false);
        // An order or radius worked, but no selector can write it.
        let unwritable = Cell::new(false);
        let step = |shape: &K::Shape, edges: &[usize], r: f64| {
            let outcome = self.order_step(shape, edges, r);
            if let Trial::Stopped = outcome {
                stopped.set(true);
            }
            outcome
        };
        // A radius that works; one that fails or runs too long does not.
        let works_with = |shape: &K::Shape, edges: &[usize], r: f64| match step(shape, edges, r) {
            Trial::Works(_) => Ok(true),
            Trial::Fails | Trial::Slow => Ok(false),
            Trial::Stopped => Err(KernelError {
                op: "fillet".to_string(),
                message: "cadai's order search stopped".to_string(),
            }),
        };
        let (out, spent) = self.with_order_budget(MAX_ORDER_BUILDS, || {
            let mut tried: Vec<String> = Vec::new();
            let mut slow: Vec<String> = Vec::new();
            // The outcome of each first step tried.
            let mut firsts: Vec<FirstStep<K::Shape>> = Vec::new();
            let mut viable: Vec<Viable<K::Shape>> = Vec::new();
            'splits: for (s, (g, f, reach)) in splits.iter().enumerate() {
                let rest: Vec<usize> = (0..n).filter(|i| !g.contains(i)).collect();
                let face = describe_item(&faces[*f], "area");
                // A single chain of an open face group: tried with its edges first only.
                let single = s >= face_splits;
                let open = single || *reach > g.len();
                let on = if single {
                    // Named by its first edge, so that two chains of one face read apart.
                    let edges = describe_item(&all[sharp.indices[g[0]]], "length");
                    let edges = if g.len() == 1 {
                        edges
                    } else {
                        format!(
                            "{edges} and {} more on its tangent chain",
                            count_edges(g.len() - 1)
                        )
                    };
                    if *reach > g.len() {
                        format!(
                            "the {edges} on the {face} (the fillet runs on along its tangent \
                             chain to {} more selected)",
                            reach - g.len()
                        )
                    } else {
                        format!("the {edges} on the {face}")
                    }
                } else if open {
                    format!(
                        "the {} on the {face} (the fillet runs on along their tangent chains \
                         to {} more selected)",
                        count_edges(g.len()),
                        reach - g.len()
                    )
                } else {
                    format!("the {} on the {face}", count_edges(g.len()))
                };
                let off = format!("the other {}", n - reach);
                let mut orders = vec![
                    (g.clone(), on.clone(), rest.clone(), off.clone()),
                    (rest, off, g.clone(), on),
                ];
                if open {
                    // The other edges first would round these too, along their chains.
                    orders.truncate(1);
                } else if orders[0].0.len() < orders[0].2.len() {
                    orders.swap(0, 1);
                }
                for (first, d1, second, d2) in orders {
                    let name = format!("{d1} first, then {d2}");
                    let r1 = match firsts.iter().find(|s| s.edges == first) {
                        Some(s) => s.result.clone(),
                        None => {
                            let r = match step(part, &idx(&first), size) {
                                Trial::Works(s) => FirstResult::Works(Rc::new(s)),
                                Trial::Fails => FirstResult::Fails,
                                Trial::Slow => FirstResult::Slow,
                                Trial::Stopped => break 'splits,
                            };
                            firsts.push(FirstStep {
                                edges: first.clone(),
                                result: r.clone(),
                            });
                            r
                        }
                    };
                    let r1 = match r1 {
                        FirstResult::Works(r1) => r1,
                        FirstResult::Fails => {
                            tried.push(name);
                            continue;
                        }
                        FirstResult::Slow => {
                            slow.push(name);
                            continue;
                        }
                    };
                    let again = edges_on(k, part, &idx(&second), &r1, None);
                    if again.is_empty() {
                        continue;
                    }
                    match step(&r1, &again, size) {
                        Trial::Works(shape) => {
                            let applied = Applied { shape, d1, d2 };
                            return (tried, slow, Some(applied), None);
                        }
                        Trial::Fails => tried.push(name),
                        Trial::Slow => slow.push(name),
                        Trial::Stopped => break 'splits,
                    }
                    viable.push(Viable {
                        first,
                        r1,
                        again,
                        d1,
                        d2,
                    });
                }
            }
            // A smaller radius only helps as statements to paste.
            if !writable {
                return (tried, slow, None, None);
            }
            // The largest first group first: it keeps the full radius on the most edges.
            viable.sort_by_key(|v| std::cmp::Reverse(v.first.len()));
            for v in &viable {
                if stopped.get() {
                    break;
                }
                let Viable {
                    first,
                    r1,
                    again,
                    d1,
                    d2,
                } = v;
                let mut works = |r: f64| works_with(r1, again, r);
                let found = largest_working(&mut works, size, size / 16.0, &|lo| 0.02 * lo, None);
                let Largest::Found { radius, .. } = found else {
                    continue;
                };
                let r2 = radius_text(radius, &mut |r| works_with(r1, again, r).is_ok_and(|w| w));
                if let Some(statements) = two(first, r1, again, &r2) {
                    let about = format!(
                        "The first rounds {d1} with radius {}; after it, the second rounds {d2} \
                         with radius {r2}, the largest below {} that cadai found to work there.",
                        short(size),
                        short(size)
                    );
                    return (tried, slow, None, Some(OrderRecipe { statements, about }));
                }
                unwritable.set(true);
            }
            if stopped.get() {
                return (tried, slow, None, None);
            }
            let mut works = |r: f64| works_with(part, &sharp.indices, r);
            let found = largest_working(&mut works, size, size / 16.0, &|lo| 0.02 * lo, None);
            if let Largest::Found { radius, .. } = found {
                let r = radius_text(radius, &mut |r| {
                    works_with(part, &sharp.indices, r).is_ok_and(|w| w)
                });
                let var = var.as_deref().unwrap_or_default();
                if let Some(sel) = exact_selector(var, &all, &joins, &sharp.indices) {
                    let about = format!(
                        "It rounds all {n} edges with radius {r}, the largest below {} that \
                         cadai found to work for them in one statement.",
                        short(size)
                    );
                    let statements = vec![format!("{lhs}{var}.fillet({sel}, {r})")];
                    return (tried, slow, None, Some(OrderRecipe { statements, about }));
                }
                unwritable.set(true);
            }
            (tried, slow, None, None)
        });
        let (tried, slow, applied, recipe) = out;
        if !writable && applied.is_none() {
            return None;
        }
        Some(OrderSearch {
            tried,
            slow,
            applied,
            recipe,
            spent: spent || stopped.get(),
            unwritable: unwritable.get(),
        })
    }

    /// One build of an order search ([`Self::order_build`]) as its own probe trial
    /// ([`deadline::trial`]): a build that the probe's call limit stops ran too long, and
    /// the probe's later builds still get the full call limit.
    fn order_step(&self, shape: &K::Shape, edges: &[usize], radius: f64) -> Trial<K::Shape> {
        let (out, slow) = deadline::trial(|| self.order_build(shape, edges, radius));
        let refused = ORDER_SEARCH.with(Cell::get).is_some_and(|s| s.refused);
        match out {
            Ok(s) => Trial::Works(s),
            Err(_) if slow => Trial::Slow,
            Err(e) if !e.is_deadline() && !refused => Trial::Fails,
            Err(_) => Trial::Stopped,
        }
    }

    /// Whether rounding the edges `idx` of `part` before `round` fails: their edges on the
    /// round's input with `size`, then the round's own edges on that result with the round's
    /// size ([`EARLIER_ORDER_BUILDS`] kernel builds). `None` when the trial cannot be set up
    /// (no such edges on the input), its budget is spent, a build ran too long or the time
    /// window stopped it, or the statement (`fname`) or the round is a chamfer.
    fn earlier_order_fails(
        &self,
        round: &Round<K::Shape>,
        part: &K::Shape,
        idx: &[usize],
        size: f64,
        fname: &str,
    ) -> Option<bool> {
        // The trial builds fillets: a chamfer on either side is not tried.
        if ORDER_SEARCH.with(Cell::get).is_some() || fname != "fillet" || round.fname != "fillet" {
            return None;
        }
        let k = self.k;
        let on_input = edges_under(k, part, idx, &round.part);
        if on_input.is_empty() {
            return None;
        }
        let (out, _) = self.with_order_budget(EARLIER_ORDER_BUILDS, || {
            let o = match self.order_step(&round.part, &on_input, size) {
                Trial::Works(o) => o,
                Trial::Fails => return Some(true),
                Trial::Slow | Trial::Stopped => return None,
            };
            let again = edges_on(k, &round.part, &round.edges, &o, None);
            if again.is_empty() {
                return None;
            }
            match self.order_step(&o, &again, round.size) {
                Trial::Works(_) => Some(false),
                Trial::Fails => Some(true),
                Trial::Slow | Trial::Stopped => None,
            }
        });
        out
    }

    /// The fillet or chamfer of `sharp` on `part` in two kernel calls: first its edges of the
    /// first kind in `firsts`, then the edges of that result on the other selected edges; when
    /// that fails, the same with the next kind. For a selection whose edges fail only all
    /// together, or at a tangent contact: one order often works where one call does not (a
    /// round that ends on a narrow face the other order makes, a contact that a round of the
    /// first kind removes). `None` when no order works or the selection has one kind only.
    fn two_steps(
        &self,
        part: &K::Shape,
        sharp: &Selection,
        op: Op,
        size: f64,
        firsts: &[cad_kernel::Concavity],
    ) -> Option<K::Shape> {
        let k = self.k;
        let kinds = k.edge_concavity(part).ok()?;
        let feature = |shape: &K::Shape, idx: &[usize]| {
            if op == Op::Fillet {
                self.fillet_build(shape, idx, size)
            } else {
                k.chamfer(shape, idx, size, &self.stmt)
            }
        };
        for &kind in firsts {
            let (first, rest): (Vec<usize>, Vec<usize>) = sharp
                .indices
                .iter()
                .partition(|&&i| kinds.get(i).copied().flatten() == Some(kind));
            if first.is_empty() || rest.is_empty() {
                continue;
            }
            TWO_STEPS.with(|n| n.set(n.get() + 1));
            let word = if kind == cad_kernel::Concavity::Convex {
                "convex"
            } else {
                "concave"
            };
            let tried = format!("the {} {word} edges first, then the rest", first.len());
            let Ok(a) = feature(part, &first) else {
                self.steps_tried.borrow_mut().push(tried);
                continue;
            };
            let again = edges_on(k, part, &rest, &a, None);
            if again.is_empty() {
                continue;
            }
            if let Ok(s) = feature(&a, &again) {
                return Some(s);
            }
            self.steps_tried.borrow_mut().push(tried);
        }
        None
    }

    /// The fillet or chamfer of `sharp` on `part` one group of edges after the other, when
    /// the selection falls into groups that do not touch: two selected edges are in one
    /// group when their tangent chains (a fillet runs on along them) share a vertex. The
    /// first group is rounded on `part`, each next group on the edges of that result that
    /// lie on its edges (see [`edges_on`]). For a selection whose edges fail only all
    /// together (e.g. the two flares of a web on a hub, one on each side). `None` when the
    /// selection is one group or a step fails.
    fn chain_steps(
        &self,
        part: &K::Shape,
        sharp: &Selection,
        op: Op,
        size: f64,
    ) -> Option<K::Shape> {
        let k = self.k;
        let groups = self.chain_groups(part, sharp);
        if groups.len() < 2 {
            return None;
        }
        let feature = |shape: &K::Shape, idx: &[usize]| {
            CHAIN_STEPS.with(|c| c.set(c.get() + 1));
            if op == Op::Fillet {
                self.fillet_build(shape, idx, size)
            } else {
                k.chamfer(shape, idx, size, &self.stmt)
            }
        };
        let tried = || {
            self.steps_tried.borrow_mut().push(format!(
                "chain by chain ({} groups that do not touch)",
                groups.len()
            ))
        };
        let Ok(mut shape) = feature(part, &groups[0]) else {
            tried();
            return None;
        };
        for g in &groups[1..] {
            let again = edges_on(k, part, g, &shape, None);
            if again.is_empty() {
                return None;
            }
            shape = match feature(&shape, &again) {
                Ok(s) => s,
                Err(_) => {
                    tried();
                    return None;
                }
            };
        }
        Some(shape)
    }

    /// The groups of `sharp` (edge indices of `part`) that [`Self::chain_steps`] rounds one
    /// after the other: two selected edges are in one group when their tangent chains share
    /// a vertex.
    fn chain_groups(&self, part: &K::Shape, sharp: &Selection) -> Vec<Vec<usize>> {
        let k = self.k;
        let (_, ends, tol) = tangent_chain(k, part, &[]);
        let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
        let points: Vec<Vec<[f64; 3]>> = sharp
            .indices
            .iter()
            .map(|&i| {
                chain_from(&ends, tol, &[i])
                    .iter()
                    .filter_map(|&j| ends[j])
                    .flat_map(|e| e.map(|x| x.point))
                    .collect()
            })
            .collect();
        let n = sharp.indices.len();
        let mut group: Vec<usize> = (0..n).collect();
        fn root(group: &mut [usize], mut i: usize) -> usize {
            while group[i] != i {
                group[i] = group[group[i]];
                i = group[i];
            }
            i
        }
        for i in 0..n {
            for j in 0..i {
                let touch = points[i].is_empty()
                    || points[j].is_empty()
                    || points[i]
                        .iter()
                        .any(|p| points[j].iter().any(|q| near(p, q)));
                if touch {
                    let (a, b) = (root(&mut group, i), root(&mut group, j));
                    group[a] = b;
                }
            }
        }
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut roots: Vec<usize> = Vec::new();
        for (i, &edge) in sharp.indices.iter().enumerate() {
            let r = root(&mut group, i);
            match roots.iter().position(|&x| x == r) {
                Some(g) => groups[g].push(edge),
                None => {
                    roots.push(r);
                    groups.push(vec![edge]);
                }
            }
        }
        groups
    }

    /// The fillet of `sharp` on `part` with `radius` when OCCT cannot close some corners at that
    /// radius: at each such corner one edge gets the radius `radius · (1 − RELIEF)`, all others
    /// keep `radius`. For a selection whose edges fail only all together. The kernel names the
    /// corner; the edges that meet there are tried one by one (free curves first, lines last)
    /// until the corner closes, then the next corner. `None` when no corner is named, when no
    /// edge at a corner helps, or after [`MAX_RELIEF_CALLS`] kernel calls.
    /// The volume change must match the one of a fillet with a smaller radius on all edges,
    /// scaled by the square of the radius; else the result is discarded.
    fn relieved_fillet(
        &self,
        part: &K::Shape,
        sharp: &Selection,
        radius: f64,
    ) -> Option<Relieved<K::Shape>> {
        use cad_kernel::{GeomKind, RelievedFillet};
        let same = |a: [f64; 3], b: [f64; 3]| {
            (0..3).all(|c| (a[c] - b[c]).abs() <= 1e-6 * (1.0 + radius + a[c].abs()))
        };
        let k = self.k;
        let used = radius * (1.0 - RELIEF);
        let calls = Cell::new(0usize);
        let call = || {
            let more = calls.get() < MAX_RELIEF_CALLS;
            if more {
                calls.set(calls.get() + 1);
                RELIEFS.with(|n| n.set(n.get() + 1));
            }
            more
        };
        let attempt = |relieved: &[usize]| {
            call()
                .then(|| {
                    k.fillet_relieved(part, &sharp.indices, radius, relieved, used, &self.stmt)
                })
                .and_then(Result::ok)
        };
        let mut blocked = match attempt(&[])? {
            RelievedFillet::Blocked(b) => b,
            RelievedFillet::Done(_) => return None,
        };
        let before = k.volume(part).ok()?;
        // The volume change per radius², from the first smaller radius that works.
        let change = [used, RELIEF_REFERENCE * radius]
            .into_iter()
            .find_map(|r| {
                let s = call().then(|| k.fillet(part, &sharp.indices, r, &self.stmt).ok())??;
                Some((k.volume(&s).ok()? - before) / (r * r))
            })?;
        let want = change * radius * radius;
        let edges = k.edges(part).ok()?;
        let rank = |i: usize| {
            let e = &edges[i];
            let kind = match e.kind {
                GeomKind::Line => 2,
                GeomKind::Circle => 1,
                _ => 0,
            };
            (kind, e.size)
        };
        let mut relieved: Vec<usize> = Vec::new();
        let mut corners: Vec<[f64; 3]> = Vec::new();
        loop {
            let mut tries: Vec<usize> = blocked
                .edges
                .iter()
                .copied()
                .filter(|&i| i < edges.len() && !relieved.contains(&i))
                .collect();
            tries.sort_by(|&i, &j| {
                let ((a, x), (b, y)) = (rank(i), rank(j));
                a.cmp(&b).then(x.total_cmp(&y))
            });
            let mut next = None;
            for i in tries {
                let mut set = relieved.clone();
                set.push(i);
                match attempt(&set) {
                    Some(RelievedFillet::Done(s)) => {
                        let change = k.volume(&s).ok()? - before;
                        if (change - want).abs() <= RELIEF_VOLUME_TOL * want.abs() {
                            corners.push(blocked.point);
                            return Some(Relieved {
                                shape: s,
                                used,
                                edges: set.iter().map(|&i| edges[i].clone()).collect(),
                                corners,
                            });
                        }
                    }
                    // The corner is closed when OCCT stops at a new one.
                    Some(RelievedFillet::Blocked(b))
                        if !same(b.point, blocked.point)
                            && !corners.iter().any(|&c| same(b.point, c)) =>
                    {
                        next = Some((set, b));
                        break;
                    }
                    _ => {}
                }
            }
            let (set, b) = next?;
            corners.push(blocked.point);
            relieved = set;
            blocked = b;
        }
    }

    /// The error of a `fillet` or `chamfer` stopped at the end of the time window (`e`), when
    /// a trial of the same edges at a quarter of `size`, run past the window
    /// ([`deadline::overtime`]), is stopped too: the kernel does not finish these edges at
    /// either size, so the error advises a change of the construction, not more time or a
    /// smaller size. `None` when the trial finishes (it works or fails) or cannot run.
    #[allow(clippy::too_many_arguments)]
    fn stall_at_any_size(
        &self,
        pos: Pos,
        fname: &str,
        part: &K::Shape,
        sharp: &Selection,
        op: Op,
        size: f64,
        e: &KernelError,
    ) -> Option<LangError> {
        let small = size / 4.0;
        let budget = deadline::overtime_budget()?;
        let (_, stopped) = deadline::overtime(budget, || {
            if op == Op::Fillet {
                self.k.fillet(part, &sharp.indices, small, &self.stmt)
            } else {
                self.k.chamfer(part, &sharp.indices, small, &self.stmt)
            }
        })?;
        if !stopped {
            return None;
        }
        // The stop is this error's own: the statement's check of the window must not put
        // the stop's message, with its advice of more time, in its place.
        let _ = deadline::take_hit();
        let size_name = if op == Op::Fillet {
            "radius"
        } else {
            "distance"
        };
        let stop = e
            .message
            .split_once(" Way out:")
            .map_or(e.message.as_str(), |(stop, _)| stop)
            .trim_end_matches('.');
        let mut lists = Lists::default();
        lists.edges("Selected", sharp);
        Some(lists.err(
            pos,
            format!(
                "{}: {} failed: {stop}. A trial of the same edges with {size_name} {} did not \
                 finish within {} s either: the kernel does not finish these edges at \
                 {size_name} {} nor at {size_name} {}, so more time is unlikely to help.",
                fail_head(fname, &self.stmt, sharp),
                e.op,
                short(small),
                sig3(budget.as_secs_f64()),
                short(size),
                short(small),
            ),
            "",
            format!(
                "Change the construction: leave these edges out of this `{fname}`, or round \
                 them before the boolean or earlier `fillet` that made the faces they run \
                 along."
            ),
        ))
    }

    /// The error of a fillet or chamfer whose result has a face that cannot be triangulated
    /// (`e` names it). For a chamfer the smaller size `size · (1 − NUDGE)` is tried, and the
    /// hint gives it when it works; for a fillet that retry has already failed.
    #[allow(clippy::too_many_arguments)]
    fn unmeshable_error(
        &self,
        pos: Pos,
        head: &str,
        part: &K::Shape,
        sharp: &Selection,
        op: Op,
        size: f64,
        e: &KernelError,
    ) -> LangError {
        let (size_name, feature) = if op == Op::Fillet {
            ("radius", "round")
        } else {
            ("distance", "bevel")
        };
        let used = size * (1.0 - NUDGE);
        let works = op == Op::Chamfer
            && self
                .k
                .chamfer(part, &sharp.indices, used, &self.stmt)
                .is_ok();
        let hint = if works {
            format!(
                "Use {size_name} {}: cadai tried it, and every face can be triangulated.",
                radius_text(used)
            )
        } else {
            format!(
                "Use a {size_name} about 1% smaller or larger, e.g. {} or {}, or change the \
                 size of the part that equals it. If that fails too, leave the edges at that \
                 face out of the selection and give them a statement of their own.",
                short(0.99 * size),
                short(1.01 * size)
            )
        };
        let mut lists = Lists::default();
        lists.edges("Selected", sharp);
        lists.err(
            pos,
            format!("{head}: {}", e.message),
            &format!(
                "The usual cause is a {size_name} equal to a size of the part: a {feature} then \
                 ends in one point with another edge and leaves a face of zero width."
            ),
            hint,
        )
    }

    /// The fillet of the edges `edges` with the radius `radius · (1 − NUDGE)`, and that radius,
    /// when it works and `radius` failed. OCCT often fails, or leaves a face that cannot be
    /// triangulated, when the radius equals a size of the part exactly (a round that reaches
    /// the far edge of a face, or the end of an earlier round).
    /// Not tried when two selected edges bound one face from 2 × the smaller radius to
    /// 2 × `radius` apart: there the smaller radius leaves a strip at most 2 × the nudge wide,
    /// and the right feature is a full round (the error says so). One kernel call at most.
    fn nudged_fillet(
        &self,
        part: &K::Shape,
        edges: &[usize],
        radius: f64,
    ) -> Option<(K::Shape, f64)> {
        if !(radius.is_finite() && radius > 0.0) {
            return None;
        }
        let used = radius * (1.0 - NUDGE);
        let gaps = self
            .k
            .narrow_gaps(part, edges, 2.0 * radius * (1.0 + 1e-6))
            .ok()?;
        if gaps.iter().any(|g| g.distance >= 2.0 * used * (1.0 - 1e-6)) {
            return None;
        }
        NUDGES.with(|n| n.set(n.get() + 1));
        let s = self.k.fillet(part, edges, used, &self.stmt).ok()?;
        Some((s, used))
    }

    /// Error for a failed fillet of `sharp` when two of its edges bound one face less than
    /// 2 × `radius` apart (or exactly that) and the two rounds overlap there: each edge works
    /// alone, the two together fail, and the two work with 0.9 × half the gap. The narrowest
    /// such pair is named (up to [`MAX_GAP_PROBES`] pairs are tried), with the pair. `None` for
    /// a chamfer, a selection of more than [`MAX_EDGE_PROBES`] edges, or when no pair is the
    /// cause.
    fn overlapping_fillets(
        &self,
        pos: Pos,
        head: &str,
        part: &K::Shape,
        sharp: &Selection,
        op: Op,
        radius: f64,
    ) -> Option<(LangError, cad_kernel::EdgeGap)> {
        if op != Op::Fillet || sharp.indices.len() > MAX_EDGE_PROBES {
            return None;
        }
        let gap = self.overlap_pair(part, &sharp.indices, radius)?;
        let fit = gap.distance / 2.0;
        let item = |i: usize| {
            sharp
                .indices
                .iter()
                .position(|&x| x == i)
                .map(|n| describe_item(&sharp.items[n], "length"))
        };
        let (p, q) = (item(gap.edges[0])?, item(gap.edges[1])?);
        let mut lists = Lists::default();
        lists.edges("Selected", sharp);
        let e = lists.err(
            pos,
            format!(
                "{head}: each edge works alone, but the edges {p} and {q} fail together: \
                 they are {} apart on the face between them, and two rounds need 2 × radius \
                 = {} there, so they overlap.",
                short(gap.distance),
                short(2.0 * radius)
            ),
            "",
            format!(
                "Use a radius below {} for these edges, or leave one of them out of the \
                 selection (narrow it with `min_x=`... or `created_by=`) and round it alone \
                 with a smaller radius, or not at all.",
                short(fit)
            ),
        );
        Some((e, gap))
    }

    /// The narrowest pair of the edges `edges` of `part` (up to [`MAX_GAP_PROBES`] pairs
    /// less than or exactly 2 × `radius` apart) whose rounds overlap: each edge works alone,
    /// the two together fail, and the two work with 0.9 × half the gap.
    fn overlap_pair(
        &self,
        part: &K::Shape,
        edges: &[usize],
        radius: f64,
    ) -> Option<cad_kernel::EdgeGap> {
        // Up to and including 2 × radius: at exactly 2r the rounds meet over the whole face.
        let mut gaps = self
            .k
            .narrow_gaps(part, edges, 2.0 * radius * (1.0 + 1e-6))
            .ok()?;
        gaps.sort_by(|p, q| p.distance.total_cmp(&q.distance));
        let mut alone = std::collections::HashMap::new();
        let mut works_alone = |i: usize| {
            *alone
                .entry(i)
                .or_insert_with(|| self.fillet_build(part, &[i], radius).is_ok())
        };
        gaps.into_iter().take(MAX_GAP_PROBES).find(|g| {
            works_alone(g.edges[0])
                && works_alone(g.edges[1])
                && self.fillet_build(part, &g.edges, radius).is_err()
                && self
                    .fillet_build(part, &g.edges, 0.9 * g.distance / 2.0)
                    .is_ok()
        })
    }

    /// The error `e` of a failed `fillet` of `sharp` on `part` with `radius`, whose diagnosis
    /// named the cause group `first`, with the other independent cause groups of the
    /// selection: the search leaves out each group it finds and tries the rest again, for at
    /// most [`MAX_CAUSE_ROUNDS`] rounds (see [`Self::cause_groups`]). When it finds a second
    /// group, the message names every group and says whether the fillet of the rest works;
    /// when the rest works, the hint gives the selection without the groups. Else `e` as it
    /// is. Each kernel call of the search runs in a probe of `call_limit`.
    fn with_cause_groups(
        &self,
        mut e: LangError,
        part: &Rc<K::Shape>,
        sharp: &Selection,
        radius: f64,
        first: Option<CauseGroup>,
        call_limit: Duration,
    ) -> LangError {
        let Some(first) = first else {
            return e;
        };
        let probe = deadline::Probe::start(probe_limit(call_limit));
        let cap = CAUSE_BUILDS_LIMIT
            .with(Cell::get)
            .unwrap_or(MAX_CAUSE_BUILDS);
        let budget = SearchBuilds {
            done: 0,
            cap,
            refused: false,
        };
        let (groups, end) = with_cell(&CAUSE_SEARCH, Some(budget), || {
            let stopped = || {
                if probe.stopped() {
                    Some(SearchStop::Probe)
                } else if CAUSE_SEARCH.with(Cell::get).is_some_and(|s| s.refused) {
                    Some(SearchStop::Builds(cap))
                } else {
                    None
                }
            };
            self.cause_groups(part, sharp, radius, first, &stopped)
        });
        drop(probe);
        if groups.len() < 2 {
            return e;
        }
        let left: Vec<usize> = groups.iter().flat_map(|g| g.leave.clone()).collect();
        let list: Vec<String> = groups
            .iter()
            .enumerate()
            .map(|(n, g)| format!("({}) {}", n + 1, g.text))
            .collect();
        let edges = |n: usize| format!("{n} edge{}", if n == 1 { "" } else { "s" });
        let mut sentence = format!(
            " cadai left out each cause in turn and tried the rest again: this selection has \
             {} independent causes: {}.",
            groups.len(),
            list.join("; ")
        );
        sentence.push_str(&match end {
            CauseEnd::Works(rest) => format!(
                " Without the {} left out, the fillet of the other {} works (cadai ran it; \
                 the result is valid).",
                edges(left.len()),
                edges(rest)
            ),
            CauseEnd::Stopped(rounds, why) => format!(
                " cadai stopped this search after {rounds} round{}{}, before the rest of the \
                 selection worked.",
                if rounds == 1 { "" } else { "s" },
                match why {
                    SearchStop::Rounds => String::new(),
                    SearchStop::Builds(cap) =>
                        format!(" (its budget of {cap} kernel fillets is spent)"),
                    SearchStop::Probe => " (a trial fillet ran too long in the kernel)".into(),
                }
            ),
            CauseEnd::NoCause(rest) => format!(
                " Without the {} left out, the other {} still fail, and cadai found no \
                 further independent cause there.",
                edges(left.len()),
                edges(rest)
            ),
            CauseEnd::Empty => " These groups hold every selected edge.".to_string(),
        });
        // After the cause and the radius note that `with_largest_radius` puts at NOTE_AT:
        // agents read the head of the error.
        e.message = match e.message.split_once(NOTE_AT) {
            Some((cause, rest)) => format!("{}{NOTE_AT}{sentence}{rest}", cause.trim_end()),
            None => format!("{}{sentence}", e.message.trim_end()),
        };
        if let CauseEnd::Works(_) = end {
            let var = self.var_of(part).unwrap_or("part");
            let all = self.k.edges(part).unwrap_or_default();
            let out: Vec<String> = groups
                .iter()
                .flat_map(|g| leave_out_selectors(var, &all, sharp, &g.leave, &left))
                .collect();
            e.hint = format!(
                "{} To round the rest now: `{var}.fillet(<edges> - {}, {})`; then round the \
                 left-out edges in a later statement with a smaller radius, or leave them \
                 sharp.",
                e.hint.trim_end(),
                out.join(" - "),
                short(radius)
            );
        }
        e
    }

    /// The cause groups of a failed `fillet` of `sharp` on `part` with `radius`, from `first`
    /// on, and how the search ended. Each round tries the selection without the groups found
    /// so far (one kernel fillet, then the two-step and chain-by-chain ways of a failed
    /// statement); when it fails, the next group is the selected edges of the contours that
    /// OCCT reports as faulty, else a pair of edges whose rounds overlap, else the selected
    /// edges that meet the last faulty-contour group at its ends (a round that would end
    /// where such an edge stays sharp). A faulty-contour group or a pair whose edges touch the
    /// edges of an earlier group is not independent and does not count. At most
    /// [`MAX_CAUSE_ROUNDS`]
    /// rounds (a test hook may set fewer, [`with_cause_search_rounds`]). `stopped` tells why
    /// the trials can no longer be trusted (the build budget is spent, or the probe stopped a
    /// trial); then the search ends as stopped, never with a claim about the rest.
    fn cause_groups(
        &self,
        part: &K::Shape,
        sharp: &Selection,
        radius: f64,
        first: CauseGroup,
        stopped: &dyn Fn() -> Option<SearchStop>,
    ) -> (Vec<CauseGroup>, CauseEnd) {
        let k = self.k;
        let budget = CAUSE_ROUNDS_LIMIT
            .with(Cell::get)
            .unwrap_or(MAX_CAUSE_ROUNDS);
        let mut groups = vec![first];
        let mut rounds = 0;
        let end = loop {
            let rest: Vec<usize> = (0..sharp.indices.len())
                .filter(|&n| !groups.iter().any(|g| g.leave.contains(&sharp.indices[n])))
                .collect();
            if rest.is_empty() {
                break CauseEnd::Empty;
            }
            if rounds == budget {
                break CauseEnd::Stopped(rounds, SearchStop::Rounds);
            }
            if let Some(why) = stopped().or_else(|| {
                CAUSE_SEARCH
                    .with(Cell::get)
                    .filter(|s| s.done >= s.cap)
                    .map(|s| SearchStop::Builds(s.cap))
            }) {
                break CauseEnd::Stopped(rounds, why);
            }
            rounds += 1;
            CAUSE_ROUNDS.with(|n| n.set(n.get() + 1));
            let rest = Selection {
                entity: sharp.entity,
                indices: rest.iter().map(|&n| sharp.indices[n]).collect(),
                items: rest.iter().map(|&n| sharp.items[n].clone()).collect(),
            };
            let failed = match self.fillet_build(part, &rest.indices, radius) {
                Ok(_) => break CauseEnd::Works(rest.indices.len()),
                Err(e) => match stopped() {
                    Some(why) => break CauseEnd::Stopped(rounds, why),
                    None if e.is_deadline() => break CauseEnd::Stopped(rounds, SearchStop::Probe),
                    None => e,
                },
            };
            let both = [Concavity::Convex, Concavity::Concave];
            if self
                .two_steps(part, &rest, Op::Fillet, radius, &both)
                .or_else(|| self.chain_steps(part, &rest, Op::Fillet, radius))
                .is_some()
            {
                break CauseEnd::Works(rest.indices.len());
            }
            let mut faulty: Vec<usize> = failed
                .fillet_faults()
                .into_iter()
                .flat_map(|f| f.edges)
                .filter(|i| rest.indices.contains(i))
                .collect();
            faulty.sort_unstable();
            faulty.dedup();
            let next = if !faulty.is_empty() {
                let text = faulty_contours(k, part, &failed).unwrap_or_default();
                Some(CauseGroup {
                    text: format!("{FAULTY_CONTOURS_CAUSE}: {text}"),
                    named: faulty.clone(),
                    leave: faulty,
                    widen: true,
                })
            } else {
                (rest.indices.len() <= MAX_EDGE_PROBES)
                    .then(|| self.overlap_pair(part, &rest.indices, radius))
                    .flatten()
                    .and_then(|gap| pair_group(&rest, &gap))
            };
            // A group that touches an earlier one may come from leaving that one out (a round
            // that now ends where it stays sharp): not an independent cause.
            if let Some(group) = next {
                let points = |edges: &[usize]| -> Vec<[f64; 3]> {
                    edges
                        .iter()
                        .filter_map(|&i| k.edge_ends(part, i).ok())
                        .flat_map(|[a, b]| [a.point, b.point])
                        .collect()
                };
                let earlier: Vec<usize> = groups
                    .iter()
                    .flat_map(|g| g.named.iter().copied())
                    .collect();
                let earlier = points(&earlier);
                let touches = points(&group.named)
                    .iter()
                    .any(|p| earlier.iter().any(|q| same_point(*p, *q)));
                if !touches {
                    groups.push(group);
                    continue;
                }
            }
            // A stopped or refused trial of this round may have been the one that works.
            if let Some(why) = stopped() {
                break CauseEnd::Stopped(rounds, why);
            }
            // The selected edges that meet the last faulty-contour group at its ends.
            let widened = groups.iter_mut().rev().find(|g| g.widen).and_then(|g| {
                let ends = |i: usize| k.edge_ends(part, i).map(|[a, b]| [a.point, b.point]);
                let own: Vec<[f64; 3]> = g
                    .leave
                    .iter()
                    .filter_map(|&i| ends(i).ok())
                    .flatten()
                    .collect();
                let meets: Vec<usize> = (0..rest.indices.len())
                    .filter(|&n| {
                        ends(rest.indices[n]).is_ok_and(|pts| {
                            pts.iter().any(|p| own.iter().any(|q| same_point(*p, *q)))
                        })
                    })
                    .collect();
                if meets.is_empty() {
                    return None;
                }
                let s = Selection {
                    entity: sharp.entity,
                    indices: meets.iter().map(|&n| rest.indices[n]).collect(),
                    items: meets.iter().map(|&n| rest.items[n].clone()).collect(),
                };
                g.text = format!(
                    "{}, with the selected edges that meet them at their ends: {}",
                    g.text,
                    describe_items(&s, 6, false)
                );
                g.leave.extend(&s.indices);
                g.named.extend(&s.indices);
                g.widen = false;
                Some(())
            });
            if widened.is_none() {
                break CauseEnd::NoCause(rest.indices.len());
            }
        };
        (groups, end)
    }

    /// Error for a fillet or chamfer of `sharp` (it fails with `size`) whose chains end
    /// against walls (see [`Kernel::end_walls`]), e.g. a pocket rim that runs into a hub
    /// inside the pocket at an obtuse angle: OCCT cannot end the round there, or only up to
    /// a small size. Walls narrower than `size` at the end are ledges (see
    /// [`Self::ledge_at_edge_ends`]) and do not count. A selected edge at an end must fail
    /// alone (`fails_with(edges, size)`). `None` when no such wall is the cause.
    #[allow(clippy::too_many_arguments)]
    fn round_end_walls(
        &self,
        pos: Pos,
        head: &str,
        part: &K::Shape,
        sharp: &Selection,
        fails_with: &dyn Fn(&[usize], f64) -> bool,
        fname: &str,
        size_name: &str,
        size: f64,
    ) -> Option<LangError> {
        let fails = |idx: &[usize]| fails_with(idx, size);
        let ledges: Vec<usize> = self
            .k
            .end_ledges(part, &sharp.indices, size)
            .unwrap_or_default()
            .iter()
            .map(|l| l.face)
            .collect();
        let walls: Vec<EndWall> = self
            .k
            .end_walls(part, &sharp.indices)
            .ok()?
            .into_iter()
            .filter(|w| !ledges.contains(&w.face))
            .collect();
        if walls.is_empty() {
            return None;
        }
        let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|i| (p[i] - q[i]).abs() <= 1e-6);
        let at_end = sharp.indices.iter().any(|&i| {
            self.k.edge_ends(part, i).is_ok_and(|ends| {
                ends.iter()
                    .any(|e| walls.iter().any(|w| near(&e.point, &w.point)))
            }) && fails(&[i])
        });
        if !at_end {
            return None;
        }
        let faces = self.k.faces(part).ok()?;
        let mut shown: Vec<usize> = Vec::new();
        for w in &walls {
            if !shown.contains(&w.face) {
                shown.push(w.face);
            }
        }
        let mut names: Vec<String> = shown
            .iter()
            .take(4)
            .filter_map(|&f| {
                let face = faces.get(f)?;
                let radius = face
                    .radius
                    .map(|r| format!(" radius {}", short(r)))
                    .unwrap_or_default();
                let tags = if face.tags.is_empty() {
                    String::new()
                } else {
                    format!(" (tags {})", face.tags.join(", "))
                };
                let [x, y, z] = face.center.map(short);
                Some(format!(
                    "{} face{radius}{tags} centred at ({x}, {y}, {z})",
                    face.kind.name()
                ))
            })
            .collect();
        if shown.len() > 4 {
            names.push(format!("{} more", shown.len() - 4));
        }
        let mut points: Vec<[f64; 3]> = Vec::new();
        for w in &walls {
            if !points.iter().any(|p| near(p, &w.point)) {
                points.push(w.point);
            }
        }
        // The largest size that works, to 2 significant digits (bisection from a tenth).
        let mut fits = None;
        if !fails_with(&sharp.indices, size / 10.0) {
            let (mut lo, mut hi) = (size / 10.0, size);
            for _ in 0..6 {
                let mid = (lo + hi) / 2.0;
                if fails_with(&sharp.indices, mid) {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            fits = Some(round_down_2(lo));
        }
        let (limit, way) = match fits {
            Some(f) => (
                format!(
                    "a {size_name} up to {} works there, {} does not",
                    short(f),
                    short(size)
                ),
                format!(
                    "With {size_name} {} at most these edges work as they are. For the full \
                     {size_name} {}, apply",
                    short(f),
                    short(size)
                ),
            ),
            None => (
                format!("a tenth of the {size_name} fails too"),
                format!("No {size_name} helps here. Apply"),
            ),
        };
        let feature = if fname == "fillet" {
            "round"
        } else {
            "chamfer"
        };
        let op = if fname == "fillet" {
            Op::Fillet
        } else {
            Op::Chamfer
        };
        let mut lists = Lists::default();
        let corners = blocked_corners(self.k, part, sharp, op, &mut lists);
        let way = if corners.is_empty() {
            way
        } else {
            format!("{} Else: {way}", corners.trim_start())
        };
        lists.add("Walls", &names.join(", "), shown.len());
        lists.points("end", &points);
        lists.edges("Selected", sharp);
        Some(lists.err(
            pos,
            format!(
                "{head}: the selected edges are open chains, and each {feature} must end \
                 against a wall that holds none of them. There the wall meets the faces of \
                 the edges at an angle where OCCT cannot end a {fname} ({limit})."
            ),
            "This happens e.g. where a pocket rim runs into a hub or tube inside the pocket.",
            format!(
                "{way} `{fname}` before that wall exists: build the part without it (e.g. cut \
                 the pocket without the island or boss inside it, `win` without its `- \
                 circle(...)`), apply `{fname}` to these edges there (`{o} = \
                 (<edges>).{fname}({s})`), then add the wall's solid back (`{o} + \
                 cylinder(...)`); the {feature} then ends inside the added solid.",
                s = short(size),
                o = self.fresh_name("o")
            ),
        ))
    }

    /// Error for a fillet of `failing` (edges that fail alone) when they end on a face
    /// narrower than `radius` there (a ledge under a tang that overhangs a round shoulder):
    /// the round must end on that face and has no room. The edges must work with 0.9 × the
    /// narrowest width. `None` for a chamfer or when no such face is the cause.
    fn ledge_at_edge_ends(
        &self,
        pos: Pos,
        part: &K::Shape,
        failing: &Selection,
        op: Op,
        radius: f64,
    ) -> Option<LangError> {
        if op != Op::Fillet || failing.indices.is_empty() {
            return None;
        }
        let ledges = self.k.end_ledges(part, &failing.indices, radius).ok()?;
        let narrowest = ledges.iter().min_by(|p, q| p.width.total_cmp(&q.width))?;
        let fit = 0.9 * narrowest.width;
        self.k
            .fillet(part, &failing.indices, fit, &self.stmt)
            .ok()?;
        let faces = self.k.faces(part).ok()?;
        let mut shown: Vec<usize> = Vec::new();
        for l in &ledges {
            if !shown.contains(&l.face) {
                shown.push(l.face);
            }
        }
        let width_of = |f: usize| {
            ledges
                .iter()
                .filter(|l| l.face == f)
                .map(|l| l.width)
                .fold(f64::INFINITY, f64::min)
        };
        let mut places: Vec<String> = shown
            .iter()
            .take(4)
            .filter_map(|&f| {
                let face = faces.get(f)?;
                let [x, y, z] = face.center.map(short);
                Some(format!(
                    "{} face about {} wide at ({x}, {y}, {z})",
                    face.kind.name(),
                    short(width_of(f))
                ))
            })
            .collect();
        if shown.len() > 4 {
            places.push(format!("{} more", shown.len() - 4));
        }
        let mut makers: Vec<&str> = Vec::new();
        for item in &failing.items {
            for t in &item.tags {
                if t != &self.stmt && !makers.contains(&t.as_str()) {
                    makers.push(t);
                }
            }
        }
        // The hint is given only when it works: the statement that made the edges holds
        // the same edges, and they round with the full radius there.
        let first = *makers
            .iter()
            .find(|m| self.rounds_on_maker(m, failing, radius))?;
        let (faces_word, that) = if shown.len() == 1 {
            ("a narrow face", "that face")
        } else {
            ("narrow faces", "such a face")
        };
        let mut lists = Lists::default();
        lists.add("Narrow faces", &places.join(", "), shown.len());
        lists.tagged("Failing edges", failing);
        Some(lists.err(
            pos,
            format!(
                "{}: they end on {faces_word}, narrower than the radius {} there. The round \
                 must end on {that} and has no room. These edges work with radius {}.",
                fail_head("fillet", &self.stmt, failing),
                short(radius),
                short(fit)
            ),
            "Such a ledge is left where a feature overhangs the part under it (a tang that \
             reaches past a round shoulder).",
            format!(
                "Round these edges on `{first}` before it joins the part: e.g. `{first}r = \
                 {first}.fillet({first}.edges(...), {r})`, then add `{first}r` instead of \
                 `{first}`; the round then ends in the joined solid. Or make the part under it \
                 cover the overhang (a shoulder wide enough for the corners); then `fillet` \
                 again.",
                r = short(radius)
            ),
        ))
    }

    /// Error for a fillet of `sharp` whose edges cross the shallow convex `kinks` of the
    /// part (see [`shallow_kinks`]).
    fn shallow_kink_error(
        &self,
        pos: Pos,
        sharp: &Selection,
        kinks: &[ShallowKink],
        radius: f64,
    ) -> LangError {
        let mut list: Vec<String> = kinks
            .iter()
            .take(4)
            .map(|q| {
                format!(
                    "{}° at ({}, {}, {})",
                    short(q.bend),
                    short(q.point[0]),
                    short(q.point[1]),
                    short(q.point[2])
                )
            })
            .collect();
        if kinks.len() > 4 {
            list.push(format!("{} more", kinks.len() - 4));
        }
        let mut corners: Vec<(&str, [f64; 2])> = Vec::new();
        for (plane, c) in kinks.iter().filter_map(kink_corner) {
            let seen = corners
                .iter()
                .any(|(p, d)| *p == plane && (0..2).all(|j| (d[j] - c[j]).abs() <= 1e-6));
            if !seen {
                corners.push((plane, c));
            }
        }
        let round = short(2.5 * radius);
        let profile = if corners.is_empty() {
            format!(
                "`<profile>.fillet2d({round}, at=[<corner>])` at the profile corner that the \
                 extrusion turned into the kink edge"
            )
        } else {
            let mut planes: Vec<&str> = corners.iter().map(|(p, _)| *p).collect();
            planes.dedup();
            let at = corners
                .iter()
                .map(|(_, c)| format!("[{}, {}]", short(c[0]), short(c[1])))
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "`<profile>.fillet2d({round}, at=[{at}])` (corners in {} plane coordinates)",
                planes.join("/")
            )
        };
        let mut lists = Lists::default();
        lists.add("Kinks", &list.join(", "), kinks.len());
        lists.edges("Selected", sharp);
        lists.err(
            pos,
            format!(
                "{}: the selected edges cross a shallow convex kink of the part, where two \
                 faces meet at a small angle. The rounds on the two sides of such a kink \
                 cannot meet at that corner, so no radius helps.",
                fail_head("fillet", &self.stmt, sharp),
            ),
            "",
            format!(
                "Round that kink of the part first, with a radius larger than this one: in \
                 the 2D profile, {profile}, or with a `fillet` of the kink edges before the \
                 cut that makes these edges. Then `fillet` these edges again."
            ),
        )
    }

    /// Error for a fillet of `sharp` when some of its edges have a face beside them narrower
    /// than the round needs across the edge (a hub wall that ends 3 above a web, R4 junction
    /// round; a 0.641 wide pocket floor at a 75° corner, R2 rim round): the round must touch
    /// that face `radius · tan(bend / 2)` away from the edge (`radius` at a right angle) and
    /// runs off its far edge. Those edges must fail with `radius` and work with 0.9 × the
    /// largest radius that fits the narrowest face. `None` for a chamfer, a selection of more
    /// than [`MAX_EDGE_PROBES`] edges, or when no such face is the cause. When the round can
    /// be cut flush with a plane face beyond the narrow faces ([`Self::cap_cut_fillet`]),
    /// that result, with a note.
    fn narrow_side_wall(
        &self,
        pos: Pos,
        part: &K::Shape,
        sharp: &Selection,
        op: Op,
        radius: f64,
    ) -> Option<Result<K::Shape, LangError>> {
        if op != Op::Fillet || sharp.indices.len() > MAX_EDGE_PROBES {
            return None;
        }
        // Distance from each selected edge to where a ball of `radius` touches its faces;
        // `radius` when the bend is unknown.
        let bends = self.k.edge_bends(part).ok();
        let reach: Vec<f64> = sharp
            .indices
            .iter()
            .map(
                |&e| match bends.as_ref().and_then(|b| b.get(e).copied().flatten()) {
                    Some(bend) if bend > 0.0 => {
                        radius * (bend.min(MAX_REACH_BEND_DEG).to_radians() / 2.0).tan()
                    }
                    _ => radius,
                },
            )
            .collect();
        let reach_of = |edge: usize| {
            sharp
                .indices
                .iter()
                .position(|&e| e == edge)
                .map_or(radius, |n| reach[n])
        };
        let widest = reach.iter().copied().fold(radius, f64::max);
        let mut sides = self.k.side_widths(part, &sharp.indices, widest).ok()?;
        sides.retain(|s| s.width < reach_of(s.edge));
        let mut picked: Vec<usize> = (0..sharp.indices.len())
            .filter(|&n| sides.iter().any(|s| s.edge == sharp.indices[n]))
            .collect();
        // Several candidates: keep the edges that fail alone (an edge that only ends near
        // the far edge of the face, like a side line of a junction loop, rounds fine).
        if picked.len() > 1 {
            picked.retain(|&n| {
                self.k
                    .fillet(part, &sharp.indices[n..=n], radius, &self.stmt)
                    .is_err()
            });
            sides.retain(|s| picked.iter().any(|&n| sharp.indices[n] == s.edge));
        }
        // The largest radius whose round fits on the face beside an edge.
        let limit = |s: &cad_kernel::SideWidth| s.width * radius / reach_of(s.edge);
        let narrowest = sides.iter().min_by(|p, q| limit(p).total_cmp(&limit(q)))?;
        let largest = limit(narrowest);
        let fit = 0.9 * largest;
        let at_right_angle =
            |s: &cad_kernel::SideWidth| (reach_of(s.edge) - radius).abs() <= 1e-6 * radius;
        let right_angles = sides.iter().all(at_right_angle);
        let need = sides
            .iter()
            .map(|s| reach_of(s.edge))
            .fold(radius, f64::max);
        let edges = Selection {
            entity: sharp.entity,
            indices: picked.iter().map(|&n| sharp.indices[n]).collect(),
            items: picked.iter().map(|&n| sharp.items[n].clone()).collect(),
        };
        if self
            .k
            .fillet(part, &edges.indices, radius, &self.stmt)
            .is_ok()
            || self
                .k
                .fillet(part, &edges.indices, fit, &self.stmt)
                .is_err()
        {
            return None;
        }
        if let Some((s, cap)) = self.cap_cut_fillet(part, sharp, &sides, radius, need) {
            let narrowest_face = self
                .k
                .faces(part)
                .ok()
                .and_then(|f| f.get(narrowest.face).map(|x| x.kind.name()))
                .unwrap_or("side");
            self.call_notes.borrow_mut().push((
                pos.line,
                format!(
                    "fillet in `{}`: the R{} round runs past the far edge of the {} wide {} \
                     face beside the edge, so it was rounded on a part that reaches past that \
                     edge and cut flush with the {cap}",
                    self.stmt,
                    radius_text(radius),
                    short(narrowest.width),
                    narrowest_face,
                ),
            ));
            return Some(Ok(s));
        }
        let faces = self.k.faces(part).ok()?;
        let mut shown: Vec<usize> = Vec::new();
        for s in &sides {
            if !shown.contains(&s.face) {
                shown.push(s.face);
            }
        }
        let mut places: Vec<String> = shown
            .iter()
            .take(4)
            .filter_map(|&f| {
                let face = faces.get(f)?;
                let side = sides
                    .iter()
                    .filter(|s| s.face == f)
                    .min_by(|p, q| limit(p).total_cmp(&limit(q)))?;
                let [x, y, z] = side.point.map(short);
                let needs = if right_angles {
                    String::new()
                } else {
                    format!(", needs {}", short(reach_of(side.edge)))
                };
                Some(format!(
                    "{} face {} wide at ({x}, {y}, {z}){needs}",
                    face.kind.name(),
                    short(side.width)
                ))
            })
            .collect();
        if shown.len() > 4 {
            places.push(format!("{} more", shown.len() - 4));
        }
        let mut makers: Vec<&str> = Vec::new();
        for &f in &shown {
            for t in faces.get(f).map(|x| x.tags.as_slice()).unwrap_or_default() {
                if t != &self.stmt && !makers.contains(&t.as_str()) {
                    makers.push(t);
                }
            }
        }
        let them = if edges.indices.len() == 1 {
            "it"
        } else {
            "them"
        };
        let (faces_word, that) = if shown.len() == 1 {
            (format!("the face beside {them} is"), "that face")
        } else {
            (format!("faces beside {them} are"), "such a face")
        };
        let maker = match makers.first() {
            Some(m) => format!("make `{m}` (the statement that made {that}) reach"),
            None => format!("make {that} reach"),
        };
        let (needed, touch) = if right_angles {
            (
                format!("the radius {}", short(radius)),
                format!("{} away", short(radius)),
            )
        } else {
            (
                format!("the round of radius {} needs", short(radius)),
                "that far".to_string(),
            )
        };
        let mut lists = Lists::default();
        lists.add("Narrow faces", &places.join(", "), shown.len());
        lists.tagged("Failing edges", &edges);
        Some(Err(lists.err(
            pos,
            format!(
                "{}: {} with radius {r} because {faces_word} narrower than {needed} across \
                 the edge. The round must touch {that} {touch} from the edge and runs off its \
                 far edge. {} with radius {}.",
                fail_head("fillet", &self.stmt, &edges),
                if edges.indices.len() == 1 {
                    "it fails"
                } else {
                    "they fail"
                },
                if edges.indices.len() == 1 {
                    "It works"
                } else {
                    "They work"
                },
                short(fit),
                r = short(radius)
            ),
            "",
            format!(
                "Use a radius below {w}, e.g. {}. For the full radius (a round that runs over \
                 the far edge, like a SOLIDWORKS fillet that overflows), {maker} more than {n} \
                 past the edge (a taller boss, a thicker plate), `fillet` there, then cut the part back to \
                 the old face (`part - box(...)` beyond it).",
                short(fit),
                w = short(largest),
                n = short(need)
            ),
        )))
    }

    /// The fillet of the concave edges `sharp` on `part` when narrow faces beside them
    /// (`sides`) stop the round (a hub wall 3 high above a web, R4 junction round), made the
    /// way a SOLIDWORKS round overflows: every narrow face must end at a plane face, its cap
    /// (the hub top), whose outward normal points away from the edge. The part's slab under
    /// each cap is stacked beyond it until the part reaches at least `need` past the cap, the
    /// edges are rounded on that taller part, and everything beyond the cap planes within
    /// `2 · need` of the caps (the extension and the round's overflow) is cut away. `need` is
    /// the distance from an edge at which the round touches the narrow face. `None` when a
    /// narrow face has no cap, the slab is not the cap's prism, the part holds material in
    /// the cut region, or a step fails. Returns the result and the caps' text ("plane face
    /// at z = 30").
    fn cap_cut_fillet(
        &self,
        part: &K::Shape,
        sharp: &Selection,
        sides: &[cad_kernel::SideWidth],
        radius: f64,
        need: f64,
    ) -> Option<(K::Shape, String)> {
        let k = self.k;
        let concavity = k.edge_concavity(part).ok()?;
        if !sharp
            .indices
            .iter()
            .all(|&e| concavity.get(e).copied().flatten() == Some(cad_kernel::Concavity::Concave))
        {
            return None;
        }
        let faces = k.faces(part).ok()?;
        // The cap of each narrow face: a plane neighbour on the far side of the gap's
        // midpoint (at most half the width away, the midpoint inside the plane's normal).
        // Each cap with the smallest width of its narrow faces.
        let mut caps: Vec<(usize, f64)> = Vec::new();
        for s in sides {
            let tol = 1e-6 * s.width.max(1.0);
            let cap = k
                .face_neighbours(part, s.face)
                .ok()?
                .into_iter()
                .filter_map(|c| {
                    let f = faces.get(c)?;
                    let n = f.normal.filter(|_| f.kind == cad_kernel::GeomKind::Plane)?;
                    let d = dot3(n, sub3(s.point, f.center));
                    (d < -tol && d >= -(s.width / 2.0 + tol)).then_some((c, d))
                })
                .min_by(|p, q| {
                    (p.1 + s.width / 2.0)
                        .abs()
                        .total_cmp(&(q.1 + s.width / 2.0).abs())
                })?
                .0;
            match caps.iter_mut().find(|(c, _)| *c == cap) {
                Some((_, w)) => *w = w.min(s.width),
                None => caps.push((cap, s.width)),
            }
        }
        let volume = k.volume(part).ok()?;
        let mut taller: Option<K::Shape> = None;
        let mut beyond: Option<K::Shape> = None;
        for &(c, width) in &caps {
            let n = faces[c].normal?;
            let profile = k.face_profile(part, c).ok()?;
            let grown = k.offset_profile(&profile, 2.0 * need, true).ok()?;
            // The extension is the part's own slab under the cap, stacked beyond it: its
            // walls lie on the narrow faces' surfaces, so a union makes them one face with
            // them (a prism of the cap has other surfaces, which stay apart from the narrow
            // face beside a cut). The slab must be the cap's prism: the narrow faces stand
            // square to the cap, and no other material lies that close under it.
            let t = 0.9 * width;
            let under = k.extrude(&grown, scale3(n, -t)).ok()?;
            let slab = k.intersection(part, &under).ok()?;
            let cap_prism = faces[c].size * t;
            if (k.volume(&slab).ok()? - cap_prism).abs() > 1e-6 * cap_prism {
                return None;
            }
            let copies = (need / t).ceil() as usize;
            if copies > MAX_CAP_SLABS {
                return None;
            }
            for i in 1..=copies {
                let copy = k.translate(&slab, scale3(n, t * i as f64)).ok()?;
                taller = Some(k.union(taller.as_ref().unwrap_or(part), &copy).ok()?);
            }
            let mut cut = k
                .extrude(&grown, scale3(n, t * copies as f64 + 2.0 * need))
                .ok()?;
            if k.common_volume(part, &cut).ok()? > 1e-9 * volume.max(1.0) {
                return None;
            }
            // The cut faces at the cap plane replace the cap: they carry its tags.
            for tag in &faces[c].tags {
                cut = k.tagged(&cut, tag).ok()?;
            }
            beyond = Some(match beyond {
                Some(b) => k.union(&b, &cut).ok()?,
                None => cut,
            });
        }
        let taller = taller?;
        let edges = edges_on(
            k,
            part,
            &sharp.indices,
            &taller,
            Some(cad_kernel::Concavity::Concave),
        );
        if edges.len() < sharp.indices.len() {
            return None;
        }
        let rounded = k.fillet(&taller, &edges, radius, &self.stmt).ok()?;
        let out = k.difference(&rounded, &beyond?).ok()?;
        if !k.is_valid(&out).ok()? || k.volume(&out).ok()? < volume {
            return None;
        }
        let names: Vec<String> = caps
            .iter()
            .map(|&(c, _)| {
                let f = &faces[c];
                let n = f.normal.unwrap_or([0.0, 0.0, 1.0]);
                match (0..3).find(|&i| n[i].abs() > 1.0 - 1e-9) {
                    Some(i) => format!(
                        "{} face at {} = {}",
                        f.kind.name(),
                        ["x", "y", "z"][i],
                        short(f.center[i])
                    ),
                    None => {
                        let [x, y, z] = f.center.map(short);
                        format!("{} face through ({x}, {y}, {z})", f.kind.name())
                    }
                }
            })
            .collect();
        Some((out, names.join(", ")))
    }

    /// The fillet of `sharp` when each selected edge is a concave circle where a plane face
    /// square to a boss axis (a plate top) meets the boss's cylinder wall, and OCCT's fillet
    /// fails at a tangent junction (the plate sides run tangent into the boss). For each pair
    /// of plane face and wall, the round is the solid of revolution of the corner section
    /// (the `radius` square at the corner minus the disk of `radius` tangent to both faces)
    /// about the boss axis, intersected with the plane face's prism along the axis, and added
    /// to the part. Where the plane face lies inside the cylinder (the inner wall of a ring),
    /// the section lies inside too. Where a selected edge runs on tangentially into another
    /// concave edge of the plane face (a ring end into a ring wall), its round ends at their
    /// common normal plane. A plane face that ends the wall closer than `radius` beyond the
    /// plate (a hub top) cuts the round flush. `None` when an edge is of another kind, the
    /// selection holds only some of the edges between such a pair of faces, a step fails, or
    /// the result is not valid, has another solid count, or its volume is not the part's plus
    /// the rounds' (the rounds overlap the part). With `sides`, also `None` unless each plane
    /// face's boss arcs are one run of its outer loop between sides (`outline_through_axis`):
    /// the plate runs into the boss, not around it (a boss standing on a plate whose side
    /// wall it touches keeps the contact error).
    fn boss_ring_fillet(
        &self,
        part: &K::Shape,
        sharp: &Selection,
        radius: f64,
        sides: bool,
    ) -> Option<K::Shape> {
        let k = self.k;
        let faces = k.faces(part).ok()?;
        let edges = k.edges(part).ok()?;
        let concavity = k.edge_concavity(part).ok()?;
        let bounds: Vec<Vec<usize>> = (0..faces.len())
            .map(|f| k.face_edges(part, f))
            .collect::<Result<_, _>>()
            .ok()?;
        // (wall, plane face) of each selected edge.
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        let mut pair_of: Vec<(usize, usize)> = Vec::new();
        for &e in &sharp.indices {
            let pair = boss_ring_pair(&faces, &edges, &concavity, &bounds, e)?;
            pair_of.push(pair);
            if !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
        let ends: Vec<[EdgeEnd; 2]> = sharp
            .indices
            .iter()
            .map(|&e| k.edge_ends(part, e).ok())
            .collect::<Option<_>>()?;
        // Where a selected edge runs on tangentially into another concave edge of its plane
        // face (a ring end that runs into a ring wall), the plane face goes on past the end
        // along that wall: the ring ends at their common normal plane. (point, unit normal
        // toward the edge) of each such end, per pair. `None` when the edge does not lie
        // wholly on one side of that plane.
        let max_sin = RING_SIDE_ANGLE.to_radians().sin();
        let mut halves: Vec<Vec<([f64; 3], [f64; 3])>> = vec![Vec::new(); pairs.len()];
        for (i, &e) in sharp.indices.iter().enumerate() {
            let near = 1e-4 * edges[e].radius.unwrap_or(1.0).max(1.0);
            let (w, p) = pair_of[i];
            for (j, a) in ends[i].iter().enumerate() {
                let meets = bounds[p].iter().any(|&g| {
                    g != e
                        && !bounds[w].contains(&g)
                        && concavity.get(g).copied().flatten() == Some(Concavity::Concave)
                        && k.edge_ends(part, g).is_ok_and(|other| {
                            other.iter().any(|b| {
                                let d = sub3(a.point, b.point);
                                let c = cross3(unit3(a.tangent), unit3(b.tangent));
                                dot3(d, d).sqrt() <= near && dot3(c, c).sqrt() <= max_sin
                            })
                        })
                });
                if !meets {
                    continue;
                }
                let t = unit3(a.tangent);
                let n = if dot3(sub3(edges[e].center, a.point), t) >= 0.0 {
                    t
                } else {
                    scale3(t, -1.0)
                };
                if dot3(sub3(ends[i][1 - j].point, a.point), n) < -near {
                    return None;
                }
                let at = pairs.iter().position(|&p| p == pair_of[i])?;
                halves[at].push((a.point, n));
            }
        }
        // A ring rounds every edge between its two faces.
        if pairs.iter().any(|&(w, p)| {
            bounds[w]
                .iter()
                .any(|e| bounds[p].contains(e) && !sharp.indices.contains(e))
        }) {
            return None;
        }
        let volume = k.volume(part).ok()?;
        let solids = k.solids(part).ok()?.len();
        struct Cut<S> {
            plain: S,
            /// The ring with its seam turned away from the plane face.
            turned: S,
            /// The plane face's outline.
            profile: S,
            rebuilt: Option<S>,
            /// The move of the outline to the prism's base, the prism's extent.
            down: [f64; 3],
            extent: [f64; 3],
            /// The regions beyond the ends where a ring edge runs on tangentially into another
            /// concave edge of the plane face, each on its end's side of the axis.
            beyond: Vec<S>,
            /// The plane face lies inside the wall's cylinder.
            inside: bool,
        }
        let mut cuts: Vec<Cut<K::Shape>> = Vec::new();
        for (pi, &(w, p)) in pairs.iter().enumerate() {
            let wall = &faces[w];
            let boss = wall.radius?;
            // The direction in which the wall rises from the plane face.
            let up = unit3(faces[p].normal?);
            let o = wall.origin?;
            let foot = add3(o, scale3(up, dot3(sub3(faces[p].center, o), up)));
            // The plane face lies inside the wall's cylinder (a bore or the inner wall of a
            // ring) when, at the middle of one of its selected circles, a point a little toward
            // the axis lies on the face. The round's section then lies inside the cylinder.
            let i = pair_of.iter().position(|&q| q == (w, p))?;
            let across = |q: [f64; 3]| {
                let d = sub3(q, foot);
                sub3(d, scale3(up, dot3(d, up)))
            };
            // The arc's centre of mass lies on the radius through its middle; a full circle's
            // lies on the axis, and its end point is as good a place.
            let mut radial = across(edges[sharp.indices[i]].center);
            if dot3(radial, radial).sqrt() <= 1e-3 * boss {
                radial = across(ends[i][0].point);
            }
            let mid = add3(foot, scale3(unit3(radial), boss));
            let on_face = |q: [f64; 3]| {
                k.make_vertex(q).is_ok_and(|v| {
                    use cad_kernel::DistPart;
                    k.min_distance(part, DistPart::Face(p), &v, DistPart::Whole)
                        .is_ok_and(|d| d <= 1e-7 * boss.max(1.0))
                })
            };
            let probe = 1e-2 * radius.min(boss);
            let inside = on_face(add3(mid, scale3(unit3(radial), -probe)));
            if inside && (radius >= boss || on_face(add3(mid, scale3(unit3(radial), probe)))) {
                return None;
            }
            // What each end takes away: the wedge about the axis beyond its normal plane, up to
            // halfway to the nearest end of a selected edge of this pair (its own other end
            // included) in that direction. The rest of the ring belongs to the pair's other
            // edges (a wall over half a turn holds edges on both sides of the axis).
            let reach = 4.0 * (boss + radius);
            // The solid on the side of the plane through the axis toward `m`.
            let half = |m: [f64; 3]| -> Option<K::Shape> {
                let plane = Plane {
                    origin: foot,
                    x_dir: up,
                    normal: m,
                };
                let square = k
                    .make_profile(
                        &plane,
                        [-reach, -reach],
                        &[
                            Segment::Line([reach, -reach]),
                            Segment::Line([reach, reach]),
                            Segment::Line([-reach, reach]),
                            Segment::Line([-reach, -reach]),
                        ],
                    )
                    .ok()?;
                k.extrude(&square, scale3(m, reach)).ok()
            };
            let mut beyond = Vec::new();
            for &(at, n) in &halves[pi] {
                // `away`: the tangent at the end pointing away from its edge.
                let (out, away) = (unit3(across(at)), scale3(n, -1.0));
                let tau = std::f64::consts::TAU;
                let gap = (0..sharp.indices.len())
                    .filter(|&g| pair_of[g] == (w, p))
                    .flat_map(|g| ends[g].iter().map(|b| unit3(across(b.point))))
                    .map(|q| dot3(q, away).atan2(dot3(q, out)).rem_euclid(tau))
                    .filter(|&a| a > 1e-9)
                    .fold(tau, f64::min);
                let d = gap / 2.0;
                let wedge = half(away)?;
                let wedge = if d < std::f64::consts::PI {
                    // The tangent at the wedge's far plane, pointing on away from the end.
                    let t_m = add3(scale3(out, -d.sin()), scale3(away, d.cos()));
                    k.intersection(&wedge, &half(scale3(t_m, -1.0))?).ok()?
                } else {
                    wedge
                };
                beyond.push(wedge);
            }
            let least = (0..3)
                .min_by(|&i, &j| up[i].abs().total_cmp(&up[j].abs()))
                .unwrap_or(0);
            let mut other = [0.0; 3];
            other[least] = 1.0;
            // The ring with its seam (the section) in direction `x_dir` from the axis.
            let ring = |x_dir: [f64; 3]| -> Option<K::Shape> {
                // Local (radial, along `up`) coordinates.
                let plane = Plane {
                    origin: foot,
                    x_dir,
                    normal: cross3(x_dir, up),
                };
                // Toward the plane face: outward from a boss, inward in a bore.
                let s = if inside { -1.0 } else { 1.0 };
                let d = radius * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
                let section = k
                    .make_profile(
                        &plane,
                        [boss, 0.0],
                        &[
                            Segment::Line([boss + s * radius, 0.0]),
                            Segment::Arc {
                                through: [boss + s * d, d],
                                to: [boss, radius],
                            },
                            Segment::Line([boss, 0.0]),
                        ],
                    )
                    .ok()?;
                k.revolve(&section, foot, up, 360.0).ok()
            };
            let plain = ring(unit3(cross3(up, other)))?;
            // The retry's seam lies opposite the plane face, away from the plate sides: the
            // plain seam can lie at a tangent point (it does in the 2008 hub), and with a side
            // 1e-9 or 1e-7 off tangency the clip there loses material.
            let away = sub3(foot, faces[p].center);
            let away = sub3(away, scale3(up, dot3(away, up)));
            let turned = if dot3(away, away).sqrt() > 1e-7 * boss {
                ring(unit3(away))?
            } else {
                ring(unit3(cross3(up, other)))?
            };
            // A plane face that ends the wall within `radius` (a hub top) cuts the ring.
            let tol = 1e-7 * radius;
            let height = k
                .face_neighbours(part, w)
                .ok()?
                .into_iter()
                .filter_map(|c| {
                    let f = &faces[c];
                    let n = f.normal.filter(|_| f.kind == cad_kernel::GeomKind::Plane)?;
                    let s = dot3(sub3(f.center, foot), up);
                    (dot3(n, up) > 1.0 - 1e-9 && s > tol && s < radius - tol).then_some(s)
                })
                .fold(radius, f64::min);
            let profile = k.face_profile(part, p).ok()?;
            let arcs: Vec<usize> = bounds[p]
                .iter()
                .copied()
                .filter(|e| bounds[w].contains(e))
                .collect();
            // The rebuilt outline adds a region inside the boss circle, where a ring inside
            // the cylinder has its material: none there.
            let rebuilt = if inside {
                None
            } else {
                outline_through_axis(k, part, &bounds[p], &arcs, &edges, foot, up, boss + radius)
            };
            cuts.push(Cut {
                plain,
                turned,
                profile,
                rebuilt,
                down: scale3(up, -radius),
                extent: scale3(up, radius + height),
                beyond,
                inside,
            });
        }
        // The rounds clipped by the prisms of the plane faces' outlines, or of the outlines
        // rebuilt through the boss axis (`outline_through_axis`). With `split`, the clip
        // splits the closed faces along their seams first (`BooleanRetry::SplitSeams`).
        let rounds = |rebuilt: bool, split: bool| -> Option<K::Shape> {
            let mut out: Option<K::Shape> = None;
            let mut added = 0.0;
            let mut area = 0.0;
            for cut in &cuts {
                // A ring inside its cylinder has no rebuilt outline and keeps the face's.
                let (ring, outline) = match (rebuilt, &cut.rebuilt) {
                    (true, Some(o)) => (&cut.turned, o),
                    (true, None) if cut.inside => (&cut.turned, &cut.profile),
                    (true, None) => return None,
                    _ => (&cut.plain, &cut.profile),
                };
                let below = k.translate(outline, cut.down).ok()?;
                let prism = k.extrude(&below, cut.extent).ok()?;
                // The clip's top lies in the plane face, and the union below merges it into
                // that face: only the union's faces must triangulate.
                let piece = k.piece_boolean(
                    BooleanOp::Intersection,
                    ring,
                    &prism,
                    split.then_some(BooleanRetry::SplitSeams),
                );
                let piece = cut
                    .beyond
                    .iter()
                    .try_fold(piece.ok()?, |piece, b| k.difference(&piece, b).ok())?;
                let m = k.metrics(&piece).ok()?;
                if m.volume <= 1e-9 * volume {
                    return None;
                }
                added += m.volume;
                area += m.area;
                let piece = k.tagged(&piece, &self.stmt).ok()?;
                out = Some(k.union(out.as_ref().unwrap_or(part), &piece).ok()?);
            }
            let out = out?;
            let expected = volume + added;
            // A vertex or edge of the part with tolerance t lets the faces at it lie up to t
            // off their surfaces (a side that misses tangency by t, absorbed by the vertex
            // where it meets the boss arc: the part measures ~200·t short at the 2008 hub),
            // so the volumes where the rounds meet the part are uncertain by t × their area.
            // Only the retry allows it; the plain run keeps the exact check.
            let slack = if rebuilt {
                1e-7 * expected + k.max_tolerance(part).ok()? * area
            } else {
                1e-7 * expected
            };
            (k.is_valid(&out).ok()?
                && k.solids(&out).ok()?.len() == solids
                && (k.volume(&out).ok()? - expected).abs() <= slack)
                .then_some(out)
        };
        // A plate side that misses tangency by a rounding error (a tangent point written
        // with 5 decimals: about 1e-6 off) meets the boss arc of the plane face at a vertex
        // whose tolerance absorbed the miss. The clip at that vertex loses material, and the
        // volume check refuses the result. The rebuilt outline has no such vertex: the
        // side ends at its own end point and turns there to the boss axis.
        // There is no tangency tolerance to pick: a side counts as running into the boss
        // whenever the rings, clipped either way, pass the checks above. Covered: sides off
        // tangency by 1e-9 … 1e-4 outward and 1e-6 inward (5- and 9-decimal tangent points;
        // tests in `boss_ring_near_tangent.rs`), 1e-3 and 3e-3 tried by hand. A side off by
        // 1e-2 or more meets the boss at a clear step face, and the plain run works there.
        if sides && cuts.iter().any(|c| c.rebuilt.is_none()) {
            return None;
        }
        // OCCT can find no overlap of a ring and a prism that holds most of it (the 2013 part
        // once another boss's top is flush with the plate top: the plate face's edges then
        // come from that union, and the clip is empty on both outlines). Splitting the
        // closed faces along their seams gives the clip; the rebuilt outline goes first, as
        // the near-tangent sides that need it are the common case there.
        rounds(false, false)
            .or_else(|| rounds(true, false))
            .or_else(|| rounds(true, true))
            .or_else(|| rounds(false, true))
    }

    /// The selected edges of `sharp` split for `rings_after_rest`, as indices into the
    /// part's edges. `rings`: the concave circles between a boss wall and a plane face
    /// square to its axis (`boss_ring_pair`) where a side of that plane face runs tangent
    /// into the boss: another edge of the face ends at a vertex of the circle with a tangent
    /// within [`RING_SIDE_ANGLE`] of the circle's; every selected edge between the same wall
    /// and a plane face at the same height joins them. `seams`: selected lines on the
    /// cylinder of such a wall that start at a ring vertex, where a side that misses tangency
    /// by a rounding error meets the wall (faces that bend by at most [`RING_SIDE_ANGLE`], or
    /// a plane strip narrower than 1e-3 of the boss radius between them). `rest`: the other
    /// selected edges. `None` when no edge or every edge is a ring edge.
    fn ring_split(&self, part: &K::Shape, sharp: &Selection) -> Option<RingSplit> {
        let k = self.k;
        let faces = k.faces(part).ok()?;
        let edges = k.edges(part).ok()?;
        let concavity = k.edge_concavity(part).ok()?;
        let bounds: Vec<Vec<usize>> = (0..faces.len())
            .map(|f| k.face_edges(part, f))
            .collect::<Result<_, _>>()
            .ok()?;
        let pair_of: Vec<Option<(usize, usize)>> = sharp
            .indices
            .iter()
            .map(|&e| boss_ring_pair(&faces, &edges, &concavity, &bounds, e))
            .collect();
        let max_sin = RING_SIDE_ANGLE.to_radians().sin();
        let tangent_side = |e: usize, (w, p): (usize, usize)| {
            let Ok(ends) = k.edge_ends(part, e) else {
                return false;
            };
            // Ends of neighbour edges meet within the tolerance of their vertex, far below
            // this.
            let near = 1e-4 * edges[e].radius.unwrap_or(1.0).max(1.0);
            bounds[p]
                .iter()
                .filter(|g| !bounds[w].contains(g))
                .any(|&g| {
                    k.edge_ends(part, g).is_ok_and(|other| {
                        ends.iter().any(|a| {
                            other.iter().any(|b| {
                                let d = sub3(a.point, b.point);
                                let c = cross3(unit3(a.tangent), unit3(b.tangent));
                                dot3(d, d).sqrt() <= near && dot3(c, c).sqrt() <= max_sin
                            })
                        })
                    })
                })
        };
        let mut tangent: Vec<(usize, usize)> = Vec::new();
        for (i, &e) in sharp.indices.iter().enumerate() {
            if let Some(pair) = pair_of[i] {
                if !tangent.contains(&pair) && tangent_side(e, pair) {
                    tangent.push(pair);
                }
            }
        }
        // A ring about the same wall at the same height (a rim top that a pocket splits into
        // several faces) is part of the same round.
        let same_ring = |(w, p): (usize, usize)| {
            tangent.iter().any(|&(tw, tp)| {
                let (Some(axis), Some(r)) = (faces[w].axis, faces[w].radius) else {
                    return false;
                };
                tw == w
                    && dot3(sub3(faces[p].center, faces[tp].center), unit3(axis)).abs() <= 1e-7 * r
            })
        };
        #[allow(clippy::type_complexity)]
        let (rings, others): (Vec<(usize, &usize)>, Vec<(usize, &usize)>) = sharp
            .indices
            .iter()
            .enumerate()
            .partition(|&(i, _)| pair_of[i].is_some_and(same_ring));
        let rings: Vec<usize> = rings.into_iter().map(|(_, &e)| e).collect();
        if rings.is_empty() || rings.len() == sharp.indices.len() {
            return None;
        }
        let bends = k.edge_bends(part).ok()?;
        let ring_ends: Vec<[f64; 3]> = rings
            .iter()
            .filter_map(|&e| k.edge_ends(part, e).ok())
            .flat_map(|[a, b]| [a.point, b.point])
            .collect();
        let walls: Vec<usize> = tangent.iter().map(|&(w, _)| w).collect();
        // A face on the cylinder of a ring wall (the wall below a rim can be another face).
        let on_wall = |f: usize| {
            let c = &faces[f];
            walls.iter().any(|&w| {
                let w = &faces[w];
                let (Some(r), Some(axis), Some(o), Some(s), Some(t), Some(q)) =
                    (w.radius, w.axis, w.origin, c.radius, c.axis, c.origin)
                else {
                    return false;
                };
                let off = sub3(q, o);
                let across = sub3(off, scale3(unit3(axis), dot3(off, unit3(axis))));
                c.kind == cad_kernel::GeomKind::Cylinder
                    && (r - s).abs() <= 1e-7 * r
                    && 1.0 - dot3(unit3(axis), unit3(t)).abs() <= 1e-9
                    && dot3(across, across).sqrt() <= 1e-7 * r
            })
        };
        // A seam: a line on a ring wall that starts at a ring vertex, where the side meets
        // the wall with faces that bend by at most `RING_SIDE_ANGLE`, or with a plane strip
        // narrower than 1e-3 of the boss radius between them (a side that misses tangency
        // by a rounding error).
        let seam = |e: usize| {
            let line = &edges[e];
            let on: Vec<usize> = (0..faces.len())
                .filter(|&f| bounds[f].contains(&e))
                .collect();
            let [f, g] = on[..] else {
                return false;
            };
            let (wall, other) = if on_wall(f) {
                (f, g)
            } else if on_wall(g) {
                (g, f)
            } else {
                return false;
            };
            let r = faces[wall].radius.unwrap_or(1.0);
            let near = 1e-4 * r.max(1.0);
            let at_ring = k.edge_ends(part, e).is_ok_and(|ends| {
                ends.iter().any(|a| {
                    ring_ends.iter().any(|&b| {
                        let d = sub3(a.point, b);
                        dot3(d, d).sqrt() <= near
                    })
                })
            });
            let flat = bends
                .get(e)
                .copied()
                .flatten()
                .is_some_and(|b| b <= RING_SIDE_ANGLE);
            let strip = faces[other].kind == cad_kernel::GeomKind::Plane
                && faces[other].size <= 1e-3 * r * line.size;
            line.kind == cad_kernel::GeomKind::Line && at_ring && (flat || strip)
        };
        let (seams, rest): (Vec<usize>, Vec<usize>) =
            others.into_iter().map(|(_, &e)| e).partition(|&e| seam(e));
        Some(RingSplit { rings, seams, rest })
    }

    /// The ring round (`boss_ring_fillet`) on `first` of the edges `rings` of `part`, found
    /// on `first` again by their circle (radius, axis, centre; concave), except the parts of
    /// unselected edges of `part` on that circle. `None` when none is found or the ring round
    /// refuses.
    fn rings_on(
        &self,
        part: &K::Shape,
        first: &K::Shape,
        rings: &[usize],
        entity: Entity,
        radius: f64,
        sides: bool,
    ) -> Option<K::Shape> {
        let k = self.k;
        let before = k.edges(part).ok()?;
        let after = k.edges(first).ok()?;
        let concavity = k.edge_concavity(first).ok()?;
        let same_circle = |c: &SubShape, e: &SubShape| {
            let (Some(r), Some(axis), Some(o)) = (c.radius, c.axis, c.origin) else {
                return false;
            };
            let (Some(s), Some(t), Some(q)) = (e.radius, e.axis, e.origin) else {
                return false;
            };
            let d = sub3(o, q);
            e.kind == cad_kernel::GeomKind::Circle
                && (r - s).abs() <= 1e-7 * r
                && 1.0 - dot3(unit3(axis), unit3(t)).abs() <= 1e-9
                && dot3(d, d).sqrt() <= 1e-7 * r
        };
        // The point of an arc on its circle at the middle of the arc (toward its centre of
        // mass; for a full circle, toward its first end).
        let middle = |s: &K::Shape, i: usize, e: &SubShape| -> Option<[f64; 3]> {
            let (r, axis, o) = (e.radius?, unit3(e.axis?), e.origin?);
            let across = |p: [f64; 3]| {
                let d = sub3(p, o);
                sub3(d, scale3(axis, dot3(d, axis)))
            };
            let mut d = across(e.center);
            if dot3(d, d).sqrt() <= 1e-3 * r {
                d = across(k.edge_ends(s, i).ok()?[0].point);
            }
            Some(add3(o, scale3(unit3(d), r)))
        };
        let lies_on = |s: &K::Shape, i: usize, p: [f64; 3], tol: f64| {
            use cad_kernel::DistPart;
            k.make_vertex(p).is_ok_and(|v| {
                k.min_distance(s, DistPart::Edge(i), &v, DistPart::Whole)
                    .is_ok_and(|d| d <= tol)
            })
        };
        // A concave edge of `first` on a ring's circle, unless it is a part of a concave edge
        // of `part` on that circle that is not a ring edge (an unselected edge between the
        // same faces): the ring edges as the first round left them, and the pieces of the
        // ring circle that the first round made (the top of a concave round next to the wall,
        // on a smooth seam of the wall or on no edge of `part`).
        let kinds = k.edge_concavity(part).ok()?;
        let unselected = |i: usize| {
            let Some(p) = middle(first, i, &after[i]) else {
                return true;
            };
            let tol = 1e-6 * after[i].radius.unwrap_or(1.0).max(1.0);
            (0..before.len()).any(|j| {
                !rings.contains(&j)
                    && kinds.get(j).copied().flatten() == Some(Concavity::Concave)
                    && same_circle(&before[j], &after[i])
                    && lies_on(part, j, p, tol)
            })
        };
        let found: Vec<usize> = (0..after.len())
            .filter(|&i| concavity.get(i).copied().flatten() == Some(Concavity::Concave))
            .filter(|&i| {
                rings
                    .iter()
                    .any(|&r| before.get(r).is_some_and(|c| same_circle(c, &after[i])))
            })
            .filter(|&i| !unselected(i))
            .collect();
        if found.is_empty() {
            return None;
        }
        let rings = Selection {
            entity,
            items: found.iter().map(|&i| after[i].clone()).collect(),
            indices: found,
        };
        self.boss_ring_fillet(first, &rings, radius, sides)
    }

    /// The fillet of a selection that holds boss-ring edges where the plate sides run
    /// tangent into a boss wall and other edges (`ring_split`): the other edges first, by
    /// the whole `fillet` of this call on them alone (OCCT and every fallback), then the
    /// ring edges, found again on that result by their circle, by `boss_ring_fillet`. The
    /// seam lines of near-tangent sides are left as they are. `None` when the selection has
    /// no such split or the rings fail on the result; `Some(Err)` with the error of the other
    /// edges when they fail (no partial result).
    fn rings_after_rest(
        &self,
        a: &Args<K::Shape>,
        part: &Rc<K::Shape>,
        sharp: &Selection,
        radius: f64,
        sides: bool,
    ) -> Option<Result<K::Shape, LangError>> {
        let split = self.ring_split(part, sharp)?;
        // Notes of the step on the other edges stay only if the rings work on its result.
        let notes = self.call_notes.borrow().len();
        let unchecked = self.unchecked.borrow().len();
        let first = if split.rest.is_empty() {
            Rc::clone(part)
        } else {
            let items = split
                .rest
                .iter()
                .map(|e| {
                    let i = sharp.indices.iter().position(|x| x == e)?;
                    Some(sharp.items[i].clone())
                })
                .collect::<Option<Vec<_>>>()?;
            let rest = Selection {
                entity: sharp.entity,
                indices: split.rest.clone(),
                items,
            };
            let mut slots = a.slots.clone();
            let pos = slots.get(1)?.as_ref()?.1;
            slots[1] = Some((Value::Selection(Rc::new(rest), Rc::clone(part)), pos));
            let args = Args {
                b: a.b,
                slots,
                call: a.call,
            };
            // The call echoes and records the whole selection, not this step.
            let echoes = self.echoes.borrow().len();
            let rounds = self.rounds.borrow().len();
            let out = self.apply(Op::Fillet, &args);
            self.echoes.borrow_mut().truncate(echoes);
            self.rounds.borrow_mut().truncate(rounds);
            match out {
                Ok(Value::Shape(s)) => s,
                Ok(_) => return None,
                Err(e) => {
                    let e = self.with_largest_radius(&args, e);
                    self.radius_noted.set(true);
                    return Some(Err(e));
                }
            }
        };
        let Some(out) = self.rings_on(part, &first, &split.rings, sharp.entity, radius, sides)
        else {
            self.call_notes.borrow_mut().truncate(notes);
            self.unchecked.borrow_mut().truncate(unchecked);
            return None;
        };
        let seams = if split.seams.is_empty() {
            String::new()
        } else {
            format!(
                "; the {} lines where a plate side that misses tangency by a rounding error \
                 meets the boss wall were left as they are",
                split.seams.len()
            )
        };
        let rings = format!(
            "the {} boss-ring edges were made as rings about the boss axis",
            split.rings.len()
        );
        let made = if split.rest.is_empty() {
            rings
        } else {
            format!(
                "the other {} edges were rounded first, then {rings} on that result",
                split.rest.len()
            )
        };
        self.call_notes.borrow_mut().push((
            a.call.line,
            format!(
                "fillet in `{}`: the plate sides run tangent into the boss wall there; {made}, \
                 clipped to the outline of the plane face{seams}",
                self.stmt
            ),
        ));
        Some(Ok(out))
    }

    /// True when the shape bound to `name` holds an edge like each edge of `edges` (same
    /// kind, length and centre) and those edges round there with `radius`.
    fn rounds_on_maker(&self, name: &str, edges: &Selection, radius: f64) -> bool {
        let Some((_, Value::Shape(shape))) = self.env.iter().find(|(n, _)| n == name) else {
            return false;
        };
        let Ok(own) = self.k.edges(shape) else {
            return false;
        };
        let mut idx = Vec::new();
        for item in &edges.items {
            let tol = 1e-6 * item.size.max(1.0);
            let same = |e: &cad_kernel::SubShape| {
                e.kind == item.kind && (e.size - item.size).abs() <= tol && {
                    let d = sub3(e.center, item.center);
                    dot3(d, d).sqrt() <= tol
                }
            };
            match own.iter().position(same) {
                Some(i) => idx.push(i),
                None => return false,
            }
        }
        self.k.fillet(shape, &idx, radius, "").is_ok()
    }

    /// The limit shape of a fillet of `sharp` with `radius` that failed, when the selection
    /// holds both long edges of planar faces exactly 2·`radius` wide: each such face (its
    /// other selected edges are concave edges at its ends, where it meets other material; its
    /// side faces are parallel planes facing away from each other, or coaxial cylinders 2·`radius`
    /// apart with the face through their axis, so its full round has radius `radius`, along
    /// the selected edges) replaced by its full round, then the other selected edges and the
    /// round's edges on the faces past the selected end edges filleted on that result (at the
    /// T207 nudged radius when the exact one fails). With the note that says so. `None` when
    /// there is no such face or a step fails.
    fn full_round_limit(
        &self,
        a: &Args<K::Shape>,
        part: &K::Shape,
        sharp: &Selection,
        radius: f64,
    ) -> Option<(K::Shape, String)> {
        let k = self.k;
        let all = k.faces(part).ok()?;
        let tol = 1e-6 * (2.0 * radius).max(1.0);
        let mut used: Vec<usize> = Vec::new();
        let mut faces = Selection {
            entity: Entity::Face,
            indices: Vec::new(),
            items: Vec::new(),
        };
        let mut pairs = Vec::new();
        // Per rounded face: a point on the round's axis, the axis direction, and the faces
        // past its selected concave end edges.
        let mut rounds: Vec<([f64; 3], [f64; 3], Vec<cad_kernel::SubShape>)> = Vec::new();
        let kinds = k.edge_concavity(part).unwrap_or_default();
        let concave =
            |i: usize| kinds.get(sharp.indices[i]).copied().flatten() == Some(Concavity::Concave);
        for (f, face) in all.iter().enumerate() {
            if flat_face(face).is_none() {
                continue;
            }
            let bound = k.face_edges(part, f).ok()?;
            let on: Vec<usize> = (0..sharp.indices.len())
                .filter(|&i| bound.contains(&sharp.indices[i]))
                .collect();
            // Concave selected edges are the face's ends against other material; the round
            // replaces them, and its own edges there are filleted after it.
            let (ends, pair): (Vec<usize>, Vec<usize>) = on.into_iter().partition(|&i| concave(i));
            let [i, j] = pair[..] else {
                continue;
            };
            let (p, q) = (&sharp.items[i], &sharp.items[j]);
            let line = |e: &cad_kernel::SubShape| e.kind == cad_kernel::GeomKind::Line;
            let (Some(d), Some(e)) = (p.direction, q.direction) else {
                continue;
            };
            if !line(p) || !line(q) || dot3(d, e).abs() < 1.0 - 1e-9 {
                continue;
            }
            let v = sub3(q.center, p.center);
            let across = sub3(v, scale3(d, dot3(v, d)));
            if (dot3(across, across).sqrt() - 2.0 * radius).abs() > tol {
                continue;
            }
            // The side pair must run along the selected edges: a face 2R wide both ways (a
            // square top) can have its round picked across the other two edges.
            let planar = match self.round_sides(part, f, &all) {
                Ok(Ok(sides))
                    if !sides.concave
                        && dot3(sides.across, d).abs() <= 1e-9
                        && sides.sin_draft.abs() <= 1e-9
                        && (sides.width - 2.0 * radius).abs() <= tol =>
                {
                    Some(sub3(sides.middle, scale3(sides.normal, radius)))
                }
                _ => None,
            };
            // Else the radial end of a tube wall 2R thick, the edges along the tube axis (a
            // window end in a tube can also read as a slot end across the window).
            let round_axis = match planar {
                Some(p) => p,
                None => match self.coaxial_sides(part, f, &all) {
                    Ok(Some(sides))
                        if dot3(sides.axis, d).abs() > 1.0 - 1e-9
                            && (sides.radius() - radius).abs() <= tol =>
                    {
                        sides.round_axis_point()
                    }
                    _ => continue,
                },
            };
            // An end edge runs across the face, not along it; the face past it is where the
            // round's new edge lies.
            let mut end_faces = Vec::new();
            for &x in &ends {
                let along = sharp.items[x]
                    .direction
                    .is_some_and(|e| dot3(d, e).abs() > 1.0 - 1e-9);
                if along {
                    return None;
                }
                let edge = sharp.indices[x];
                let g = (0..all.len())
                    .filter(|&g| g != f)
                    .find(|&g| k.face_edges(part, g).is_ok_and(|b| b.contains(&edge)))?;
                end_faces.push(all[g].clone());
            }
            if [i, j].iter().chain(&ends).any(|x| used.contains(x)) {
                return None;
            }
            used.extend([i, j]);
            used.extend(&ends);
            rounds.push((round_axis, d, end_faces));
            pairs.push(edges_text(p, q));
            faces.indices.push(f);
            faces.items.push(face.clone());
        }
        if faces.indices.is_empty() {
            return None;
        }
        let along: Vec<[f64; 3]> = rounds.iter().map(|r| r.1).collect();
        let rounded = self
            .full_round_faces(a, part, &faces, a.call, &along)
            .ok()?;
        let solids = |s: &K::Shape| k.metrics(s).ok().map(|m| m.solids);
        if solids(&rounded)? > solids(part)? {
            return None;
        }
        // The other selected edges, found again on the rounded part: the same edge (same kind,
        // length and centre), or the part of it that the round left (a line or circle edge
        // that ran up a side face to the round's end).
        let now = k.edges(&rounded).ok()?;
        let rest = (0..sharp.indices.len())
            .filter(|i| !used.contains(i))
            .map(|i| {
                let item = &sharp.items[i];
                let tol = 1e-6 * item.size.max(1.0);
                now.iter()
                    .position(|e| {
                        let d = sub3(e.center, item.center);
                        e.kind == item.kind
                            && (e.size - item.size).abs() <= tol
                            && dot3(d, d).sqrt() <= tol
                    })
                    .or_else(|| {
                        let left: Vec<usize> = (0..now.len())
                            .filter(|&n| edge_piece_of(&now[n], item))
                            .collect();
                        match left[..] {
                            [n] => Some(n),
                            _ => None,
                        }
                    })
            })
            .collect::<Option<Vec<usize>>>()?;
        let made = self.round_end_edges(&rounded, &rounds, radius)?;
        let mut again = rest.clone();
        again.extend(made.iter().filter(|e| !rest.contains(e)));
        // The fillet after the round may meet the same exact-radius limits as any other
        // (T207): a round that reaches exactly the edge of a face takes the nudged radius.
        let (out, nudged) = if again.is_empty() {
            (rounded, None)
        } else {
            match k.fillet(&rounded, &again, radius, &self.stmt) {
                Ok(s) => (s, None),
                Err(_) => {
                    let (s, used) = self.nudged_fillet(&rounded, &again, radius)?;
                    (s, Some(used))
                }
            }
        };
        let note = format!(
            "fillet in `{}`: the {} are {} apart, twice the radius, so the two rounds use up \
             the face between them; made as the full round (radius {}) of the face {}{}",
            self.stmt,
            pairs.join("; the "),
            short(2.0 * radius),
            short(radius),
            faces
                .items
                .iter()
                .map(|f| describe_item(f, "area"))
                .collect::<Vec<_>>()
                .join(" and the "),
            {
                let plural = |n: usize| if n == 1 { "" } else { "s" };
                let mut then = Vec::new();
                if !rest.is_empty() {
                    then.push(format!(
                        "the other {} edge{}",
                        rest.len(),
                        plural(rest.len())
                    ));
                }
                if !made.is_empty() {
                    let ends = used.len() - 2 * faces.indices.len();
                    then.push(format!(
                        "the {} edge{} where the round meets the face{} past the selected end \
                         edge{}",
                        made.len(),
                        plural(made.len()),
                        plural(ends),
                        plural(ends)
                    ));
                }
                let at = match nudged {
                    Some(used) => format!(
                        " as R{} (OCCT fails at exactly R{})",
                        radius_text(used),
                        radius_text(radius)
                    ),
                    None => String::new(),
                };
                if then.is_empty() {
                    String::new()
                } else {
                    format!(", then {} rounded on that result{at}", then.join(" and "))
                }
            }
        );
        Some((out, note))
    }

    /// The edges of `rounded` (the part after its full rounds) where each round meets the
    /// faces past its selected concave end edges: edges shared by a round face (a cylinder of
    /// radius `radius` about the axis through `rounds[i].0` along `rounds[i].1`) and a face
    /// on the same surface as an end face. `None` when an end face has no such edge.
    fn round_end_edges(
        &self,
        rounded: &K::Shape,
        rounds: &[([f64; 3], [f64; 3], Vec<cad_kernel::SubShape>)],
        radius: f64,
    ) -> Option<Vec<usize>> {
        let k = self.k;
        if rounds.iter().all(|r| r.2.is_empty()) {
            return Some(Vec::new());
        }
        let now = k.faces(rounded).ok()?;
        let tol = 1e-6 * radius.max(1.0);
        // Distance of `x` from the line through `o` along the unit `d`.
        let off_line = |x: [f64; 3], o: [f64; 3], d: [f64; 3]| {
            let v = sub3(x, o);
            let w = sub3(v, scale3(d, dot3(v, d)));
            dot3(w, w).sqrt()
        };
        let same_surface = |a: &cad_kernel::SubShape, b: &cad_kernel::SubShape| {
            if a.kind != b.kind {
                return false;
            }
            let scale = 1.0 + dot3(a.center, a.center).sqrt();
            match a.kind {
                cad_kernel::GeomKind::Plane => match (flat_face(a), flat_face(b)) {
                    (Some(p), Some(q)) => {
                        dot3(p.normal, q.normal) > 1.0 - 1e-9
                            && (p.offset - q.offset).abs() <= 1e-7 * scale
                    }
                    _ => false,
                },
                cad_kernel::GeomKind::Cylinder => match (a.axis, a.origin, a.radius, b) {
                    (Some(d), Some(o), Some(r), b) => {
                        b.radius.is_some_and(|s| (s - r).abs() <= 1e-7 * r.max(1.0))
                            && b.axis.is_some_and(|e| dot3(d, e).abs() > 1.0 - 1e-9)
                            && b.origin.is_some_and(|p| off_line(p, o, d) <= 1e-7 * scale)
                    }
                    _ => false,
                },
                _ => false,
            }
        };
        let mut made = Vec::new();
        for (point, d, ends) in rounds {
            let round_faces: Vec<usize> = (0..now.len())
                .filter(|&g| {
                    let s = &now[g];
                    s.kind == cad_kernel::GeomKind::Cylinder
                        && s.radius.is_some_and(|r| (r - radius).abs() <= tol)
                        && s.axis.is_some_and(|e| dot3(*d, e).abs() > 1.0 - 1e-9)
                        && s.origin.is_some_and(|o| off_line(o, *point, *d) <= tol)
                })
                .collect();
            let round_edges: Vec<usize> = round_faces
                .iter()
                .map(|&g| k.face_edges(rounded, g).ok())
                .collect::<Option<Vec<_>>>()?
                .concat();
            for end in ends {
                let mut found = false;
                for g in (0..now.len()).filter(|&g| same_surface(end, &now[g])) {
                    for e in k.face_edges(rounded, g).ok()? {
                        if round_edges.contains(&e) {
                            found = true;
                            if !made.contains(&e) {
                                made.push(e);
                            }
                        }
                    }
                }
                if !found {
                    return None;
                }
            }
        }
        Some(made)
    }

    /// True when a planar face of `part` holds the two parallel line edges `p` and `q`
    /// (centres, common direction `d`) and `full_round` can round it.
    fn full_round_face_between(
        &self,
        part: &K::Shape,
        p: [f64; 3],
        q: [f64; 3],
        d: [f64; 3],
    ) -> bool {
        let Ok(all) = self.k.faces(part) else {
            return false;
        };
        let across = sub3(q, p);
        (0..all.len()).any(|i| {
            let Some(f) = flat_face(&all[i]) else {
                return false;
            };
            let on = |x: [f64; 3]| {
                (dot3(f.normal, x) - f.offset).abs() <= 1e-6 * (1.0 + dot3(x, x).sqrt())
            };
            dot3(f.normal, d).abs() < 1e-7
                && dot3(f.normal, across).abs() <= 1e-6 * (1.0 + dot3(across, across).sqrt())
                && on(p)
                && on(q)
                && matches!(self.round_sides(part, i, &all), Ok(Ok(_)))
        })
    }

    /// `full_round(part, faces)`: each face is replaced by a round tangent to the face at its
    /// middle and to its two side faces: radius w/2 for parallel sides (w = the face width),
    /// (w/2)·cos α / (1 − sin α) for sides drafted by α. Built as part − (S − C): S is the
    /// slab between the side planes from the face down to the tangent points, clipped by the
    /// face's other neighbours (its ends: half-spaces of planes, solid cylinders); C is the
    /// round's cylinder, tagged with the statement name. A slot end (sides facing each other) is built as
    /// part + (S − C), with S in front of the face, in the slot.
    ///
    /// Several faces: the one-face form applied in turn, in selection order, each on the part
    /// rounded so far (so its checks see side faces that an earlier round shortened). Selected
    /// faces must not share an edge.
    fn full_round(&self, a: &Args<K::Shape>) -> Result<Value<K::Shape>, LangError> {
        let part = a.shape(0)?;
        let (faces, src, faces_pos) = a.faces(1)?;
        self.same_part("full_round", &part, &src, faces_pos)?;
        self.echo("full_round", &faces, &[], 0);
        let rounded = self.full_round_faces(a, &part, &faces, faces_pos, &[])?;
        self.not_split(
            a.call,
            "`full_round`",
            &part,
            rounded,
            "The round cuts the part apart: check that each selected face is the top of a rib \
             or wall that is at least half its width tall.",
        )
    }

    /// The part `part` with each face of `faces` replaced by its full round (see
    /// [`Self::full_round`]); `faces_pos` is where the selection is written. `along` is empty,
    /// or holds per face the unit direction its round's axis must run along.
    fn full_round_faces(
        &self,
        a: &Args<K::Shape>,
        part: &K::Shape,
        faces: &Selection,
        faces_pos: Pos,
        along: &[[f64; 3]],
    ) -> Result<K::Shape, LangError> {
        let k = self.k;
        let example = "Select the faces to replace, e.g. the tops of ribs: \
                       `part.faces(\">Z\").full_round()` or \
                       `part.faces(\"#Y\", created_by=rib, min_x=10).full_round()`; or the \
                       end faces of slots or windows with parallel sides: \
                       `slotted.faces(\"|X\", created_by=slot).full_round()`.";
        let kernel = |e: KernelError| kernel_err(a.call, "`full_round`", e);
        let all = k.faces(part).map_err(kernel)?;
        let one = |i: usize| Selection {
            entity: Entity::Face,
            indices: vec![faces.indices[i]],
            items: vec![faces.items[i].clone()],
        };
        for i in 0..faces.indices.len() {
            let touching = k.face_neighbours(part, faces.indices[i]).map_err(kernel)?;
            if let Some(j) =
                (i + 1..faces.indices.len()).find(|&j| touching.contains(&faces.indices[j]))
            {
                return Err(err(
                    faces_pos,
                    format!(
                        "`full_round` in `{}` cannot round the {} and the {} in one \
                         statement: they share an edge, so one round changes the other face.",
                        self.stmt,
                        describe_selection(&one(i)),
                        describe_selection(&one(j))
                    ),
                    "Select faces that do not touch (e.g. the tops of separate ribs); round \
                     touching faces in separate statements.",
                ));
            }
        }
        let mut rounded: Option<K::Shape> = None;
        for i in 0..faces.indices.len() {
            let base = rounded.as_ref().unwrap_or(part);
            // The face in the part rounded so far: an earlier round leaves it unchanged.
            let (now, index) = match &rounded {
                None => (all.clone(), faces.indices[i]),
                Some(r) => {
                    let now = k.faces(r).map_err(kernel)?;
                    let f = &faces.items[i];
                    let scale = 1.0 + dot3(f.center, f.center).sqrt() + f.size.sqrt();
                    let found = now.iter().position(|g| {
                        let d = sub3(g.center, f.center);
                        g.kind == f.kind
                            && dot3(d, d).sqrt() <= 1e-7 * scale
                            && (g.size - f.size).abs() <= 1e-7 * f.size.max(1.0)
                    });
                    let Some(index) = found else {
                        return Err(err(
                            a.call,
                            format!(
                                "`full_round` in `{}` cannot round the {}: the round of an \
                                 earlier selected face changed it.",
                                self.stmt,
                                describe_selection(&one(i))
                            ),
                            "Round the faces in separate statements.",
                        ));
                    };
                    (now, index)
                }
            };
            let face = Selection {
                entity: Entity::Face,
                indices: vec![index],
                items: vec![now[index].clone()],
            };
            let (corners, concave, r) =
                self.full_round_corners(a, base, &now, &face, example, along.get(i).copied())?;
            let step = if concave {
                k.union(base, &corners)
            } else {
                k.difference(base, &corners)
            };
            rounded = Some(step.map_err(|e| {
                err(
                    a.call,
                    format!(
                        "`full_round` in `{}` failed on the {} (radius {}): {e}",
                        self.stmt,
                        describe_selection(&one(i)),
                        short(r)
                    ),
                    FULL_ROUND_FAILED,
                )
            })?);
        }
        let Some(rounded) = rounded else {
            return Err(err(
                faces_pos,
                "`full_round` got an empty face selection.".to_string(),
                example,
            ));
        };
        Ok(rounded)
    }

    /// A box `big` deep on the side of plane `g` that holds the point `c`, `2·big` wide;
    /// `hints` are two directions not both along the plane normal (for its x axis).
    fn half_space_holding(
        &self,
        g: FlatFace,
        c: [f64; 3],
        hints: [[f64; 3]; 2],
        big: f64,
    ) -> Result<K::Shape, KernelError> {
        let k = self.k;
        let toward = if dot3(g.normal, c) < g.offset {
            scale3(g.normal, -1.0)
        } else {
            g.normal
        };
        let foot = add3(c, scale3(g.normal, g.offset - dot3(g.normal, c)));
        let hint = if dot3(toward, hints[0]).abs() < 0.9 {
            hints[0]
        } else {
            hints[1]
        };
        let plane = Plane {
            origin: foot,
            x_dir: unit3(cross3(toward, hint)),
            normal: toward,
        };
        let rect = k.make_profile(
            &plane,
            [-big, -big],
            &[
                Segment::Line([big, -big]),
                Segment::Line([big, big]),
                Segment::Line([-big, big]),
                Segment::Line([-big, -big]),
            ],
        )?;
        k.extrude(&rect, scale3(toward, big))
    }

    /// The corners S − C of the `full_round` of `face`, the radial end of a tube wall between
    /// the coaxial `sides`: S is the annular sector of the wall between the face and the
    /// radial plane through the round's axis (at φ = asin(R/(inner + R)) from the face),
    /// clipped by the face's end planes; C is the round's cylinder (radius R, tagged with the
    /// statement name), tangent to both sides and to the face plane.
    fn coaxial_round_corners(
        &self,
        part: &K::Shape,
        face: &SubShape,
        sides: &CoaxialSides,
    ) -> Result<K::Shape, KernelError> {
        let k = self.k;
        let r = sides.radius();
        let (a, u) = (sides.axis, sides.radial);
        let (lo, hi) = (sides.span[0] - 2.0 * r, sides.span[1] + 2.0 * r);
        let big = {
            let b = k.metrics(part)?.bbox;
            let d = sub3(b.max, b.min);
            4.0 * dot3(d, d).sqrt() + 4.0 * (hi - lo) + 4.0 * sides.outer
        };
        // Section across the axis: local x = radial, local y = axis × radial.
        let plane = Plane {
            origin: add3(sides.origin, scale3(a, lo)),
            x_dir: u,
            normal: a,
        };
        let y = if dot3(cross3(a, u), sides.into) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let sin = r / (sides.inner + r);
        let cos = (1.0 - sin * sin).sqrt();
        let reach = 2.0 * sides.outer / cos;
        let wedge = k.make_profile(
            &plane,
            [0.0, 0.0],
            &[
                Segment::Line([reach, 0.0]),
                Segment::Line([reach * cos, y * reach * sin]),
                Segment::Line([0.0, 0.0]),
            ],
        )?;
        let length = scale3(a, hi - lo);
        let disk = |radius: f64| -> Result<K::Shape, KernelError> {
            k.extrude(&k.make_circle_profile(&plane, [0.0, 0.0], radius)?, length)
        };
        let ring = k.difference(&disk(sides.outer)?, &disk(sides.inner)?)?;
        let mut sector = k.intersection(&k.extrude(&wedge, length)?, &ring)?;
        for &g in &sides.clips {
            let half = self.half_space_holding(g, face.center, [a, u], big)?;
            sector = k.intersection(&sector, &half)?;
        }
        let cyl_plane = Plane {
            origin: add3(sides.round_axis_point(), scale3(a, lo - 1.0)),
            x_dir: u,
            normal: a,
        };
        let round = k.extrude(
            &k.make_circle_profile(&cyl_plane, [0.0, 0.0], r)?,
            scale3(a, hi - lo + 2.0),
        )?;
        let round = k.tagged(&round, &self.stmt)?;
        let corners = k.difference(&sector, &round)?;
        // The corners lie in the wall: the sides run on past where the round touches them,
        // and nothing else lies in the sector.
        let (whole, inside) = (k.volume(&corners)?, k.common_volume(part, &corners)?);
        if (whole - inside).abs() > 1e-6 * whole.max(1e-9) {
            return Err(KernelError {
                op: "full round of a tube wall end".into(),
                message: format!(
                    "the region the round replaces ({} mm³) is not all wall ({} mm³ of it is): \
                     the wall ends, or something else (an end face, another cut) cuts into it, \
                     before the round meets its cylinder faces",
                    short(whole),
                    short(inside)
                ),
            });
        }
        Ok(corners)
    }

    /// The corners S − C of the `full_round` of the one face in `faces` (see `full_round`), if
    /// the round adds them (a slot end), and the radius. With `along`, only a round whose
    /// axis runs along that unit direction.
    fn full_round_corners(
        &self,
        a: &Args<K::Shape>,
        part: &K::Shape,
        all: &[SubShape],
        faces: &Selection,
        example: &str,
        along: Option<[f64; 3]>,
    ) -> Result<(K::Shape, bool, f64), LangError> {
        let k = self.k;
        let kernel = |e: KernelError| kernel_err(a.call, "`full_round`", e);
        let index = faces.indices[0];
        let face = &faces.items[0];
        let neighbour_indices = k.face_neighbours(part, index).map_err(kernel)?;
        let neighbours = Selection {
            entity: Entity::Face,
            indices: neighbour_indices.clone(),
            items: neighbour_indices.iter().map(|&i| all[i].clone()).collect(),
        };
        let cannot = |why: String| {
            err(
                a.call,
                format!(
                    "`full_round` in `{}` cannot round the {}: {why}. {FULL_ROUND_NEEDS}. \
                     Its neighbour faces: {}.",
                    self.stmt,
                    describe_selection(faces),
                    describe_selection(&neighbours)
                ),
                example,
            )
        };
        let along_axis = |t: [f64; 3]| along.is_none_or(|d| dot3(t, d).abs() > 1.0 - 1e-9);
        let planar = match self.round_sides(part, index, all).map_err(kernel)? {
            Ok(pair) if !along_axis(pair.t) => Err(
                "the round between its side planes would not run along the selected edges"
                    .to_string(),
            ),
            planar => planar,
        };
        let pair = match planar {
            Ok(pair) => pair,
            Err(why) => {
                return match self.coaxial_sides(part, index, all).map_err(kernel)? {
                    Some(sides) if along_axis(sides.axis) => {
                        let r = sides.radius();
                        let corners = self.coaxial_round_corners(part, face, &sides);
                        let corners = corners.map_err(|e| {
                            err(
                                a.call,
                                format!(
                                    "`full_round` in `{}` failed on the {} (radius {}): {e}",
                                    self.stmt,
                                    describe_selection(faces),
                                    short(r)
                                ),
                                FULL_ROUND_FAILED,
                            )
                        })?;
                        Ok((corners, false, r))
                    }
                    _ => Err(cannot(why)),
                };
            }
        };
        let r = pair.radius();
        let SidePair {
            normal: n,
            width,
            middle,
            sin_draft: sin,
            t,
            span,
            clips,
            concave,
            ..
        } = pair;
        let c = face.center;
        let cos = (1.0 - sin * sin).sqrt();
        // The axis is r below the face for a rib, r in front of it (in the slot) for a slot end.
        let side = if concave { 1.0 } else { -1.0 };
        let axis_point = add3(middle, scale3(n, side * r));
        let margin = width;
        let (lo, hi) = (span[0] - margin, span[1] + margin);
        let big = {
            let b = k.metrics(part).map_err(kernel)?.bbox;
            let d = sub3(b.max, b.min);
            4.0 * dot3(d, d).sqrt() + 4.0 * (hi - lo)
        };
        let built = (|| -> Result<K::Shape, KernelError> {
            // Section across the round, local x = n, local y = across (normal t): the face
            // edges at x = R, the tangent points on the side planes at (R sin α, ±R cos α).
            let section_plane = Plane {
                origin: add3(axis_point, scale3(t, lo)),
                x_dir: n,
                normal: t,
            };
            // For a slot end the face is at x = −R and the tangent points at (0, ±R).
            let (top, half, low, reach) = (-side * r, width / 2.0, r * sin, r * cos);
            let section = k.make_profile(
                &section_plane,
                [top, -half],
                &[
                    Segment::Line([top, half]),
                    Segment::Line([low, reach]),
                    Segment::Line([low, -reach]),
                    Segment::Line([top, -half]),
                ],
            )?;
            let mut slab = k.extrude(&section, scale3(t, hi - lo))?;
            for end in &clips {
                let g = match *end {
                    EndFace::Plane(g) => g,
                    EndFace::Cylinder {
                        origin,
                        axis,
                        radius,
                    } => {
                        // The solid cylinder, long along its axis; the slab keeps the side
                        // that holds the face (inside a tube's outer wall, outside a bore).
                        let along = dot3(sub3(c, origin), axis);
                        let foot = add3(origin, scale3(axis, along - big));
                        let x_dir =
                            unit3(cross3(axis, if dot3(axis, n).abs() < 0.9 { n } else { t }));
                        let plane = Plane {
                            origin: foot,
                            x_dir,
                            normal: axis,
                        };
                        let solid = k.extrude(
                            &k.make_circle_profile(&plane, [0.0, 0.0], radius)?,
                            scale3(axis, 2.0 * big),
                        )?;
                        let off = sub3(sub3(c, origin), scale3(axis, along));
                        slab = if dot3(off, off).sqrt() < radius {
                            k.intersection(&slab, &solid)?
                        } else {
                            k.difference(&slab, &solid)?
                        };
                        continue;
                    }
                };
                slab = k.intersection(&slab, &self.half_space_holding(g, c, [t, n], big)?)?;
            }
            let cyl_plane = Plane {
                origin: add3(axis_point, scale3(t, lo - 1.0)),
                x_dir: n,
                normal: t,
            };
            let disk = k.make_circle_profile(&cyl_plane, [0.0, 0.0], r)?;
            let cylinder = k.tagged(&k.extrude(&disk, scale3(t, hi - lo + 2.0))?, &self.stmt)?;
            k.difference(&slab, &cylinder)
        })();
        let corners = built.map_err(|e| {
            err(
                a.call,
                format!(
                    "`full_round` in `{}` failed on the {} (radius {}): {e}",
                    self.stmt,
                    describe_selection(faces),
                    short(r)
                ),
                FULL_ROUND_FAILED,
            )
        })?;
        Ok((corners, concave, r))
    }

    /// `mirror` of a profile: the image on the reflected plane, or with keep=true the 2D
    /// union of the profile and its image (only when both lie on one plane).
    fn mirror_profile(
        &self,
        a: &Args<K::Shape>,
        face: &K::Shape,
        pl: Plane,
        mirror: Plane,
    ) -> Result<Value<K::Shape>, LangError> {
        let k = self.k;
        let image = k
            .mirror(face, mirror.origin, mirror.normal)
            .map_err(|e| kernel_err(a.call, "`mirror` of a profile", e))?;
        let m = unit3(mirror.normal);
        let reflect_point = |p| sub3(p, scale3(m, 2.0 * dot3(sub3(p, mirror.origin), m)));
        let image_plane = in_plane_keeps(
            pl,
            Plane {
                origin: reflect_point(pl.origin),
                x_dir: reflect_vec(pl.x_dir, m),
                normal: reflect_vec(pl.normal, m),
            },
        );
        if !a.bool(2)? {
            return Ok(Value::Profile(Rc::new(image), image_plane));
        }
        if !same_plane(&pl, &image_plane) {
            return Err(err(
                a.arg_pos(2),
                format!(
                    "`mirror` with keep=true of a profile on the plane {}: the image lies on the \
                     plane {}, so the profile and its image cannot form one 2D profile.",
                    describe_plane(&pl),
                    describe_plane(&image_plane)
                ),
                "keep=true on a profile needs a mirror plane perpendicular to the profile plane \
                 (e.g. `YZ` for a profile on `XY`). For a copy on another plane use \
                 keep=false and extrude both profiles, or mirror the solid with keep=true.",
            ));
        }
        let failed = |e: String| {
            err(
                a.call,
                format!("`mirror` with keep=true of a profile failed: {e}"),
                "With keep=true the profile must touch or cross the mirror line, so that the \
                 profile and its image join into one region. Check the mirror plane position. \
                 For two separate regions use `profile + profile.mirror(plane)`.",
            )
        };
        let joined = k
            .profile_boolean(face, &image, ProfileOp::Union)
            .map_err(|e| failed(e.to_string()))?;
        let n = k.faces(&joined).map_err(|e| failed(e.to_string()))?.len();
        if n > 1 {
            return Err(failed(format!(
                "the profile and its image do not join into one region: their union has {n} \
                 separate regions."
            )));
        }
        Ok(Value::Profile(Rc::new(joined), pl))
    }
}

/// True when the line through `point` along `dir` meets the closed box given as ranges
/// along orthonormal directions (`point` relative to the box frame origin). Slab test.
fn line_crosses_box(point: [f64; 3], dir: [f64; 3], region: &[([f64; 3], [f64; 2])]) -> bool {
    let tol = 1e-7;
    let (mut enter, mut leave) = (f64::NEG_INFINITY, f64::INFINITY);
    for &(d, [lo, hi]) in region {
        let (q, s) = (dot3(point, d), dot3(dir, d));
        let (lo, hi) = (lo - tol, hi + tol);
        if s.abs() < 1e-12 {
            if q < lo || q > hi {
                return false;
            }
            continue;
        }
        let (a, b) = ((lo - q) / s, (hi - q) / s);
        enter = enter.max(a.min(b));
        leave = leave.min(a.max(b));
    }
    enter <= leave
}

fn add3(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [p[0] + q[0], p[1] + q[1], p[2] + q[2]]
}

fn sub3(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [p[0] - q[0], p[1] - q[1], p[2] - q[2]]
}

/// `v` turned by `angle` radians about the unit axis `k` (right-hand rule, Rodrigues).
fn rotate_vec(v: [f64; 3], k: [f64; 3], angle: f64) -> [f64; 3] {
    let (s, c) = angle.sin_cos();
    add3(
        add3(scale3(v, c), scale3(cross3(k, v), s)),
        scale3(k, dot3(k, v) * (1.0 - c)),
    )
}

/// `v` reflected in a plane with the unit normal `m`.
fn reflect_vec(v: [f64; 3], m: [f64; 3]) -> [f64; 3] {
    sub3(v, scale3(m, 2.0 * dot3(v, m)))
}

fn scale3(p: [f64; 3], s: f64) -> [f64; 3] {
    p.map(|c| c * s)
}

fn unit3(p: [f64; 3]) -> [f64; 3] {
    scale3(p, 1.0 / dot3(p, p).sqrt())
}

fn dot3(p: [f64; 3], q: [f64; 3]) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

/// The index of the edge of `on` (convexity `on_kinds`) that is the edge `e` (convexity
/// `kind`) of another shape: same kind and convexity, the same circle (radius, axis,
/// centre) or line direction, and centre and length within `slack` (ends that a round
/// moved) plus a small tolerance. The nearest centre wins.
fn same_edge(
    e: &SubShape,
    kind: Option<Concavity>,
    on: &[SubShape],
    on_kinds: &[Option<Concavity>],
    slack: f64,
) -> Option<usize> {
    let tol = 1e-6 * (1.0 + dot3(e.center, e.center).sqrt() + e.size);
    let parallel = |a: Option<[f64; 3]>, b: Option<[f64; 3]>| match (a, b) {
        (Some(a), Some(b)) => 1.0 - dot3(unit3(a), unit3(b)).abs() <= 1e-9,
        (None, None) => true,
        _ => false,
    };
    let near = |a: Option<[f64; 3]>, b: Option<[f64; 3]>| match (a, b) {
        (Some(a), Some(b)) => dot3(sub3(a, b), sub3(a, b)).sqrt() <= tol,
        (None, None) => true,
        _ => false,
    };
    let fits = |c: &SubShape, i: usize| {
        let radius = match (e.radius, c.radius) {
            (Some(r), Some(s)) => (r - s).abs() <= tol,
            (None, None) => true,
            _ => false,
        };
        c.kind == e.kind
            && on_kinds.get(i).copied().flatten() == kind
            && radius
            && parallel(e.axis, c.axis)
            && parallel(e.direction, c.direction)
            && (e.kind != cad_kernel::GeomKind::Circle || near(e.origin, c.origin))
            && (c.size - e.size).abs() <= 2.0 * slack + tol
            && dot3(sub3(c.center, e.center), sub3(c.center, e.center)).sqrt() <= slack + tol
    };
    let dist = |c: &SubShape| dot3(sub3(c.center, e.center), sub3(c.center, e.center));
    on.iter()
        .enumerate()
        .filter(|(i, c)| fits(c, *i))
        .min_by(|(_, a), (_, b)| dist(a).total_cmp(&dist(b)))
        .map(|(i, _)| i)
}

fn cross3(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [
        p[1] * q[2] - p[2] * q[1],
        p[2] * q[0] - p[0] * q[2],
        p[0] * q[1] - p[1] * q[0],
    ]
}

/// The plane of a profile after a rigid transform took its plane `before` to `after`: `before`
/// itself when the profile stays in that plane with the same normal direction, so its plane
/// coordinates stay those it was drawn in; else `after`.
fn in_plane_keeps(before: Plane, after: Plane) -> Plane {
    if same_plane(&before, &after) && dot3(before.normal, after.normal) > 0.0 {
        before
    } else {
        after
    }
}

/// True when the two planes are the same geometric plane (normals of either sign).
fn same_plane(p: &Plane, q: &Plane) -> bool {
    let c = cross3(p.normal, q.normal);
    let d = [
        q.origin[0] - p.origin[0],
        q.origin[1] - p.origin[1],
        q.origin[2] - p.origin[2],
    ];
    dot3(c, c).sqrt() <= 1e-9 && dot3(d, p.normal).abs() <= 1e-7
}

/// `n − 1` points evenly spaced inside the arc from `from` through `through` to `to`, in
/// order (no end points). Three points on a line give the points of the line.
fn arc_samples(from: [f64; 2], through: [f64; 2], to: [f64; 2], n: usize) -> Vec<[f64; 2]> {
    let (ax, ay) = (through[0] - from[0], through[1] - from[1]);
    let (bx, by) = (to[0] - from[0], to[1] - from[1]);
    let d = 2.0 * (ax * by - ay * bx);
    if d.abs() <= 1e-12 {
        return (1..n)
            .map(|i| {
                let t = i as f64 / n as f64;
                [from[0] + t * bx, from[1] + t * by]
            })
            .collect();
    }
    let (a2, b2) = (ax * ax + ay * ay, bx * bx + by * by);
    let c = [
        from[0] + (by * a2 - ay * b2) / d,
        from[1] + (ax * b2 - bx * a2) / d,
    ];
    let r = (from[0] - c[0]).hypot(from[1] - c[1]);
    let angle = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let tau = std::f64::consts::TAU;
    let (t0, t1, t2) = (angle(from), angle(through), angle(to));
    // Counter-clockwise sweeps to the middle and the end; the arc turns that way if the
    // middle comes first.
    let ccw = |t: f64| (t - t0).rem_euclid(tau);
    let sweep = if ccw(t1) <= ccw(t2) {
        ccw(t2)
    } else {
        ccw(t2) - tau
    };
    (1..n)
        .map(|i| {
            let t = t0 + sweep * i as f64 / n as f64;
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        })
        .collect()
}

/// Plane coordinates of the global point `g` on `pl`.
fn plane_local(pl: &Plane, g: [f64; 3]) -> [f64; 2] {
    let d = [
        g[0] - pl.origin[0],
        g[1] - pl.origin[1],
        g[2] - pl.origin[2],
    ];
    [dot3(d, pl.x_dir), dot3(d, cross3(pl.normal, pl.x_dir))]
}

/// A number for a message: rounding noise below 1e-9 removed.
fn tidy(x: f64) -> f64 {
    let r = (x * 1e9).round() / 1e9;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

fn describe_plane(p: &Plane) -> String {
    let v = |a: [f64; 3]| format!("[{}, {}, {}]", tidy(a[0]), tidy(a[1]), tidy(a[2]));
    format!("with origin {} and normal {}", v(p.origin), v(p.normal))
}

/// Plane with unit normal and x axis; the x axis defaults to X (or Y when the normal is X)
/// projected into the plane.
fn make_plane(
    origin: [f64; 3],
    normal: [f64; 3],
    x_dir: Option<[f64; 3]>,
) -> Result<Plane, String> {
    let len = |v: [f64; 3]| v.iter().map(|c| c * c).sum::<f64>().sqrt();
    let dot = |a: [f64; 3], b: [f64; 3]| a.iter().zip(&b).map(|(p, q)| p * q).sum::<f64>();
    if [origin, normal].iter().flatten().any(|c| !c.is_finite()) {
        return Err("origin and normal must be finite numbers.".into());
    }
    let ln = len(normal);
    if ln <= 1e-12 {
        return Err("the normal is a zero vector, so the plane has no direction.".into());
    }
    let n = normal.map(|c| c / ln);
    let x = match x_dir {
        Some(raw) => {
            let lx = len(raw);
            if !raw.iter().all(|c| c.is_finite()) || lx <= 1e-12 {
                return Err("x_dir must be a finite, non-zero vector.".into());
            }
            let x = raw.map(|c| c / lx);
            if dot(x, n).abs() > 1e-9 {
                return Err(format!(
                    "x_dir {raw:?} is not perpendicular to the normal {normal:?} (it must \
                     lie in the plane; a parallel x_dir has no in-plane direction)."
                ));
            }
            x
        }
        None => {
            let seed = if dot([1.0, 0.0, 0.0], n).abs() > 1.0 - 1e-9 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            let d = dot(seed, n);
            let x = [seed[0] - d * n[0], seed[1] - d * n[1], seed[2] - d * n[2]];
            let lx = len(x);
            x.map(|c| c / lx)
        }
    };
    Ok(Plane {
        origin,
        x_dir: x,
        normal: n,
    })
}

/// Sketch plane of a selection of one planar face, used by `fname` (CadQuery `workplane()`
/// defaults): normal = outward face normal; origin = the global origin projected onto the
/// face plane; x axis = `x_dir` if given, else Z × normal, or X when the face is horizontal.
fn face_plane(
    sel: &Selection,
    pos: Pos,
    fname: &str,
    x_dir: Option<[f64; 3]>,
) -> Result<Plane, LangError> {
    let pick_one = "Pick one planar face, e.g. `part.face(\">Z\")`, or narrow the selector \
                    (`part.faces(\">X\")`, `type=\"plane\"`, `created_by=...`).";
    if sel.entity != Entity::Face {
        return Err(err(
            pos,
            format!(
                "`{fname}` needs a face as sketch plane, but the selection has {}.",
                sel.entity.plural()
            ),
            pick_one,
        ));
    }
    if sel.items.len() != 1 {
        return Err(err(
            pos,
            format!(
                "`{fname}` needs exactly one face as sketch plane, but the selection has {}.",
                describe_selection(sel)
            ),
            pick_one,
        ));
    }
    let face = &sel.items[0];
    let n = match (face.kind, face.normal) {
        (cad_kernel::GeomKind::Plane, Some(n)) => n,
        _ => {
            return Err(err(
                pos,
                format!(
                    "`{fname}` needs a planar face as sketch plane, but the selected face is a \
                     {} face.",
                    face.kind.name()
                ),
                pick_one,
            ))
        }
    };
    let d: f64 = (0..3).map(|i| face.center[i] * n[i]).sum();
    let origin = n.map(|c| c * d);
    let x = x_dir.unwrap_or({
        let zx = [-n[1], n[0], 0.0];
        if zx[0].hypot(zx[1]) < 1e-9 {
            [1.0, 0.0, 0.0]
        } else {
            zx
        }
    });
    make_plane(origin, n, Some(x)).map_err(|m| {
        err(
            pos,
            format!("`{fname}` of the selected face: {m}"),
            format!(
                "The face normal is [{}, {}, {}]; give an x_dir perpendicular to it, or omit \
                 x_dir.",
                short(n[0]),
                short(n[1]),
                short(n[2])
            ),
        )
    })
}

/// Most edges that a failed fillet or chamfer tries one by one to find the edges that fail.
const MAX_EDGE_PROBES: usize = 200;

/// At most this many narrow edge pairs (narrowest first) are tried as the cause of a failed
/// fillet, each with up to three fillets.
const MAX_GAP_PROBES: usize = 8;

/// Largest bend, in degrees, used for the distance from an edge to where its round touches
/// a face (`radius · tan(bend / 2)`): it grows without bound as the faces fold flat onto
/// each other.
const MAX_REACH_BEND_DEG: f64 = 170.0;

/// Most copies of the slab under a cap that [`Ev::cap_cut_fillet`] stacks beyond it
/// (a narrow face 0.5 high under an R4 round takes 9).
const MAX_CAP_SLABS: usize = 20;

/// Bend range, in degrees, of a convex kink where OCCT cannot join the rounds of a rim
/// that crosses it: 7°, 10° and 15° fail on stock OCCT, 4° and 25° work (T125). The patched
/// build rounds them (patches 0002, 0003); a narrow face beside the rim is diagnosed first
/// ([`Self::narrow_side_wall`]).
const SHALLOW_KINK_DEG: std::ops::RangeInclusive<f64> = 5.0..=20.0;

/// A shallow convex kink of a part where two selected edges meet, found by
/// [`shallow_kinks`].
struct ShallowKink {
    /// Where the selected edges cross the kink edge.
    point: [f64; 3],
    /// Angle between the outward normals of the two faces at the kink edge, in degrees.
    bend: f64,
    /// Unit direction of the kink edge at `point`.
    dir: [f64; 3],
    /// Positions in the selection of the edges that end at `point`.
    at: Vec<usize>,
}

/// The ends of unselected convex edges with a bend in [`SHALLOW_KINK_DEG`] where two
/// selected edges meet. A rim round on both sides of such a kink may fail to close up
/// there. Empty when the kernel cannot tell.
fn shallow_kinks<K: Kernel>(k: &K, part: &K::Shape, sharp: &Selection) -> Vec<ShallowKink> {
    let (Ok(bends), Ok(kinds)) = (k.edge_bends(part), k.edge_concavity(part)) else {
        return Vec::new();
    };
    let ends = |e: usize| k.edge_ends(part, e).ok();
    let Some(selected): Option<Vec<[cad_kernel::EdgeEnd; 2]>> =
        sharp.indices.iter().map(|&e| ends(e)).collect()
    else {
        return Vec::new();
    };
    let scale = selected
        .iter()
        .flatten()
        .flat_map(|end| end.point)
        .fold(1.0_f64, |m, c| m.max(c.abs()));
    let tol = 1e-6 * scale;
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    let mut kinks: Vec<ShallowKink> = Vec::new();
    for (e, bend) in bends.iter().enumerate() {
        let Some(bend) = *bend else { continue };
        if sharp.indices.contains(&e)
            || !SHALLOW_KINK_DEG.contains(&bend)
            || kinds.get(e).copied().flatten() != Some(cad_kernel::Concavity::Convex)
        {
            continue;
        }
        for end in ends(e).into_iter().flatten() {
            let at: Vec<usize> = (0..selected.len())
                .filter(|&i| selected[i].iter().any(|s| near(&s.point, &end.point)))
                .collect();
            if at.len() >= 2 && !kinks.iter().any(|q| near(&q.point, &end.point)) {
                kinks.push(ShallowKink {
                    point: end.point,
                    bend,
                    dir: end.tangent,
                    at,
                });
            }
        }
    }
    kinks
}

/// The plane coordinates of a kink edge that runs along a coordinate axis, on the standard
/// plane across it (`XY` for Z, `XZ` for Y, `YZ` for X): the profile corner that the
/// extrusion turned into that edge.
fn kink_corner(kink: &ShallowKink) -> Option<(&'static str, [f64; 2])> {
    let [x, y, z] = kink.point;
    let along = |j: usize| kink.dir[j].abs() >= 1.0 - 1e-9;
    if along(2) {
        Some(("XY", [x, y]))
    } else if along(1) {
        Some(("XZ", [x, z]))
    } else if along(0) {
        Some(("YZ", [y, z]))
    } else {
        None
    }
}

/// The sharp edges of `after` (the part `before` with other edges rounded) that lie on the
/// edges `edges` of `before`: both ends on one of them, the same curve kind, and convex or
/// concave as `kind` says (any with `None`). A round trims the edges it meets, it does not
/// move them, so these are the edges that the same selection keeps on `after`. Empty when the
/// kernel cannot tell.
fn edges_on<K: Kernel>(
    k: &K,
    before: &K::Shape,
    edges: &[usize],
    after: &K::Shape,
    kind: Option<cad_kernel::Concavity>,
) -> Vec<usize> {
    let (Ok(old), Ok(new), Ok(joins), Ok(kinds)) = (
        k.edges(before),
        k.edges(after),
        k.edge_joins(after),
        k.edge_concavity(after),
    ) else {
        return Vec::new();
    };
    let on = |p: [f64; 3], j: usize| point_on_edge(k, before, &old, j, p);
    (0..new.len())
        .filter(|&i| joins.get(i) == Some(&EdgeJoin::Sharp))
        .filter(|&i| kind.is_none() || kinds.get(i).copied().flatten() == kind)
        .filter(|&i| {
            let Ok([s, e]) = k.edge_ends(after, i) else {
                return false;
            };
            edges
                .iter()
                .any(|&j| old[j].kind == new[i].kind && on(s.point, j) && on(e.point, j))
        })
        .collect()
}

/// The sharp edges of `earlier` (a part before a round that made `part`) that the edges `idx`
/// of `part` lie on: both ends on the edge, the same curve kind. The reverse of
/// [`edges_on`]: the edges of the earlier part that the round trimmed. Empty when the kernel
/// cannot tell.
fn edges_under<K: Kernel>(k: &K, part: &K::Shape, idx: &[usize], earlier: &K::Shape) -> Vec<usize> {
    let (Ok(now), Ok(old), Ok(joins)) = (k.edges(part), k.edges(earlier), k.edge_joins(earlier))
    else {
        return Vec::new();
    };
    let ends: Vec<Option<[[f64; 3]; 2]>> = idx
        .iter()
        .map(|&i| k.edge_ends(part, i).ok().map(|[s, e]| [s.point, e.point]))
        .collect();
    (0..old.len())
        .filter(|&j| joins.get(j) == Some(&EdgeJoin::Sharp))
        .filter(|&j| {
            idx.iter().zip(&ends).any(|(&i, ends)| {
                now.get(i).is_some_and(|e| e.kind == old[j].kind)
                    && ends.is_some_and(|[s, e]| {
                        point_on_edge(k, earlier, &old, j, s)
                            && point_on_edge(k, earlier, &old, j, e)
                    })
            })
        })
        .collect()
}

/// Whether `p` lies on the edge `j` of `shape` (`all` = its edges), within 1e-6 of the
/// edge's size.
fn point_on_edge<K: Kernel>(
    k: &K,
    shape: &K::Shape,
    all: &[SubShape],
    j: usize,
    p: [f64; 3],
) -> bool {
    let b = &all[j].bbox;
    let tol = 1e-6 * (0..3).fold(1.0_f64, |m, c| m.max(b.min[c].abs()).max(b.max[c].abs()));
    (0..3).all(|c| p[c] >= b.min[c] - tol && p[c] <= b.max[c] + tol)
        && k.make_vertex(p).is_ok_and(|v| {
            k.min_distance(
                shape,
                cad_kernel::DistPart::Edge(j),
                &v,
                cad_kernel::DistPart::Whole,
            )
            .is_ok_and(|d| d <= tol)
        })
}

/// Concave and convex edges of a selection that meet, as found by [`mixed_convexity`].
struct MixedConvexity {
    /// Positions in the selection of the concave edges.
    concave: Vec<usize>,
    /// Positions in the selection of the convex edges.
    convex: Vec<usize>,
    /// End points shared by a concave and a convex edge.
    meets: Vec<[f64; 3]>,
}

/// The concave and convex edges of `sharp`, when both kinds are selected and a concave edge
/// shares an end point with a convex one (a loop that changes from inner to outer corner).
/// `None` otherwise or when the kernel cannot tell.
fn mixed_convexity<K: Kernel>(k: &K, part: &K::Shape, sharp: &Selection) -> Option<MixedConvexity> {
    let kinds = k.edge_concavity(part).ok()?;
    let kind = |i: usize| kinds.get(sharp.indices[i]).copied().flatten();
    let (concave, convex): (Vec<usize>, Vec<usize>) = (0..sharp.indices.len())
        .filter(|&i| kind(i).is_some())
        .partition(|&i| kind(i) == Some(cad_kernel::Concavity::Concave));
    if concave.is_empty() || convex.is_empty() {
        return None;
    }
    let ends = |i: usize| {
        k.edge_ends(part, sharp.indices[i])
            .ok()
            .map(|[a, b]| [a.point, b.point])
    };
    let concave_ends: Vec<[[f64; 3]; 2]> =
        concave.iter().map(|&i| ends(i)).collect::<Option<_>>()?;
    let convex_ends: Vec<[[f64; 3]; 2]> = convex.iter().map(|&i| ends(i)).collect::<Option<_>>()?;
    let scale = concave_ends
        .iter()
        .chain(&convex_ends)
        .flatten()
        .flatten()
        .fold(1.0_f64, |m, c| m.max(c.abs()));
    let tol = 1e-6 * scale;
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    let mut meets: Vec<[f64; 3]> = Vec::new();
    for p in concave_ends.iter().flatten() {
        let on_convex = convex_ends.iter().flatten().any(|q| near(p, q));
        if on_convex && !meets.iter().any(|m| near(m, p)) {
            meets.push(*p);
        }
    }
    (!meets.is_empty()).then_some(MixedConvexity {
        concave,
        convex,
        meets,
    })
}

/// Group id of each edge, given its two end points: edges that share an end point
/// (within 1e-6 of the coordinate scale), directly or through other edges, get one id.
fn connected_groups(ends: &[[[f64; 3]; 2]]) -> Vec<usize> {
    let scale = ends
        .iter()
        .flatten()
        .flatten()
        .fold(1.0_f64, |m, c| m.max(c.abs()));
    let tol = 1e-6 * scale;
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    let mut group: Vec<usize> = (0..ends.len()).collect();
    fn root(group: &mut [usize], mut i: usize) -> usize {
        while group[i] != i {
            group[i] = group[group[i]];
            i = group[i];
        }
        i
    }
    for i in 0..ends.len() {
        for j in 0..i {
            let meet = ends[i].iter().any(|p| ends[j].iter().any(|q| near(p, q)));
            if meet {
                let (a, b) = (root(&mut group, i), root(&mut group, j));
                group[a] = b;
            }
        }
    }
    (0..ends.len()).map(|i| root(&mut group, i)).collect()
}

/// The tangent contacts of `part` (see [`Kernel::tangent_contacts`]) at an end of the edges
/// `selected` or of an edge that continues one of them tangentially (a fillet runs on along
/// such a chain). Empty when the kernel cannot tell.
fn contacts_on_chains<K: Kernel>(
    k: &K,
    part: &K::Shape,
    selected: &[usize],
) -> Vec<TangentContact> {
    let contacts = k.tangent_contacts(part, false).unwrap_or_default();
    if contacts.is_empty() {
        return contacts;
    }
    let (chain, ends, tol) = tangent_chain(k, part, selected);
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    contacts
        .into_iter()
        .filter(|c| {
            chain
                .iter()
                .filter_map(|&i| ends[i])
                .any(|e| e.iter().any(|end| near(&end.point, &c.point)))
        })
        .collect()
}

/// The edges of `selected` whose tangent chain (see [`tangent_chain`]) has an end at one of
/// the tangent `contacts`.
fn selected_at_contacts<K: Kernel>(
    k: &K,
    part: &K::Shape,
    selected: &[usize],
    contacts: &[TangentContact],
) -> Vec<usize> {
    let (_, ends, tol) = tangent_chain(k, part, &[]);
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    selected
        .iter()
        .copied()
        .filter(|&i| {
            chain_from(&ends, tol, &[i])
                .iter()
                .filter_map(|&j| ends.get(j).copied().flatten())
                .any(|e| {
                    e.iter()
                        .any(|end| contacts.iter().any(|c| near(&end.point, &c.point)))
                })
        })
        .collect()
}

/// True when one of the tangent `contacts` is a seam of convex edges alone: every edge of
/// `selected` that ends there is convex, and at least one does. Rounding the convex edges
/// first removes such a contact (a rib path's tangent arc between its flat and round top);
/// a contact where a concave selected edge ends stays after it.
fn convex_seam_contact<K: Kernel>(
    k: &K,
    part: &K::Shape,
    selected: &[usize],
    contacts: &[TangentContact],
) -> bool {
    let Ok(kinds) = k.edge_concavity(part) else {
        return false;
    };
    let (_, ends, tol) = tangent_chain(k, part, &[]);
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    contacts.iter().any(|c| {
        let at: Vec<usize> = selected
            .iter()
            .copied()
            .filter(|&i| {
                ends.get(i)
                    .copied()
                    .flatten()
                    .is_some_and(|e| e.iter().any(|end| near(&end.point, &c.point)))
            })
            .collect();
        !at.is_empty()
            && at
                .iter()
                .all(|&i| kinds.get(i).copied().flatten() == Some(Concavity::Convex))
    })
}

/// How to take the parts off the tangent `contacts`, for a hint:
/// - every contact is with a plane and all share one normal n: `.move(-0.001 n)` on the
///   feature that touches (it moves away from the plane, into the part);
/// - every contact is between two cylinders: a radius change of 0.001 per radius pair (see
///   [`radius_change`]);
/// - otherwise one way out per contact (a radius change, or a move off its plane face).
///
/// `faces` are the faces of the part (see [`Kernel::faces`]); they name the statements
/// that made the touching faces.
fn contact_way_out(contacts: &[TangentContact], faces: &[cad_kernel::SubShape]) -> String {
    let same_normal = same_normal(contacts);
    let radius_change = |c: &TangentContact| radius_change(c, faces);
    let has_plane = |c: &TangentContact| c.surfaces.contains(&ContactSurface::Plane);
    if let Some(n) = shared_plane_normal(contacts) {
        return format!(
            "Move the feature that touches off the tangency by a tiny amount, e.g. \
             `{}` on the boss (against the shared normal; the volume changes by a \
             negligible amount), or make the faces cross clearly",
            move_off(n)
        );
    }
    let changes: Vec<Option<(String, Vec<String>)>> = contacts.iter().map(&radius_change).collect();
    if !contacts.is_empty() && changes.iter().all(Option::is_some) {
        let mut unique: Vec<String> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        for (c, n) in changes.into_iter().flatten() {
            if !unique.contains(&c) {
                unique.push(c);
            }
            for n in n {
                if !notes.contains(&n) {
                    notes.push(n);
                }
            }
        }
        return format!(
            "There a round face touches a round face{}. {}Change a radius by 0.001: {} (the \
             circles of a hull, or a cylinder; the volume changes by a negligible amount), \
             or make the faces cross clearly",
            if same_normal {
                ""
            } else {
                " at points with different normals, so no single move takes them all off"
            },
            notes.iter().map(|n| format!("{n} ")).collect::<String>(),
            unique.join("; ")
        );
    }
    // Contacts of different kinds or normals: one way out per contact.
    let each: Vec<String> = contacts
        .iter()
        .take(4)
        .map(|c| {
            let at = format!(
                "at ({}, {}, {})",
                short(c.point[0]),
                short(c.point[1]),
                short(c.point[2])
            );
            if let Some((r, notes)) = radius_change(c) {
                let notes: String = notes.iter().map(|n| format!(" ({n})")).collect();
                format!("{at}: {r}{notes}")
            } else if has_plane(c) {
                format!(
                    "{at}: `{}` on the feature that touches the plane face",
                    move_off(c.normal)
                )
            } else {
                format!(
                    "{at}: change a size or place of the feature that touches by 0.001 so \
                     that the faces part"
                )
            }
        })
        .collect();
    format!(
        "Take each contact off the tangency by a tiny amount (the volume changes by a \
         negligible amount): {}; or make the faces cross clearly",
        each.join("; ")
    )
}

/// The shell hint sentence that moves the feature off the tangent `contacts`, for a wall
/// `t`: when every contact is with a plane and all share one normal n, `.move(-(t + 0.001) n)`
/// (a feature closer than `t` to the plane still meets its inner offset face). Empty
/// otherwise: no move or radius change is known to work there.
fn shell_contact_move(contacts: &[TangentContact], t: f64) -> String {
    match shared_plane_normal(contacts) {
        Some(n) => format!(
            "Move the feature that touches the plane face (a boss) into the part by more than \
             the wall, e.g. `{}` on it (against the shared normal, by the wall plus 0.001). ",
            move_by(n, t + 0.001)
        ),
        None => String::new(),
    }
}

/// "cylinder face (radius 4) at (28.5465, -18.5465, 10)".
fn describe_round(face: &SubShape, radius: f64) -> String {
    let c = face.center;
    format!(
        "{} face (radius {}) at ({}, {}, {})",
        face.kind.name(),
        short(radius),
        short(c[0]),
        short(c[1]),
        short(c[2])
    )
}

/// ", e.g. for a box w × d × h centred at (x, y, z) opened at its −Y face: `part - box(...)`"
/// for an open face with the axis-aligned outward normal `n` and the wall `t`; empty for
/// other normals.
fn cavity_example(n: Option<[f64; 3]>, t: f64) -> String {
    let Some(n) = n else {
        return String::new();
    };
    let Some(axis) = (0..3).find(|&i| n[i].abs() >= 1.0 - 1e-9) else {
        return String::new();
    };
    let sign = if n[axis] > 0.0 { "+" } else { "−" };
    let face = format!("{sign}{}", ["X", "Y", "Z"][axis]);
    let dims: Vec<String> = ["w", "d", "h"]
        .iter()
        .enumerate()
        .map(|(i, l)| {
            if i == axis {
                l.to_string()
            } else {
                format!("{l} - {}", short(2.0 * t))
            }
        })
        .collect();
    let at: Vec<String> = ["x", "y", "z"]
        .iter()
        .enumerate()
        .map(|(i, c)| {
            if i == axis {
                let shift = if n[axis] > 0.0 { "+" } else { "-" };
                format!("{c} {shift} {}", short(t))
            } else {
                c.to_string()
            }
        })
        .collect();
    format!(
        ", e.g. for a box w × d × h centred at (x, y, z) and opened at its {face} face: \
         `part - box({}, center=true).move({})`",
        dims.join(", "),
        at.join(", ")
    )
}

/// The cause sentence and the hint for a shell `obstacle` with the wall `t`; `faces` is the
/// face list of the part. `None` when a face index is not in `faces`.
fn shell_obstacle_text(
    obstacle: &ShellObstacle,
    faces: &[SubShape],
    t: f64,
) -> Option<(String, String)> {
    match obstacle {
        ShellObstacle::SmoothOpenFace { open, face } => {
            let f = faces.get(*face)?;
            let what = match f.radius {
                Some(r) => describe_round(f, r),
                None => format!(
                    "{} face at ({}, {}, {})",
                    f.kind.name(),
                    short(f.center[0]),
                    short(f.center[1]),
                    short(f.center[2])
                ),
            };
            Some((
                format!(
                    "The open face joins the {what} along a smooth (tangent) edge: the shell \
                     opens a face that continues smoothly into a kept face only if the face \
                     is planar and the inward offset of the closed part works at this \
                     thickness."
                ),
                format!(
                    "Hollow the part with a cavity cut instead of `shell`: subtract a box or an \
                     extrude of the inner shape that runs out through the open side{}. Or open \
                     a face whose edges are all sharp. Nothing was changed.",
                    cavity_example(faces.get(*open).and_then(|f| f.normal), t)
                ),
            ))
        }
        ShellObstacle::SmallRounds(rounds) => {
            let named: Vec<String> = rounds
                .iter()
                .take(3)
                .filter_map(|&(i, r)| faces.get(i).map(|f| describe_round(f, r)))
                .collect();
            if named.is_empty() {
                return None;
            }
            let more = if rounds.len() > 3 {
                format!(" and {} more", rounds.len() - 3)
            } else {
                String::new()
            };
            let (has, its, is) = if rounds.len() == 1 {
                (
                    "has a radius",
                    "its inward offset collapses",
                    "it is not a round",
                )
            } else {
                (
                    "have radii",
                    "their inward offsets collapse",
                    "they are not rounds",
                )
            };
            Some((
                format!(
                    "The convex {}{more} {has} not larger than the thickness {}: {its}, and \
                     {is} the shell can remove and make again.",
                    named.join(", "),
                    short(t)
                ),
                "Make the part without that feature, shell it, and add the feature after the \
                 shell, e.g. `body.shell(body.faces(\"<Z\"), t) + pin`. Or give the feature a \
                 radius larger than the thickness, or use a thickness below its radius. Nothing \
                 was changed."
                    .to_string(),
            ))
        }
    }
}

/// All `contacts` share one outward normal.
fn same_normal(contacts: &[TangentContact]) -> bool {
    contacts.windows(2).all(|w| {
        let (a, b) = (w[0].normal, w[1].normal);
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2] >= 1.0 - 1e-6
    })
}

/// The normal of `contacts` when every one is with a plane face and all share that normal.
fn shared_plane_normal(contacts: &[TangentContact]) -> Option<[f64; 3]> {
    let all_plane = contacts
        .iter()
        .all(|c| c.surfaces.contains(&ContactSurface::Plane));
    contacts
        .first()
        .filter(|_| all_plane && same_normal(contacts))
        .map(|c| c.normal)
}

/// `.move(...)` by 0.001 against the outward normal `n` (zero components written as 0).
fn move_off(n: [f64; 3]) -> String {
    move_by(n, 0.001)
}

/// `.move(...)` by `d` against the outward normal `n` (zero components written as 0).
fn move_by(n: [f64; 3], d: f64) -> String {
    let v: Vec<String> = n
        .iter()
        .map(|&n| {
            let m = -d * n;
            if m.abs() < 1e-9 {
                "0".to_string()
            } else {
                short(m)
            }
        })
        .collect();
    format!(".move({}, {}, {})", v[0], v[1], v[2])
}

/// The radius changes of 0.001 that take two touching cylinder faces apart, or `None` when
/// the contact is not between two cylinders, both are concave, or no change is left. Two
/// convex faces with one outward normal touch inside each other: the smaller one shrinks or
/// the larger one grows. A convex face touches a concave face (a hole wall or a concave
/// profile arc) from outside: either one shrinks. A convex face that shares its cylinder
/// with a face of another statement (a boss on the arc of the profile it stands on) is not
/// changed: the other face keeps the old radius and leaves a 0.001 step; the second value
/// holds one sentence per face left out. Each face is named by the statements that made it
/// (`faces`: the part's faces); a tag both faces carry is left out, since the boolean that
/// joined them tags each with the other's statement, unless the face has no other tag.
fn radius_change(
    c: &TangentContact,
    faces: &[cad_kernel::SubShape],
) -> Option<(String, Vec<String>)> {
    let [ContactSurface::Cylinder {
        radius: a,
        concave: ca,
    }, ContactSurface::Cylinder {
        radius: b,
        concave: cb,
    }] = c.surfaces
    else {
        return None;
    };
    let face = |i: usize| faces.get(c.faces[i]);
    let by = |i: usize| match face(i) {
        Some(f) if !f.tags.is_empty() => {
            let other = face(1 - i).map(|g| g.tags.as_slice()).unwrap_or_default();
            let own: Vec<&String> = f.tags.iter().filter(|t| !other.contains(t)).collect();
            let tags: Vec<&String> = if own.is_empty() {
                f.tags.iter().collect()
            } else {
                own
            };
            let names: Vec<String> = tags.iter().map(|t| format!("`{t}`")).collect();
            format!(" of {}", names.join(", "))
        }
        _ => String::new(),
    };
    let shared = |i: usize| face(i).and_then(|f| shared_cylinder(c.faces[i], f, faces));
    // (what, radius, new radius) of a face, or the reason it is left out.
    let change = |i: usize, what: &str, r: f64, to: f64| match shared(i) {
        Some(other) => Err(format!(
            "Do not change the {what} radius {}{}: it shares its cylinder with a face{other}, \
             so a changed one leaves a step.",
            short(r),
            by(i)
        )),
        None => Ok(format!(
            "the {what} radius {}{} → {}",
            short(r),
            by(i),
            short(to)
        )),
    };
    let ways = match (ca, cb) {
        (false, false) => {
            let (s, l) = if a <= b { (0, 1) } else { (1, 0) };
            let r = [a, b];
            [
                change(s, "smaller", r[s], r[s] - 0.001),
                change(l, "larger", r[l], r[l] + 0.001),
            ]
        }
        (false, true) | (true, false) => {
            let (boss, hollow) = if ca { (1, 0) } else { (0, 1) };
            let r = [a, b];
            [
                change(boss, "round boss", r[boss], r[boss] - 0.001),
                Ok(format!(
                    "the concave round face radius {}{} → {}",
                    short(r[hollow]),
                    by(hollow),
                    short(r[hollow] - 0.001)
                )),
            ]
        }
        (true, true) => return None,
    };
    let works: Vec<&String> = ways.iter().filter_map(|w| w.as_ref().ok()).collect();
    if works.is_empty() {
        return None;
    }
    let text = works
        .iter()
        .map(|s| s.as_str())
        .collect::<Vec<_>>()
        .join(", or ");
    let notes = ways
        .iter()
        .filter_map(|w| w.as_ref().err().cloned())
        .collect();
    Some((text, notes))
}

/// " of `body`" when the cylinder face `f` (index `index` into `faces`) is convex and another
/// face of `faces` lies on the same cylinder (axis line and radius) but was made by other
/// statements; `None` otherwise.
fn shared_cylinder(
    index: usize,
    f: &cad_kernel::SubShape,
    faces: &[cad_kernel::SubShape],
) -> Option<String> {
    let (Some(r), Some(axis), Some(origin)) = (f.radius, f.axis, f.origin) else {
        return None;
    };
    if f.kind != cad_kernel::GeomKind::Cylinder {
        return None;
    }
    faces
        .iter()
        .enumerate()
        .filter(|&(j, g)| j != index && g.kind == f.kind && g.tags != f.tags)
        .find(|(_, g)| {
            let (Some(rg), Some(ag), Some(og)) = (g.radius, g.axis, g.origin) else {
                return false;
            };
            let off = sub3(og, origin);
            let across = sub3(off, scale3(axis, dot3(off, axis)));
            (rg - r).abs() <= 1e-7 * r.max(1.0)
                && dot3(ag, axis).abs() >= 1.0 - 1e-9
                && dot3(across, across).sqrt() <= 1e-6 * r.max(1.0)
        })
        .map(|(_, g)| {
            let names: Vec<String> = g.tags.iter().map(|t| format!("`{t}`")).collect();
            if names.is_empty() {
                String::new()
            } else {
                format!(" of {}", names.join(", "))
            }
        })
}

/// The hint for the corners between two of the edges `sharp` that block a fillet at a wall
/// (see [`Kernel::blocked_corners`]), with a leading space; the corners go to `lists`. Empty
/// for a chamfer or without such a corner.
fn blocked_corners<K: Kernel>(
    k: &K,
    part: &K::Shape,
    sharp: &Selection,
    op: Op,
    lists: &mut Lists,
) -> String {
    if op != Op::Fillet {
        return String::new();
    }
    let corners = k.blocked_corners(part, &sharp.indices).unwrap_or_default();
    if corners.is_empty() {
        return String::new();
    }
    let points: Vec<[f64; 3]> = corners.iter().map(|c| c.point).collect();
    lists.add(
        "Corner",
        &describe_points("sharp corner", &points),
        points.len(),
    );
    let way = if corners.iter().all(|c| c.upright) {
        "round that corner in the sketch first (`fillet2d(profile, r, at=[[x, y]])`), so that \
         the two edges join tangentially."
    } else {
        "the two walls below it lean by different angles. Make both plane and square to the \
         face with the edges, or `draft` both by the same angle."
    };
    format!(
        " Next to a wall, the rounds of two selected edges cannot meet at the sharp corner \
         named here: {way}"
    )
}

/// The largest angle in degrees between a plate side and the boss circle at their common
/// vertex for the side to count as running tangent into the boss (`Ev::ring_split`), and
/// the largest bend of a seam line left unrounded there: a round of radius r across a bend
/// of θ is r·θ wide (0.026 at R1.5). In the ModelMania 2013 part with 4-decimal tangent
/// points, the seam whose faces meet directly bends by 0.07°.
const RING_SIDE_ANGLE: f64 = 1.0;

/// A selection split by `Ev::ring_split` (indices into the part's edges).
struct RingSplit {
    rings: Vec<usize>,
    seams: Vec<usize>,
    rest: Vec<usize>,
}

/// The (cylinder wall, plane face) of edge `e` when it is a concave circle where a plane
/// face square to a boss axis meets the boss's cylinder wall (the circle on the wall's
/// radius and axis), as indices into `faces`; `bounds` holds each face's edges.
fn boss_ring_pair(
    faces: &[SubShape],
    edges: &[SubShape],
    concavity: &[Option<Concavity>],
    bounds: &[Vec<usize>],
    e: usize,
) -> Option<(usize, usize)> {
    let parallel = |p: [f64; 3], q: [f64; 3]| 1.0 - dot3(unit3(p), unit3(q)).abs() <= 1e-9;
    let edge = edges.get(e)?;
    if edge.kind != cad_kernel::GeomKind::Circle
        || concavity.get(e).copied().flatten() != Some(Concavity::Concave)
    {
        return None;
    }
    let (r, axis, origin) = (edge.radius?, edge.axis?, edge.origin?);
    let on: Vec<usize> = (0..faces.len())
        .filter(|&f| bounds[f].contains(&e))
        .collect();
    let [f, g] = on[..] else {
        return None;
    };
    let kind = |f: usize| faces[f].kind;
    let (wall, plane) = match (kind(f), kind(g)) {
        (cad_kernel::GeomKind::Cylinder, cad_kernel::GeomKind::Plane) => (f, g),
        (cad_kernel::GeomKind::Plane, cad_kernel::GeomKind::Cylinder) => (g, f),
        _ => return None,
    };
    let w = &faces[wall];
    let off = sub3(w.origin?, origin);
    let across = sub3(off, scale3(unit3(axis), dot3(off, unit3(axis))));
    if (w.radius? - r).abs() > 1e-7 * r
        || !parallel(w.axis?, axis)
        || dot3(across, across).sqrt() > 1e-7 * r
        || !parallel(faces[plane].normal?, axis)
    {
        return None;
    }
    Some((wall, plane))
}

/// The outline of the plane face bounded by `face_edges` with the run of boss arcs `arcs`
/// replaced by two straight segments through the boss axis: from the end of the side before
/// the run to `foot` (the axis point in the face plane), then to the start of the side after
/// it. Each side is rebuilt from its own curve (a line, or a circular arc through its own
/// end points and midpoint), so no vertex joins a side to a boss arc. The added region lies
/// inside the boss circle, where the ring has no material, so it clips a ring about the axis
/// as the face does. `None` when the arcs are not one run of the face's outer loop, a loop
/// edge is not a line or circular arc, or another loop (a hole) comes within `reach` of the
/// axis.
#[allow(clippy::too_many_arguments)]
fn outline_through_axis<K: Kernel>(
    k: &K,
    part: &K::Shape,
    face_edges: &[usize],
    arcs: &[usize],
    edges: &[SubShape],
    foot: [f64; 3],
    up: [f64; 3],
    reach: f64,
) -> Option<K::Shape> {
    let ends: Vec<[[f64; 3]; 2]> = face_edges
        .iter()
        .map(|&e| k.edge_ends(part, e).ok().map(|[a, b]| [a.point, b.point]))
        .collect::<Option<_>>()?;
    let dist = |p: [f64; 3], q: [f64; 3]| {
        let d = sub3(p, q);
        dot3(d, d).sqrt()
    };
    // Ends of neighbour edges meet within the tolerance of their vertex, far below this.
    let join = 1e-3 * reach;
    let first = face_edges.iter().position(|e| arcs.contains(e))?;
    // The loop through the first arc: (position in `face_edges`, reversed).
    let mut chain = vec![(first, false)];
    let mut used = vec![false; face_edges.len()];
    used[first] = true;
    loop {
        let &(i, rev) = chain.last()?;
        let at = ends[i][usize::from(!rev)];
        let next = (0..face_edges.len())
            .filter(|&j| !used[j])
            .flat_map(|j| [(j, false), (j, true)])
            .map(|(j, r)| (j, r, dist(at, ends[j][usize::from(r)])))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let home = dist(at, ends[first][0]);
        match next {
            Some((j, r, d)) if d <= join && d < home => {
                used[j] = true;
                chain.push((j, r));
            }
            _ if home <= join => break,
            _ => return None,
        }
    }
    let is_arc = |i: usize| arcs.contains(&face_edges[i]);
    if arcs
        .iter()
        .any(|e| !chain.iter().any(|&(i, _)| face_edges[i] == *e))
    {
        return None;
    }
    // One run of arcs: the loop changes between arcs and sides exactly twice.
    let n = chain.len();
    let starts: Vec<usize> = (0..n)
        .filter(|&s| !is_arc(chain[s].0) && is_arc(chain[(s + n - 1) % n].0))
        .collect();
    let [s0] = starts[..] else {
        return None;
    };
    chain.rotate_left(s0);
    // Another loop near the ring changes the clip.
    for (j, &e) in face_edges.iter().enumerate() {
        if used[j] {
            continue;
        }
        let b = &edges.get(e)?.bbox;
        let c = scale3(add3(b.min, b.max), 0.5);
        let half = dist(b.max, b.min) / 2.0;
        let off = sub3(c, foot);
        let across = sub3(off, scale3(up, dot3(off, up)));
        if dot3(across, across).sqrt() - half <= reach {
            return None;
        }
    }
    let least = (0..3)
        .min_by(|&i, &j| up[i].abs().total_cmp(&up[j].abs()))
        .unwrap_or(0);
    let mut other = [0.0; 3];
    other[least] = 1.0;
    let x_dir = unit3(cross3(up, other));
    let y_dir = cross3(up, x_dir);
    let flat = |p: [f64; 3]| {
        let d = sub3(p, foot);
        [dot3(d, x_dir), dot3(d, y_dir)]
    };
    let start_of = |(i, rev): (usize, bool)| ends[i][usize::from(rev)];
    let end_of = |(i, rev): (usize, bool)| ends[i][usize::from(!rev)];
    let start = start_of(chain[0]);
    let mut segments = Vec::new();
    for s in 0..n {
        let (i, rev) = chain[s];
        let next = chain[(s + 1) % n];
        // The loop closes exactly at its start.
        let next_start = if s + 1 == n { start } else { start_of(next) };
        if is_arc(i) {
            if !is_arc(next.0) {
                segments.push(Segment::Line(flat(next_start)));
            }
            continue;
        }
        let to = if s + 1 == n { start } else { end_of((i, rev)) };
        let edge = edges.get(face_edges[i])?;
        segments.push(match edge.kind {
            cad_kernel::GeomKind::Line => Segment::Line(flat(to)),
            cad_kernel::GeomKind::Circle => {
                let o = edge.origin?;
                let off = sub3(edge.center, o);
                let across = sub3(off, scale3(up, dot3(off, up)));
                let len = dot3(across, across).sqrt();
                if len <= 1e-9 * edge.radius? {
                    return None;
                }
                let mid = add3(o, scale3(across, edge.radius? / len));
                Segment::Arc {
                    through: flat(mid),
                    to: flat(to),
                }
            }
            _ => return None,
        });
        if is_arc(next.0) {
            segments.push(Segment::Line([0.0, 0.0]));
        }
    }
    let plane = Plane {
        origin: foot,
        x_dir,
        normal: up,
    };
    k.make_profile(&plane, flat(start), &segments).ok()
}

/// The tangent junctions of `part` (see [`Kernel::tangent_junctions`]) at an end of the
/// edges `selected` or of an edge that continues one of them tangentially. Empty when the
/// kernel cannot tell.
fn junctions_on_chains<K: Kernel>(
    k: &K,
    part: &K::Shape,
    selected: &[usize],
) -> Vec<cad_kernel::TangentJunction> {
    let junctions = k.tangent_junctions(part).unwrap_or_default();
    if junctions.is_empty() {
        return junctions;
    }
    let (chain, ends, tol) = tangent_chain(k, part, selected);
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    junctions
        .into_iter()
        .filter(|c| {
            chain
                .iter()
                .filter_map(|&i| ends[i])
                .any(|e| e.iter().any(|end| near(&end.point, &c.point)))
        })
        .collect()
}

/// True when `junctions` is not empty and none of them lies at one of the tangent
/// `contacts` (points within 1e-4).
fn junction_apart_from_contacts(
    junctions: &[cad_kernel::TangentJunction],
    contacts: &[[f64; 3]],
) -> bool {
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= 1e-4);
    !junctions.is_empty()
        && !junctions
            .iter()
            .any(|j| contacts.iter().any(|c| near(&j.point, c)))
}

/// Whether one of the edges `selected` of `part` ends at one of the junction `points` (else
/// the round reaches them only along edges that continue the selection tangentially). True
/// when the kernel cannot tell.
fn junction_at_selected_end<K: Kernel>(
    k: &K,
    part: &K::Shape,
    selected: &[usize],
    points: &[[f64; 3]],
) -> bool {
    let (_, ends, tol) = tangent_chain(k, part, &[]);
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    selected
        .iter()
        .any(|&i| match ends.get(i).copied().flatten() {
            Some(e) => e
                .iter()
                .any(|end| points.iter().any(|p| near(&end.point, p))),
            None => true,
        })
}

/// A narrow face next to the edges of a failed fillet or chamfer.
struct Sliver {
    kind: cad_kernel::GeomKind,
    center: [f64; 3],
    area: f64,
    /// 2 · area / perimeter: the width of a long thin strip.
    width: f64,
    /// Tags of the features that made the face.
    tags: Vec<String>,
    /// The edges of `selected` (see [`slivers_on_chains`]) whose tangent chains run along
    /// the face.
    along: Vec<usize>,
}

/// Faces of `part` narrower than `max_width` (see [`Sliver::width`]) that border one of the
/// edges `selected` or an edge that continues one of them tangentially. Empty when the
/// kernel cannot tell.
fn slivers_on_chains<K: Kernel>(
    k: &K,
    part: &K::Shape,
    selected: &[usize],
    max_width: f64,
) -> Vec<Sliver> {
    let (Ok(faces), Ok(edges)) = (k.faces(part), k.edges(part)) else {
        return Vec::new();
    };
    let (chain, ends, tol) = tangent_chain(k, part, selected);
    let mut out = Vec::new();
    for (i, face) in faces.iter().enumerate() {
        let Ok(bounds) = k.face_edges(part, i) else {
            continue;
        };
        if !bounds.iter().any(|e| chain.contains(e)) {
            continue;
        }
        let perimeter: f64 = bounds
            .iter()
            .filter_map(|&e| edges.get(e))
            .map(|e| e.size)
            .sum();
        if perimeter <= 0.0 {
            continue;
        }
        let width = 2.0 * face.size / perimeter;
        if width < max_width {
            let on_face: Vec<usize> = bounds
                .iter()
                .copied()
                .filter(|e| chain.contains(e))
                .collect();
            let reach = chain_from(&ends, tol, &on_face);
            out.push(Sliver {
                kind: face.kind,
                center: face.center,
                area: face.size,
                width,
                tags: face.tags.clone(),
                along: selected
                    .iter()
                    .copied()
                    .filter(|e| reach.contains(e))
                    .collect(),
            });
        }
    }
    out
}

/// "sliver face (cylinder, area 0.363, width about 0.075) at (25.93, 0, 46)", one per face,
/// at most 4.
fn describe_slivers(slivers: &[Sliver]) -> String {
    let mut parts: Vec<String> = slivers
        .iter()
        .take(4)
        .map(|s| {
            let [x, y, z] = s.center.map(short);
            format!(
                "sliver face ({}, area {}, width about {}) at ({x}, {y}, {z})",
                s.kind.name(),
                short(s.area),
                short(s.width)
            )
        })
        .collect();
    if slivers.len() > 4 {
        parts.push(format!("{} more", slivers.len() - 4));
    }
    parts.join(", ")
}

/// The edges `selected` (indices into [`Kernel::edges`]) and every edge that continues one
/// of them tangentially, directly or through other edges (a fillet runs on along such a
/// chain); with the end points of all edges and the distance under which two points meet.
#[allow(clippy::type_complexity)]
fn tangent_chain<K: Kernel>(
    k: &K,
    part: &K::Shape,
    selected: &[usize],
) -> (Vec<usize>, Vec<Option<[EdgeEnd; 2]>>, f64) {
    let count = k.edges(part).map(|e| e.len()).unwrap_or(0);
    let ends: Vec<Option<[EdgeEnd; 2]>> = (0..count).map(|i| k.edge_ends(part, i).ok()).collect();
    let scale = ends
        .iter()
        .flatten()
        .flatten()
        .flat_map(|e| e.point)
        .fold(1.0_f64, |m, c| m.max(c.abs()));
    let tol = (1e-6 * scale).max(1e-4);
    let chain = chain_from(&ends, tol, selected);
    (chain, ends, tol)
}

/// The edges `selected` and every edge that continues one of them tangentially, given the
/// `ends` of all edges and the point tolerance `tol` (see [`tangent_chain`]).
fn chain_from(ends: &[Option<[EdgeEnd; 2]>], tol: f64, selected: &[usize]) -> Vec<usize> {
    let count = ends.len();
    let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|j| (p[j] - q[j]).abs() <= tol);
    let parallel = |a: &[f64; 3], b: &[f64; 3]| {
        let c = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt() <= 1e-3
    };
    let mut chain: Vec<usize> = selected.iter().copied().filter(|&i| i < count).collect();
    let mut next = 0;
    while next < chain.len() {
        if let Some(own) = ends[chain[next]] {
            for (j, other) in ends.iter().enumerate() {
                let Some(other) = other else { continue };
                let joined = own.iter().any(|a| {
                    other
                        .iter()
                        .any(|b| near(&a.point, &b.point) && parallel(&a.tangent, &b.tangent))
                });
                if joined && !chain.contains(&j) {
                    chain.push(j);
                }
            }
        }
        next += 1;
    }
    chain
}

/// "tangent contact at (0, 11.9615, 30)", one per point, at most 4.
fn describe_contacts(points: &[[f64; 3]]) -> String {
    describe_points("tangent contact", points)
}

/// "<kind> at (0, 11.9615, 30)", one per point, at most 4.
fn describe_points(kind: &str, points: &[[f64; 3]]) -> String {
    let mut parts: Vec<String> = points
        .iter()
        .take(4)
        .map(|p| {
            format!(
                "{kind} at ({}, {}, {})",
                short(p[0]),
                short(p[1]),
                short(p[2])
            )
        })
        .collect();
    if points.len() > 4 {
        parts.push(format!("{} more", points.len() - 4));
    }
    parts.join(", ")
}

/// The edges of `s` with a corner: seams and smooth (tangent) edges left out.
fn sharp_edges(s: &Selection, joins: &[EdgeJoin]) -> Selection {
    let keep: Vec<usize> = (0..s.indices.len())
        .filter(|&i| joins.get(s.indices[i]) == Some(&EdgeJoin::Sharp))
        .collect();
    Selection {
        entity: s.entity,
        indices: keep.iter().map(|&i| s.indices[i]).collect(),
        items: keep.iter().map(|&i| s.items[i].clone()).collect(),
    }
}

/// "edges line (length 40) at (20, 0, 10) and line (length 40) at (20, 4, 10)" when two
/// line edges of `s` are parallel at a distance of 2·`radius` (within 1e-6 relative): the
/// two fillets would meet and use up the face between them. Only pairs for which
/// `roundable(centre, centre, direction)` holds count.
fn edges_two_radii_apart(
    s: &Selection,
    radius: f64,
    roundable: impl Fn([f64; 3], [f64; 3], [f64; 3]) -> bool,
) -> Option<String> {
    let lines: Vec<usize> = (0..s.items.len())
        .filter(|&i| s.items[i].kind == cad_kernel::GeomKind::Line)
        .collect();
    for (n, &i) in lines.iter().enumerate() {
        for &j in &lines[n + 1..] {
            let (p, q) = (&s.items[i], &s.items[j]);
            let (Some(d), Some(e)) = (p.direction, q.direction) else {
                continue;
            };
            if dot3(d, e).abs() < 1.0 - 1e-9 {
                continue;
            }
            let v = sub3(q.center, p.center);
            let across = sub3(v, scale3(d, dot3(v, d)));
            let gap = dot3(across, across).sqrt();
            if (gap - 2.0 * radius).abs() <= 1e-6 * (2.0 * radius).max(1.0)
                && roundable(p.center, q.center, d)
            {
                return Some(edges_text(p, q));
            }
        }
    }
    None
}

/// True when edge `e` is a shorter piece of edge `of`: both lines on one line, or both circles
/// on one circle, with `e` inside the box of `of`.
fn edge_piece_of(e: &cad_kernel::SubShape, of: &cad_kernel::SubShape) -> bool {
    use cad_kernel::GeomKind;
    if e.kind != of.kind || e.size >= of.size {
        return false;
    }
    let scale = 1.0 + dot3(of.center, of.center).sqrt() + of.size;
    let tol = 1e-7 * scale;
    let off_line = |x: [f64; 3], o: [f64; 3], d: [f64; 3]| {
        let v = sub3(x, o);
        let w = sub3(v, scale3(d, dot3(v, d)));
        dot3(w, w).sqrt()
    };
    let same_carrier = match (e.kind, of.kind) {
        (GeomKind::Line, GeomKind::Line) => match (e.direction, of.direction) {
            (Some(a), Some(b)) => {
                dot3(a, b).abs() > 1.0 - 1e-9 && off_line(e.center, of.center, b) <= tol
            }
            _ => false,
        },
        (GeomKind::Circle, GeomKind::Circle) => {
            match (e.radius, of.radius, e.axis, of.axis, e.origin, of.origin) {
                (Some(r), Some(s), Some(a), Some(b), Some(o), Some(p)) => {
                    (r - s).abs() <= tol
                        && dot3(a, b).abs() > 1.0 - 1e-9
                        && dot3(sub3(o, p), sub3(o, p)).sqrt() <= tol
                }
                _ => false,
            }
        }
        _ => false,
    };
    same_carrier
        && (0..3)
            .all(|j| e.bbox.min[j] >= of.bbox.min[j] - tol && e.bbox.max[j] <= of.bbox.max[j] + tol)
}

/// "edges line (length 40) at (20, 0, 10) and line (length 40) at (20, 4, 10)".
fn edges_text(p: &cad_kernel::SubShape, q: &cad_kernel::SubShape) -> String {
    let line = |x: &cad_kernel::SubShape| {
        let [cx, cy, cz] = x.center.map(short);
        format!("line (length {}) at ({cx}, {cy}, {cz})", short(x.size))
    };
    format!("edges {} and {}", line(p), line(q))
}

/// Error for a fillet or chamfer whose selection has only seams and smooth edges.
fn no_corner_error(pos: Pos, fname: &str, s: &Selection, joins: &[EdgeJoin]) -> LangError {
    let seams = s
        .indices
        .iter()
        .filter(|&&i| joins.get(i) == Some(&EdgeJoin::Seam))
        .count();
    let smooth = s.indices.len() - seams;
    let mut kinds = Vec::new();
    if seams > 0 {
        kinds.push(format!(
            "{seams} seam{} (the line that closes a cylinder, cone or sphere face)",
            if seams == 1 { "" } else { "s" }
        ));
    }
    if smooth > 0 {
        kinds.push(format!(
            "{smooth} smooth edge{} (the faces meet tangent, e.g. a flat side and a fillet)",
            if smooth == 1 { "" } else { "s" }
        ));
    }
    let mut lists = Lists::default();
    lists.edges("Selected", s);
    lists.err(
        pos,
        format!(
            "`{fname}`: the selection has {}, and no edge with a corner to {fname}.",
            kinds.join(" and "),
        ),
        "",
        format!(
            "Select the sharp edges next to them, where two faces meet at an angle, e.g. the \
             circle edges of a hole: `part.edges(\"%CIRCLE\", created_by=hole).{fname}(1)`."
        ),
    )
}

/// Where [`Eval::with_largest_radius`] puts its note in a fillet or chamfer message: after
/// the cause, before the details. Removed from every fillet and chamfer error.
const NOTE_AT: &str = "\u{1f}";

/// The lists of a fillet or chamfer error (edges, faces, points), kept out of its head so
/// that a reader of the first few hundred chars sees the cause, the radius note and the
/// hint: a list of at most 2 items goes to the end of the message, a longer one to the end
/// of the hint.
#[derive(Default)]
struct Lists {
    message: String,
    hint: String,
}

impl Lists {
    /// Adds "`label`: `text`." for a list of `n` items.
    fn add(&mut self, label: &str, text: &str, n: usize) {
        let part = format!(" {label}: {text}.");
        if n <= 2 {
            self.message.push_str(&part);
        } else {
            self.hint.push_str(&part);
        }
    }

    /// Adds the items of `s` ([`describe_selection`]).
    fn edges(&mut self, label: &str, s: &Selection) {
        self.add(label, &describe_selection(s), s.items.len());
    }

    /// Adds the items of `s` with their tags, up to [`MAX_EDGE_PROBES`].
    fn tagged(&mut self, label: &str, s: &Selection) {
        self.add(
            label,
            &describe_items(s, MAX_EDGE_PROBES, true),
            s.items.len(),
        );
    }

    /// Adds the points ([`describe_points`]).
    fn points(&mut self, kind: &str, points: &[[f64; 3]]) {
        self.add("Where", &describe_points(kind, points), points.len());
    }

    /// The error with the message `cause` (the radius note goes after it), then `more`
    /// and the short lists; the hint `hint`, then the long lists.
    fn err(
        &self,
        pos: Pos,
        cause: impl Into<String>,
        more: &str,
        hint: impl Into<String>,
    ) -> LangError {
        let cause = cause.into();
        let more = if more.is_empty() {
            String::new()
        } else {
            format!(" {}", more.trim_start())
        };
        err(
            pos,
            format!("{}{NOTE_AT}{more}{}", cause.trim_end(), self.message),
            format!("{}{}", hint.into().trim_end(), self.hint),
        )
    }
}

/// The cause sentence of a fillet or chamfer error whose edges fail alone, up to the count.
const FAIL_ALONE_CAUSE: &str = "Tried alone and with the selected edges they meet";

/// The hint of a fillet or chamfer error whose edges fail alone, when a smaller size may
/// work for them.
fn fail_alone_hint(fname: &str, size_name: &str) -> String {
    format!(
        "Leave the failing edges out (narrow the selector with `min_x=`... or `created_by=`), \
         {fname} the rest first, then the failing ones with a smaller {size_name}."
    )
}

/// "`fillet` in `r` failed on 3 edges": the head of a fillet or chamfer error.
/// The sentence before the faulty-contour list of a fillet error ([`faulty_contours`]).
const FAULTY_CONTOURS_CAUSE: &str = "OCCT names the contours where the fillet failed";

/// The edges of the contours that OCCT reports as failed in the fillet error `e` on `part`,
/// one group per OCCT status: "no starting solution on 2 edges [line (length 10) at
/// (0, 0, 5) tags body, ...]; walking failure on 1 edge [...]"; `None` when OCCT reports
/// none.
fn faulty_contours<K: Kernel>(k: &K, part: &K::Shape, e: &KernelError) -> Option<String> {
    let faults = e.fillet_faults();
    let edges = k.edges(part).ok()?;
    let mut groups: Vec<(cad_kernel::FilletFaultStatus, Vec<usize>)> = Vec::new();
    for f in faults {
        let at = match groups.iter().position(|(s, _)| *s == f.status) {
            Some(at) => at,
            None => {
                groups.push((f.status, Vec::new()));
                groups.len() - 1
            }
        };
        for i in f.edges {
            if i < edges.len() && !groups[at].1.contains(&i) {
                groups[at].1.push(i);
            }
        }
    }
    groups.retain(|(_, list)| !list.is_empty());
    if groups.is_empty() {
        return None;
    }
    let parts: Vec<String> = groups
        .into_iter()
        .map(|(status, indices)| {
            let s = Selection {
                entity: Entity::Edge,
                items: indices.iter().map(|&i| edges[i].clone()).collect(),
                indices,
            };
            format!("{} on {}", status.text(), describe_items(&s, 12, true))
        })
        .collect();
    Some(parts.join("; "))
}

/// One cause group of a failed fillet ([`Ev::cause_groups`]).
struct CauseGroup {
    /// What the error says about the group: "the edges ... and ... overlap (left out: ...)".
    text: String,
    /// The selected edges left out for it, as indices into the part's edges.
    leave: Vec<usize>,
    /// The edges it names (both edges of an overlapping pair), as indices into the part's
    /// edges: a later group that touches them is not independent.
    named: Vec<usize>,
    /// A group of OCCT faulty contours that the search may still widen by the selected edges
    /// that meet it at its ends.
    widen: bool,
}

/// How the search for the cause groups of a failed fillet ended ([`Ev::cause_groups`]).
enum CauseEnd {
    /// The fillet of the rest works; the number of its edges.
    Works(usize),
    /// The search stopped before the rest worked; the rounds run, and why.
    Stopped(usize, SearchStop),
    /// The rest fails and no further group was found; the number of its edges.
    NoCause(usize),
    /// The groups hold every selected edge.
    Empty,
}

/// Why the search for the cause groups of a failed fillet stopped ([`CauseEnd::Stopped`]).
#[derive(Clone, Copy)]
enum SearchStop {
    /// The round budget is spent.
    Rounds,
    /// The budget of kernel fillet builds (this many) is spent.
    Builds(usize),
    /// The probe's time limit stopped a trial.
    Probe,
}

/// The cause group of the pair `gap` of overlapping rounds of edges of `sel`: the first edge
/// of the pair is left out. `None` when an edge of the pair is not in `sel`.
fn pair_group(sel: &Selection, gap: &cad_kernel::EdgeGap) -> Option<CauseGroup> {
    let item = |i: usize| {
        sel.indices
            .iter()
            .position(|&x| x == i)
            .map(|n| describe_item(&sel.items[n], "length"))
    };
    let (p, q) = (item(gap.edges[0])?, item(gap.edges[1])?);
    Some(CauseGroup {
        text: format!(
            "the edges {p} and {q} are {} apart, and their rounds overlap (left out: {p})",
            short(gap.distance)
        ),
        leave: vec![gap.edges[0]],
        named: gap.edges.to_vec(),
        widen: false,
    })
}

/// Selector expressions of `var` (`p.edges(min_x=3.99, max_x=4.01, ...)`) that hold the
/// edges `group` (indices into `all`, the part's edges) and no other edge of `sharp` outside
/// `left` (every left-out edge): one box around the centres of the whole group when it is
/// exact, else one per edge.
fn leave_out_selectors(
    var: &str,
    all: &[SubShape],
    sharp: &Selection,
    group: &[usize],
    left: &[usize],
) -> Vec<String> {
    let centres: Vec<[f64; 3]> = group
        .iter()
        .filter_map(|&i| all.get(i).map(|e| e.center))
        .collect();
    let whole = centre_box(&centres);
    let exact = sharp
        .indices
        .iter()
        .zip(&sharp.items)
        .filter(|(_, e)| in_box(whole, e.center))
        .all(|(i, _)| left.contains(i));
    if exact {
        return vec![box_selector(var, whole)];
    }
    centres
        .iter()
        .map(|&c| box_selector(var, centre_box(&[c])))
        .collect()
}

/// A selector expression of `var` that holds exactly the sharp edges `group` (indices into
/// `all`, the part's edges, whose joins are `joins`): one box around the centres of the group
/// when no other sharp edge has its centre in it, else one box per edge joined by `+`. Smooth
/// edges in a box do not count: a fillet skips them. `None` when a box per edge still holds
/// another sharp edge.
fn exact_selector(
    var: &str,
    all: &[SubShape],
    joins: &[EdgeJoin],
    group: &[usize],
) -> Option<String> {
    let centres: Vec<[f64; 3]> = group
        .iter()
        .map(|&i| all.get(i).map(|e| e.center))
        .collect::<Option<_>>()?;
    let alone = |b: ([f64; 3], [f64; 3])| {
        (0..all.len()).all(|j| {
            group.contains(&j)
                || joins.get(j) != Some(&EdgeJoin::Sharp)
                || !in_box(b, all[j].center)
        })
    };
    let whole = centre_box(&centres);
    if alone(whole) {
        return Some(box_selector(var, whole));
    }
    let boxes: Vec<String> = centres
        .iter()
        .map(|&c| {
            let b = centre_box(&[c]);
            alone(b).then(|| box_selector(var, b))
        })
        .collect::<Option<_>>()?;
    Some(boxes.join(" + "))
}

/// The box around `pts` with two decimals, about 0.01 outside them (rounding noise of a
/// point does not add another 0.01).
fn centre_box(pts: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in pts {
        for c in 0..3 {
            lo[c] = lo[c].min(p[c]);
            hi[c] = hi[c].max(p[c]);
        }
    }
    let lo = lo.map(|v| ((v - 0.01) * 100.0 + 1e-6).floor() / 100.0);
    let hi = hi.map(|v| ((v + 0.01) * 100.0 - 1e-6).ceil() / 100.0);
    (lo, hi)
}

fn in_box((lo, hi): ([f64; 3], [f64; 3]), p: [f64; 3]) -> bool {
    (0..3).all(|c| p[c] >= lo[c] && p[c] <= hi[c])
}

/// `var.edges(min_x=.., max_x=.., ...)` for the box `(lo, hi)`.
fn box_selector(var: &str, (lo, hi): ([f64; 3], [f64; 3])) -> String {
    let keys: Vec<String> = ["x", "y", "z"]
        .iter()
        .enumerate()
        .map(|(c, axis)| {
            format!(
                "min_{axis}={}, max_{axis}={}",
                num(lo[c] + 0.0),
                num(hi[c] + 0.0)
            )
        })
        .collect();
    format!("{var}.edges({})", keys.join(", "))
}

/// Whether two points of one part are the same vertex, within 1e-6 of their size.
fn same_point(p: [f64; 3], q: [f64; 3]) -> bool {
    let scale = (0..3).fold(1.0_f64, |m, c| m.max(p[c].abs()).max(q[c].abs()));
    (0..3).all(|c| (p[c] - q[c]).abs() <= 1e-6 * scale)
}

fn fail_head(fname: &str, stmt: &str, s: &Selection) -> String {
    format!("`{fname}` in `{stmt}` failed on {}", count_items(s))
}

/// "3 edges", "1 face": the number of items of `s`.
fn count_items(s: &Selection) -> String {
    let n = s.items.len();
    let noun = match s.entity {
        Entity::Edge => "edge",
        Entity::Face => "face",
    };
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

/// "3 edges [line (length 10) at (0, 0, 5), ...]" or "1 face [plane (area 1200) at
/// (20, 15, 20)]", at most 6 listed.
fn describe_selection(s: &Selection) -> String {
    describe_items(s, 6, false)
}

/// ``select fillet `r` 1 edge +7 tangent (2 smooth skipped) x 0..40 y 0..20 z=10``: the
/// count of `picked` items, the edges `added` by tangent propagation, the `skipped` smooth
/// edges, and the bbox of picked and added items (an axis without extent as one value).
fn echo_line(
    fname: &str,
    stmt: &str,
    picked: &Selection,
    added: &[SubShape],
    skipped: usize,
) -> Echo {
    let noun = match picked.entity {
        Entity::Edge => "edge",
        Entity::Face => "face",
    };
    let n = picked.items.len();
    let mut out = format!(
        "select {fname} `{stmt}` {n} {noun}{}",
        if n == 1 { "" } else { "s" }
    );
    if !added.is_empty() {
        out.push_str(&format!(" +{} tangent", added.len()));
    }
    if skipped > 0 {
        out.push_str(&format!(" ({skipped} smooth skipped)"));
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for item in picked.items.iter().chain(added) {
        for i in 0..3 {
            lo[i] = lo[i].min(item.bbox.min[i]);
            hi[i] = hi[i].max(item.bbox.max[i]);
        }
    }
    if lo.iter().chain(&hi).any(|v| !v.is_finite()) {
        return Echo {
            line: out.clone(),
            short: out,
        };
    }
    let scale = (0..3).fold(0.0_f64, |m, i| {
        m.max(hi[i] - lo[i]).max(lo[i].abs()).max(hi[i].abs())
    });
    let axes: Vec<String> = ["x", "y", "z"]
        .iter()
        .enumerate()
        .map(|(i, axis)| {
            let (a, b) = (fixed(lo[i], scale), fixed(hi[i], scale));
            if a == b {
                format!("{axis}={a}")
            } else {
                format!("{axis} {a}..{b}")
            }
        })
        .collect();
    Echo {
        line: format!("{out} {}", axes.join(" ")),
        short: out,
    }
}

/// "open toward -Y" or, when the drafted faces lean different ways, "open toward +Z 2
/// faces, -Z 1 face": the directions in which the drafted faces open (outer walls narrower,
/// pockets wider along them). `dots` holds the mean outward normal of each drafted face dotted
/// with the unit `pull`; a face whose normal leans toward `pull` opens toward it. `None` when
/// `dots` is empty.
fn draft_openings(dots: &[f64], pull: [f64; 3]) -> Option<String> {
    let up = dots.iter().filter(|&&d| d > 0.0).count();
    let down = dots.len() - up;
    let word = |sign: f64| direction_text(pull.map(|c| sign * c));
    let faces = |n: usize| format!("{n} face{}", if n == 1 { "" } else { "s" });
    match (up, down) {
        (0, 0) => None,
        (_, 0) => Some(format!("open toward {}", word(1.0))),
        (0, _) => Some(format!("open toward {}", word(-1.0))),
        _ => Some(format!(
            "open toward {} {}, {} {}",
            word(1.0),
            faces(up),
            word(-1.0),
            faces(down)
        )),
    }
}

/// `+X` ... `-Z` for a unit vector along an axis, else `[0, 0.342, 0.94]`: a direction the
/// language accepts.
fn direction_text(v: [f64; 3]) -> String {
    for (i, axis) in ["X", "Y", "Z"].iter().enumerate() {
        if (v[i].abs() - 1.0).abs() < 1e-9 {
            return format!("{}{axis}", if v[i] > 0.0 { "+" } else { "-" });
        }
    }
    let c: Vec<String> = v.iter().map(|&x| num((x * 1e3).round() / 1e3)).collect();
    format!("[{}]", c.join(", "))
}

/// Area-weighted mean outward unit normal of a face mesh (triangles wound outward); `None`
/// for a mesh without area.
fn mean_normal(m: &cad_kernel::Mesh) -> Option<[f64; 3]> {
    let mut s = [0.0; 3];
    let mut area = 0.0;
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.positions[i as usize]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let x = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        area += (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
        for j in 0..3 {
            s[j] += x[j];
        }
    }
    (area > 0.0).then(|| s.map(|c| c / area))
}

/// Wall-clock limit of the search for the largest radius in a fillet error; none while
/// [`deadline::limits_lifted`].
const NOTE_SEARCH_BUDGET: Duration = Duration::from_secs(2);

/// Test hook: runs `f` with the fillet-error radius search of this thread limited to
/// `probes` fillet trials instead of [`NOTE_SEARCH_BUDGET`]. The note then takes the form of
/// a search stopped at its limit, whatever the machine load.
pub fn with_note_search_probes<R>(probes: usize, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<usize>);
    impl Drop for Restore {
        fn drop(&mut self) {
            NOTE_SEARCH_PROBES.with(|p| p.set(self.0));
        }
    }
    let _restore = Restore(NOTE_SEARCH_PROBES.with(|p| p.replace(Some(probes))));
    f()
}

/// Test hook: the number of fillet trials at the nudged radius this thread has made so far.
pub fn fillet_nudges() -> usize {
    NUDGES.with(Cell::get)
}

/// Test hook: the number of two-step trials (a first step on the convex or the concave edges
/// of a selection whose edges fail only all together) this thread has made so far.
pub fn fillet_two_steps() -> usize {
    TWO_STEPS.with(Cell::get)
}

/// Test hook: the number of kernel fillets or chamfers this thread has made so far to round
/// the groups of a selection that do not touch one after the other.
pub fn fillet_chain_steps() -> usize {
    CHAIN_STEPS.with(Cell::get)
}

/// Test hook: the number of kernel fillets this thread has made so far to close corners that
/// OCCT cannot close at the requested radius (at most [`MAX_RELIEF_CALLS`] per statement).
pub fn fillet_reliefs() -> usize {
    RELIEFS.with(Cell::get)
}

/// A fillet that fails at radius R is tried once more at R · (1 − `NUDGE`).
const NUDGE: f64 = 1e-4;

/// An edge at a corner that OCCT cannot close at radius R gets R · (1 − `RELIEF`).
const RELIEF: f64 = 0.01;

/// The most kernel fillets of one search for the edges that need [`RELIEF`].
const MAX_RELIEF_CALLS: usize = 16;

/// The second radius, as a fraction of the requested one, of the uniform fillet whose volume
/// checks the result; the first is 1 − [`RELIEF`].
const RELIEF_REFERENCE: f64 = 0.95;

/// Largest relative error of the volume change of a fillet with relieved edges. The radius of
/// those edges alone makes up to 0.02 (their change is 2 % smaller); the rest is for the
/// square law, which corners and curved edges do not follow exactly.
const RELIEF_VOLUME_TOL: f64 = 0.03;

/// A fillet with a smaller radius on one edge at each corner that OCCT cannot close.
struct Relieved<S> {
    shape: S,
    /// The radius of `edges`.
    used: f64,
    edges: Vec<SubShape>,
    corners: Vec<[f64; 3]>,
}

impl<S> Relieved<S> {
    /// "fillet in `r`: R2 rounded as R1.98 on 1 edge at the corner (1, 2, 3), which OCCT
    /// cannot close at R2: spline (length 10) at (1, 2, 4). All other edges have R2".
    fn note(&self, stmt: &str, radius: f64) -> String {
        let (n, at) = (self.edges.len(), radius_text(radius));
        let plural = if n == 1 { "" } else { "s" };
        let (corners, which) = if self.corners.len() == 1 {
            ("the corner", "which")
        } else {
            ("the corners", "each of which")
        };
        let points: Vec<String> = self
            .corners
            .iter()
            .map(|p| {
                let [x, y, z] = p.map(short);
                format!("({x}, {y}, {z})")
            })
            .collect();
        let edges: Vec<String> = self
            .edges
            .iter()
            .map(|e| describe_item(e, "length"))
            .collect();
        format!(
            "fillet in `{stmt}`: R{at} rounded as R{} on {n} edge{plural} at {corners} {}, \
             {which} OCCT cannot close at R{at}: {}. All other edges have R{at}",
            radius_text(self.used),
            points.join(" and "),
            edges.join(", "),
        )
    }
}

thread_local! {
    /// The count of [`fillet_nudges`].
    static NUDGES: Cell<usize> = const { Cell::new(0) };
    /// The count of [`fillet_two_steps`].
    static TWO_STEPS: Cell<usize> = const { Cell::new(0) };
    /// The count of [`fillet_chain_steps`].
    static CHAIN_STEPS: Cell<usize> = const { Cell::new(0) };
    /// The count of [`fillet_reliefs`].
    static RELIEFS: Cell<usize> = const { Cell::new(0) };
    /// The trial limit of [`with_note_search_probes`]; `None`: the wall-clock budget holds.
    static NOTE_SEARCH_PROBES: Cell<Option<usize>> = const { Cell::new(None) };
    /// The count of [`fillet_cause_rounds`].
    static CAUSE_ROUNDS: Cell<usize> = const { Cell::new(0) };
    /// The round limit of [`with_cause_search_rounds`]; `None`: [`MAX_CAUSE_ROUNDS`].
    static CAUSE_ROUNDS_LIMIT: Cell<Option<usize>> = const { Cell::new(None) };
    /// The count of [`fillet_cause_builds`].
    static CAUSE_BUILDS: Cell<usize> = const { Cell::new(0) };
    /// The build limit of [`with_cause_search_builds`]; `None`: [`MAX_CAUSE_BUILDS`].
    static CAUSE_BUILDS_LIMIT: Cell<Option<usize>> = const { Cell::new(None) };
    /// The build of [`with_cause_search_stop_at`].
    static CAUSE_STOP_AT: Cell<Option<usize>> = const { Cell::new(None) };
    /// The build budget of the cause search that runs on this thread ([`Ev::fillet_build`]).
    static CAUSE_SEARCH: Cell<Option<SearchBuilds>> = const { Cell::new(None) };
    /// The count of [`fillet_order_builds`].
    static ORDER_BUILDS: Cell<usize> = const { Cell::new(0) };
    /// The build limit of [`with_order_search_builds`]; `None`: the constants hold.
    static ORDER_BUILDS_LIMIT: Cell<Option<usize>> = const { Cell::new(None) };
    /// The build of [`with_order_search_stop_at`].
    static ORDER_STOP_AT: Cell<Option<usize>> = const { Cell::new(None) };
    /// The build budget of the order trial that runs on this thread ([`Ev::order_build`]).
    static ORDER_SEARCH: Cell<Option<OrderBuilds>> = const { Cell::new(None) };
}

/// At most this many kernel fillet builds in one search for an order of a fail-together
/// selection that works ([`Ev::order_search`]): the first and second steps of each order,
/// the radius search of the second step and the one-statement radius search. Two builds of
/// it are for each of the [`MAX_OPEN_SPLITS`] open face splits and the [`MAX_CHAIN_SPLITS`]
/// single-chain splits, so that those leave the radius searches the builds they have
/// without them.
pub const MAX_ORDER_BUILDS: usize = 20 + 2 * (MAX_OPEN_SPLITS + MAX_CHAIN_SPLITS);

/// At most this many splits of a selection into two groups (by the faces the edges lie on)
/// in one [`Ev::order_search`]; each split is tried in both orders.
const MAX_ORDER_SPLITS: usize = 3;

/// At most this many more splits in one [`Ev::order_search`] whose first group is the
/// selected edges on one face whose tangent chains reach selected edges off that face (an
/// open face group). The kernel runs the first step's fillet on along those chains; that
/// often works where the same edges listed one by one fail. Each is tried in that order
/// only (the other edges first would round the group too), after the plain face splits,
/// the group on the largest face first.
const MAX_OPEN_SPLITS: usize = 2;

/// At most this many more splits in one [`Ev::order_search`] whose first group is a single
/// tangent chain of an open face group (the group's edges on that chain), after the open
/// face groups: where the whole group fails as the first step, one of its chains often
/// works. Each is tried with its chain first only, the chain with the fewest selected edges
/// first.
const MAX_CHAIN_SPLITS: usize = 2;

/// The kernel fillet builds of the trial of an earlier-round order hint
/// ([`Ev::earlier_order_fails`]): the edges on the round's input, then the round's edges.
pub const EARLIER_ORDER_BUILDS: usize = 2;

/// The time an order search may take while the time limits hold
/// ([`deadline::limits_lifted`]); checked between kernel builds.
const ORDER_SEARCH_BUDGET: Duration = Duration::from_secs(30);

/// Test hook: the number of kernel fillet builds that the order searches and order trials of
/// failed fillets on this thread have run so far.
pub fn fillet_order_builds() -> usize {
    ORDER_BUILDS.with(Cell::get)
}

/// Test hook: runs `f` with each order search and order trial of a failed fillet on this
/// thread limited to `builds` kernel fillet builds.
pub fn with_order_search_builds<R>(builds: usize, f: impl FnOnce() -> R) -> R {
    with_cell(&ORDER_BUILDS_LIMIT, Some(builds), f)
}

/// Test hook: runs `f` with build `nth` (1 = the first) of each order search and order
/// trial of a failed fillet on this thread stopped by the diagnosis probe as a trial that
/// ran too long ([`cad_kernel::testing::inject_probe_stop_at`]).
pub fn with_order_search_stop_at<R>(nth: usize, f: impl FnOnce() -> R) -> R {
    with_cell(&ORDER_STOP_AT, Some(nth), f)
}

/// At most this many rounds of leave-out-and-retry search for the cause groups of a failed
/// fillet ([`Ev::cause_groups`]); each round tries the rest once (a kernel fillet, the
/// two-step and the chain-by-chain way) and looks for the next group.
const MAX_CAUSE_ROUNDS: usize = 4;

/// At most this many kernel fillet builds in one search for the cause groups of a failed
/// fillet ([`Ev::cause_groups`]), over all its rounds: the fillets of the rest, their
/// two-step and chain-by-chain fallbacks and the overlapping-pair probes. One round can take
/// ten or more builds, and one build of a large part can take 20 s.
const MAX_CAUSE_BUILDS: usize = 16;

/// The kernel fillet builds of the running cause search ([`Ev::fillet_build`]).
#[derive(Clone, Copy)]
struct SearchBuilds {
    /// Builds run so far.
    done: usize,
    /// Builds allowed.
    cap: usize,
    /// A build was refused because the budget was spent.
    refused: bool,
}

/// The kernel fillet builds of the running order search or order trial ([`Ev::order_build`]).
#[derive(Clone, Copy)]
struct OrderBuilds {
    /// Builds run so far.
    done: usize,
    /// Builds allowed.
    cap: usize,
    /// A build was refused because the budget was spent.
    refused: bool,
    /// When the search started.
    start: Instant,
}

/// A first step of an order in [`Ev::order_search`]: its edges (positions in the selection)
/// and its outcome.
struct FirstStep<S> {
    edges: Vec<usize>,
    result: FirstResult<S>,
}

/// The outcome of a first step of an order in [`Ev::order_search`].
enum FirstResult<S> {
    Works(Rc<S>),
    Fails,
    /// The diagnosis probe stopped it: it ran too long.
    Slow,
}

impl<S> Clone for FirstResult<S> {
    fn clone(&self) -> Self {
        match self {
            FirstResult::Works(s) => FirstResult::Works(Rc::clone(s)),
            FirstResult::Fails => FirstResult::Fails,
            FirstResult::Slow => FirstResult::Slow,
        }
    }
}

/// The outcome of one build of [`Ev::order_search`] ([`Ev::order_step`]).
enum Trial<S> {
    Works(S),
    Fails,
    /// The diagnosis probe's call limit stopped it; the search goes on.
    Slow,
    /// The budget refused it, or the time window or an earlier stop of the probe stopped
    /// it: the search ends.
    Stopped,
}

/// An order of [`Ev::order_search`] whose first step works and whose second step fails with
/// the full size.
struct Viable<S> {
    /// The first group (positions in the selection).
    first: Vec<usize>,
    /// The result of the first step.
    r1: Rc<S>,
    /// The second group's edges on `r1`.
    again: Vec<usize>,
    /// The two groups as the message names them.
    d1: String,
    d2: String,
}

/// An order of [`Ev::order_search`] that works with the full size in both steps: its result.
struct Applied<S> {
    shape: S,
    /// The two groups as the message names them, the first group first.
    d1: String,
    d2: String,
}

/// Outcome of [`Ev::order_search`].
struct OrderSearch<S> {
    /// The orders tried with the full size that fail, as the message names them.
    tried: Vec<String>,
    /// The orders whose trial with the full size the diagnosis probe stopped (it ran too
    /// long), as the message names them.
    slow: Vec<String>,
    /// An order that works with the full size in both steps; the fillet uses it.
    applied: Option<Applied<S>>,
    /// A way out that works with a smaller size.
    recipe: Option<OrderRecipe>,
    /// The build budget or the time ran out, or the time window stopped a build.
    spent: bool,
    /// An order or a radius worked, but no selector holds exactly its edges.
    unwritable: bool,
}

/// Statements that replace a failed fillet statement; cadai ran them.
struct OrderRecipe {
    statements: Vec<String>,
    /// What each statement rounds, with which radius.
    about: String,
}

/// "1 edge", "3 edges".
fn count_edges(n: usize) -> String {
    format!("{n} edge{}", if n == 1 { "" } else { "s" })
}

/// Test hook: runs `f` with the search for the cause groups of a failed fillet on this
/// thread limited to `rounds` rounds instead of [`MAX_CAUSE_ROUNDS`].
pub fn with_cause_search_rounds<R>(rounds: usize, f: impl FnOnce() -> R) -> R {
    with_cell(&CAUSE_ROUNDS_LIMIT, Some(rounds), f)
}

/// Test hook: the number of rounds of the search for the cause groups of a failed fillet
/// this thread has run so far.
pub fn fillet_cause_rounds() -> usize {
    CAUSE_ROUNDS.with(Cell::get)
}

/// Runs `f` with the thread-local `cell` set to `value`, and restores it after.
fn with_cell<T: Copy + 'static, R>(
    cell: &'static std::thread::LocalKey<Cell<T>>,
    value: T,
    f: impl FnOnce() -> R,
) -> R {
    struct Restore<T: Copy + 'static>(&'static std::thread::LocalKey<Cell<T>>, T);
    impl<T: Copy + 'static> Drop for Restore<T> {
        fn drop(&mut self) {
            self.0.with(|c| c.set(self.1));
        }
    }
    let _restore = Restore(cell, cell.with(|c| c.replace(value)));
    f()
}

/// Test hook: runs `f` with the search for the cause groups of a failed fillet on this
/// thread limited to `builds` kernel fillet builds per search instead of
/// [`MAX_CAUSE_BUILDS`].
pub fn with_cause_search_builds<R>(builds: usize, f: impl FnOnce() -> R) -> R {
    with_cell(&CAUSE_BUILDS_LIMIT, Some(builds), f)
}

/// Test hook: the number of kernel fillet builds that the searches for the cause groups of
/// failed fillets on this thread have run so far.
pub fn fillet_cause_builds() -> usize {
    CAUSE_BUILDS.with(Cell::get)
}

/// Test hook: runs `f` with the probe of each search for the cause groups of a failed fillet
/// on this thread stopped in its `nth` kernel fillet build (1 = the first), as a build that
/// runs past the probe's time limit. The stop ends the evaluation's time window, so every
/// later long operation of the evaluation fails at once.
pub fn with_cause_search_stop_at<R>(nth: usize, f: impl FnOnce() -> R) -> R {
    with_cell(&CAUSE_STOP_AT, Some(nth), f)
}

/// The finest `max_fillet` tolerance, as a fraction of the part size: it bounds the number of
/// probes (about 2 × log2(1e6) ≈ 40).
const MAX_FILLET_MIN_TOL: f64 = 1e-6;

/// Outcome of [`largest_working`].
enum Largest {
    /// `radius` works. With `complete`, every radius from `radius + step(radius)` up fails.
    Found { radius: f64, complete: bool },
    /// No radius worked down to `smallest`, the last one tried.
    None { smallest: f64 },
    /// The budget ran out before a radius worked; `smallest` is the last one tried.
    OutOfTime { smallest: f64 },
    /// The run's time window stopped a probe.
    Stopped(KernelError),
}

/// The largest radius below `hi` (which fails) for which `works` holds: halves from `hi`
/// until one works, not below `floor`, then bisects until the gap to the smallest failing
/// radius is at most `step(lo)`. Assumes that every radius below one that works works too.
/// `budget` is checked between probes.
fn largest_working(
    works: &mut dyn FnMut(f64) -> Result<bool, KernelError>,
    hi: f64,
    floor: f64,
    step: &dyn Fn(f64) -> f64,
    budget: Option<Duration>,
) -> Largest {
    let start = Instant::now();
    let probe_limit = NOTE_SEARCH_PROBES.with(Cell::get);
    let probes = Cell::new(0usize);
    let mut works = |r: f64| {
        probes.set(probes.get() + 1);
        works(r)
    };
    let out_of_time = || match (budget, probe_limit) {
        (None, _) => false,
        (Some(_), Some(n)) => probes.get() >= n,
        (Some(b), None) => !deadline::limits_lifted() && start.elapsed() >= b,
    };
    let mut hi = hi;
    let mut r = hi / 2.0;
    let mut smallest = hi;
    let mut lo = loop {
        if r < floor * (1.0 - 1e-12) {
            return Largest::None { smallest };
        }
        if out_of_time() {
            return Largest::OutOfTime { smallest };
        }
        match works(r) {
            Err(e) => return Largest::Stopped(e),
            Ok(true) => break r,
            Ok(false) => {
                smallest = r;
                hi = r;
                r /= 2.0;
            }
        }
    };
    while hi - lo > step(lo) {
        if out_of_time() {
            return Largest::Found {
                radius: lo,
                complete: false,
            };
        }
        let mid = 0.5 * (lo + hi);
        match works(mid) {
            Err(e) => return Largest::Stopped(e),
            Ok(true) => lo = mid,
            Ok(false) => hi = mid,
        }
    }
    Largest::Found {
        radius: lo,
        complete: true,
    }
}

/// `v` (> 0) rounded down to 2 significant digits and written with all of them, also below
/// the 4 decimals of [`short`]: 0.3984 → "0.39", 12.7 → "12", 0.0000384 → "0.000038".
fn sig2_down(v: f64) -> String {
    let decimals = (1 - v.log10().floor() as i32).max(0) as usize;
    format!("{:.*}", decimals, round_down_2(v))
}

/// True when OCCT's draft ran into the draft's own time limit (the kernel's message): the
/// cause is a slow intersection, not a limit of the angle.
fn is_draft_hang(e: &KernelError) -> bool {
    e.message.contains("OCCT did not finish `draft`")
}

/// `v` (> 0) rounded down to 3 significant digits and written with all of them: 14.893 →
/// "14.8", 59.56 → "59.5", 3.7487 → "3.74".
fn sig3_down(v: f64) -> String {
    let digits = 2 - v.log10().floor() as i32;
    let scale = 10f64.powi(digits);
    format!("{:.*}", digits.max(0) as usize, (v * scale).floor() / scale)
}

/// `v` (> 0) rounded down to 2 significant digits: 0.3984 → 0.39, 12.7 → 12.
fn round_down_2(v: f64) -> f64 {
    let scale = 10f64.powi(1 - v.log10().floor() as i32);
    (v * scale).floor() / scale
}

/// Like [`describe_selection`], with at most `shown` items and, if `tags`, each item's tags
/// ("line (length 20) at (5, 10, 12) tags rib, s").
fn describe_items(s: &Selection, shown: usize, tags: bool) -> String {
    let (noun, size_name) = match s.entity {
        Entity::Edge => ("edge", "length"),
        Entity::Face => ("face", "area"),
    };
    let n = s.items.len();
    let mut parts: Vec<String> = s
        .items
        .iter()
        .take(shown)
        .map(|e| {
            let mut item = describe_item(e, size_name);
            if tags && !e.tags.is_empty() {
                item.push_str(&format!(" tags {}", e.tags.join(", ")));
            }
            item
        })
        .collect();
    if n > shown {
        parts.push(format!("and {} more", n - shown));
    }
    let plural = if n == 1 { "" } else { "s" };
    format!("{n} {noun}{plural} [{}]", parts.join(", "))
}

/// "circle (radius 12) at (0, 0, 10)"; `size_name` names the size of an item without a
/// radius ("length" for edges, "area" for faces).
fn describe_item(e: &cad_kernel::SubShape, size_name: &str) -> String {
    let [x, y, z] = e.center.map(short);
    let size = match e.radius {
        Some(r) => format!("radius {}", short(r)),
        None => format!("{size_name} {}", short(e.size)),
    };
    format!("{} ({size}) at ({x}, {y}, {z})", e.kind.name())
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

/// A radius with enough digits that a radius nudged by [`NUDGE`] differs from it in the
/// text: "2", "1.9998", "2.00004", "0.49995".
fn radius_text(v: f64) -> String {
    let digits = (5 - v.abs().log10().floor() as i32).max(4) as usize;
    let s = format!("{v:.digits$}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A number with 3 significant digits, without trailing zeros, and every integer digit: "2.41", "84.8", "1234".
fn sig3(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return short(v);
    }
    let digits = (2 - v.abs().log10().floor() as i32).max(0) as usize;
    let s = format!("{v:.digits$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

/// A 2D point with [`short`] numbers: "[7.0711, 0]".
fn short_pt(p: [f64; 2]) -> String {
    format!("[{}, {}]", short(p[0]), short(p[1]))
}

/// The outcome of one statement at `pos`, checked against the time window: a long kernel
/// operation stopped in it fails the statement even if a fallback hid that error. An error
/// keeps its position and gets the stop as its message.
fn stopped_in<T>(out: Result<T, LangError>, pos: Pos) -> Result<T, LangError> {
    let Some(hit) = deadline::take_hit() else {
        return out;
    };
    let mut e = match out {
        Ok(_) => err(pos, String::new(), String::new()),
        Err(e) if e.message.contains(&hit.message) => return Err(e),
        Err(e) => e,
    };
    e.message = hit.message;
    e.hint = DEADLINE_HINT.to_string();
    Err(e)
}

/// The time one trial call of a fillet or chamfer diagnosis may take, from the time the
/// failed call took: ten times as long, at least [`PROBE_CALL_MIN`]; none while
/// [`deadline::limits_lifted`].
fn probe_limit(failed_call: Duration) -> Duration {
    if deadline::limits_lifted() {
        return deadline::LIFTED;
    }
    (failed_call * 10).max(PROBE_CALL_MIN)
}

/// The shortest time limit of one trial call after a failed operation.
const PROBE_CALL_MIN: Duration = Duration::from_secs(5);

const DEADLINE_HINT: &str = "Follow the way out in the message, or raise the time limit.";

/// The face that the message of an unmeshable result names ("plane face at (x, y, z)"), or
/// the whole message if it names none.
fn unmeshable_face(message: &str) -> String {
    message
        .split_once("cannot be triangulated: ")
        .and_then(|(_, rest)| rest.split_once(". "))
        .map_or_else(|| message.to_string(), |(face, _)| face.to_string())
}

/// A kernel error reported at the source position of the operation that caused it.
fn kernel_err(pos: Pos, what: &str, e: KernelError) -> LangError {
    if e.is_deadline() {
        return err(pos, format!("{what} failed: {}", e.message), DEADLINE_HINT);
    }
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
            Kind::Faces => "faces of the part like `part.faces(\">Z\")`",
            Kind::Points3 => "a 3D point like `[10, 5, 0]` or a list of them",
            Kind::Vec2 => "a 2D point like `[3, 4]`",
            Kind::Plane => {
                "a plane like `XY`, `XZ`, `YZ`, `XY.offset(5)`, `plane(...)` or a planar face \
                 like `part.face(\">Z\")`"
            }
            Kind::Profile => {
                "a profile like `rect(10, 5)`, `circle(3)`, `polygon([[0, 0], [4, 0], [0, 3]])` \
                 or `polyline(...)`"
            }
            Kind::Points => "a list of 2D points like `[[0, 0], [10, 0], [0, 5]]`",
            Kind::Points2 => "a 2D point like `[20, 20]` or a list of them",
            Kind::Items => {
                "a list of circles and 2D points like `[circle(20), circle(8, at=[80, 0])]`"
            }
            Kind::Str => "a string like `\"arc\"`",
            Kind::Path3 => {
                "a 3D path like `path3d([[0, 0, 0], [0, 0, 15], tangent_arc([10, 0, 25])])`"
            }
            Kind::Profiles => {
                "a list of profiles on different planes like `[rect(20, 20), circle(8, \
                 plane=XY.offset(25))]`"
            }
            Kind::Shapes => {
                "a list of shapes like `group([hole1, hole2, hole3])`, or a list of profiles \
                 like `group([circle(3), circle(3, at=[12, 0])])`"
            }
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

    /// Position of argument `i`, or of the call if the argument is not given.
    fn arg_pos(&self, i: usize) -> Pos {
        self.slot(i).map_or(self.call, |s| s.1)
    }

    /// Parameter `i` as a pattern copy count: an integer in 1..=`MAX_PATTERN_COUNT`.
    fn pattern_count(&self, i: usize) -> Result<usize, LangError> {
        let n = self.num(i)?;
        if n.fract() == 0.0 && (1.0..=MAX_PATTERN_COUNT as f64).contains(&n) {
            return Ok(n as usize);
        }
        Err(err(
            self.arg_pos(i),
            format!(
                "`{}` count = {n} is not valid; it must be a whole number from 1 to \
                 {MAX_PATTERN_COUNT}.",
                self.b.names[0]
            ),
            "Give the number of copies including the original, e.g. 6 for six holes on a \
             bolt circle.",
        ))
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

    /// Parameter `i`: a selection of faces, with the shape it was picked from and its position.
    #[allow(clippy::type_complexity)]
    fn faces(&self, i: usize) -> Result<(Rc<Selection>, Rc<S>, Pos), LangError> {
        let fname = self.b.names[0];
        match self.slot(i) {
            Some((Value::Selection(sel, src), pos)) => {
                if sel.entity != Entity::Face {
                    return Err(err(
                        *pos,
                        format!(
                            "`{fname}` works on faces, but the selection has {}.",
                            sel.entity.plural()
                        ),
                        format!(
                            "Use `faces(...)` or `face(...)` instead of `edges(...)`; e.g. \
                             `part.{fname}(part.faces(\">Z\"), ...)` uses the top face."
                        ),
                    ));
                }
                Ok((Rc::clone(sel), Rc::clone(src), *pos))
            }
            Some((v, pos)) => Err(self.type_err(i, "a selection of faces", v, *pos)),
            None => unreachable!("face arguments are required"),
        }
    }

    /// Parameter `i`: one 3D point `[x, y, z]` or a list of them, each with its position.
    fn points3(&self, i: usize) -> Result<Vec<([f64; 3], Pos)>, LangError> {
        let fname = self.b.names[0];
        let pname = self.b.params[i].names[0];
        let one = |v: &Value<S>, pos: Pos| match v {
            Value::Vector(c) if c.len() == 3 => Ok([c[0], c[1], c[2]]),
            Value::Vector(c) => Err(err(
                pos,
                format!(
                    "a point of `{fname}` `{pname}` must have 3 numbers [x, y, z] (global \
                     coordinates), got {}.",
                    c.len()
                ),
                "Write the point as `[x, y, z]` on the face, e.g. `at=[15, 20, 10]` on a top \
                 face at z = 10.",
            )),
            v => Err(self.type_err(i, "a 3D point [x, y, z] or a list of them", v, pos)),
        };
        match self.slot(i) {
            Some((Value::List(items), _)) => {
                items.iter().map(|(v, p)| Ok((one(v, *p)?, *p))).collect()
            }
            Some((v, pos)) => Ok(vec![(one(v, *pos)?, *pos)]),
            None => unreachable!("point arguments are required"),
        }
    }

    fn opt_num(&self, i: usize) -> Result<Option<f64>, LangError> {
        match self.slot(i) {
            None => Ok(None),
            Some(_) => self.num(i).map(Some),
        }
    }

    fn opt_bool(&self, i: usize) -> Result<Option<bool>, LangError> {
        match self.slot(i) {
            None => Ok(None),
            Some(_) => self.bool(i).map(Some),
        }
    }

    fn opt_str(&self, i: usize) -> Result<Option<&str>, LangError> {
        match self.slot(i) {
            None => Ok(None),
            Some((Value::Str(s), _)) => Ok(Some(s)),
            Some((v, pos)) => Err(self.type_err(i, "a string", v, *pos)),
        }
    }

    fn opt_vec3(&self, i: usize) -> Result<Option<[f64; 3]>, LangError> {
        match self.slot(i) {
            None => Ok(None),
            Some(_) => self.vec3(i).map(Some),
        }
    }

    fn vec2(&self, i: usize) -> Result<[f64; 2], LangError> {
        match self.slot(i) {
            Some((v, pos)) => self.point(i, v, *pos),
            None => match self.b.params[i].default {
                Default::Vec2(v) => Ok(v),
                _ => unreachable!("required arguments are checked before apply"),
            },
        }
    }

    /// Lower left corner of a `rect` of size `w` × `h` in plane coordinates. A given point is
    /// the centre (`at=[x, y]` or `center=[x, y]`), with `center=false` the corner; without a
    /// point the plane origin is the corner, with `center=true` the centre.
    fn rect_corner(&self, w: f64, h: f64) -> Result<[f64; 2], LangError> {
        const CENTER_SLOT: usize = 3;
        const AT_SLOT: usize = 4;
        let given = self.slot(AT_SLOT).is_some();
        let (point, centred) = match self.slot(CENTER_SLOT) {
            Some((v @ Value::Vector(_), pos)) => {
                if given {
                    return Err(err(
                        *pos,
                        "the centre of `rect` is given twice: `at` and `center`.",
                        "Give the centre once, as `at=[x, y]`; `center=` is `true` or `false`.",
                    ));
                }
                (self.point(CENTER_SLOT, v, *pos)?, true)
            }
            slot => {
                let centred = match slot {
                    Some(_) => self.bool(CENTER_SLOT)?,
                    None => given,
                };
                let point = if given {
                    self.vec2(AT_SLOT)?
                } else {
                    [0.0, 0.0]
                };
                (point, centred)
            }
        };
        Ok(if centred {
            [point[0] - w / 2.0, point[1] - h / 2.0]
        } else {
            point
        })
    }

    /// A 2D point value of parameter `i` (also used for list items).
    fn point(&self, i: usize, v: &Value<S>, pos: Pos) -> Result<[f64; 2], LangError> {
        match v {
            Value::Vector(c) if c.len() == 2 => Ok([c[0], c[1]]),
            Value::Vector(c) => Err(err(
                pos,
                format!(
                    "a point of `{}` must have 2 numbers [x, y] (plane coordinates), got {}.",
                    self.b.names[0],
                    c.len()
                ),
                "Write 2D points as `[x, y]`; the plane places them in 3D.",
            )),
            v => Err(self.type_err(i, "a 2D point [x, y]", v, pos)),
        }
    }

    fn plane(&self, i: usize) -> Result<Plane, LangError> {
        match self.slot(i) {
            Some((Value::Plane(p), _)) => Ok(*p),
            Some((Value::Selection(sel, _), pos)) => face_plane(sel, *pos, self.b.names[0], None),
            Some((v, pos)) => Err(self.type_err(i, "a plane", v, *pos)),
            None => match self.b.params[i].default {
                Default::Xy => Ok(PLANE_XY),
                _ => unreachable!("required arguments are checked before apply"),
            },
        }
    }

    /// Parameter `i` when it holds a profile, for operations that take a shape or a profile.
    fn profile_slot(&self, i: usize) -> Option<(Rc<S>, Plane)> {
        match self.slot(i) {
            Some((Value::Profile(s, p), _)) => Some((Rc::clone(s), *p)),
            _ => None,
        }
    }

    fn profile(&self, i: usize) -> Result<(Rc<S>, Plane), LangError> {
        match self.slot(i) {
            Some((Value::Profile(s, p), _)) => Ok((Rc::clone(s), *p)),
            Some((v, pos)) => {
                let mut e = self.type_err(i, "a profile", v, *pos);
                if matches!(v, Value::Shape(_)) {
                    e.hint.push_str(
                        " A solid is not a profile; draw a 2D profile on a plane and extrude \
                         that.",
                    );
                }
                Err(e)
            }
            None => unreachable!("profile arguments are required"),
        }
    }

    /// Unit direction of travel at the end of the last piece of the path from `start`
    /// through `segs`, for the `tangent_arc` at `pos`.
    fn end_direction<K: Kernel<Shape = S>>(
        &self,
        k: &K,
        start: Option<[f64; 2]>,
        segs: &[Segment],
        pos: Pos,
    ) -> Result<[f64; 2], LangError> {
        let Some(last) = segs.last() else {
            return Err(err(
                pos,
                "`tangent_arc` has no direction to continue: only the start point of the path \
                 comes before it, and the arc starts tangent to the piece before it.",
                "Put a line or an arc before it: `polyline([[0, 0], [20, 0], \
                 tangent_arc([20, 20]), [0, 20], [0, 0]])`.",
            ));
        };
        let from = match segs.len() {
            1 => start.unwrap_or([0.0, 0.0]),
            n => segs[n - 2].end(),
        };
        let lift = |p: [f64; 2]| [p[0], p[1], 0.0];
        let t = match last {
            Segment::Line(to) => {
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let n = dx.hypot(dy);
                [dx / n, dy / n]
            }
            Segment::Arc { through, to } => {
                let seg = PathSegment::Arc {
                    through: lift(*through),
                    to: lift(*to),
                };
                let (_, t) = path3::tangents(lift(from), &seg);
                [t[0], t[1]]
            }
            Segment::Spline { .. } => k.spline_end_direction(from, last).map_err(|e| {
                err(
                    pos,
                    format!(
                        "`tangent_arc` cannot follow the spline before it: {}",
                        e.message
                    ),
                    "Fix the spline points, or give the arc by three points with `arc`.",
                )
            })?,
        };
        if !(t[0].is_finite() && t[1].is_finite()) {
            return Err(err(
                pos,
                "`tangent_arc` cannot follow the piece before it: that piece has no direction \
                 at its end (a repeated point, or an arc with its three points on a line).",
                "Fix the piece before the `tangent_arc`.",
            ));
        }
        Ok(t)
    }

    /// Parameter `i` as a path: start point and segments. `arcs` allows arc and spline
    /// items (polyline, rib); otherwise only points (polygon). The path stays as written,
    /// open or closed. `radius_arc` and `tangent_arc` items become three-point arcs; `k`
    /// gives a spline's end direction.
    fn path<K: Kernel<Shape = S>>(
        &self,
        i: usize,
        arcs: bool,
        k: &K,
    ) -> Result<([f64; 2], Vec<Segment>), LangError> {
        let fname = self.b.names[0];
        let Some((v, pos)) = self.slot(i) else {
            unreachable!("point lists are required")
        };
        let Value::List(items) = v else {
            return Err(self.type_err(i, "a list of 2D points", v, *pos));
        };
        let mut start = None;
        let mut segs = Vec::new();
        for (item, pos) in items {
            if arcs && matches!(item, Value::RadiusArc(..) | Value::TangentArc(..)) {
                let name = if matches!(item, Value::RadiusArc(..)) {
                    "radius_arc"
                } else {
                    "tangent_arc"
                };
                let Some(from) = segs.last().map(Segment::end).or(start) else {
                    return Err(err(
                        *pos,
                        format!("the `{fname}` path starts with a `{name}`."),
                        "Start the path with a point; the arc runs from the point before it: \
                         `polyline([[0, 0], [20, 0], tangent_arc([20, 20]), [0, 20], [0, 0]])`.",
                    ));
                };
                let to = match item {
                    Value::RadiusArc(to, ..) => *to,
                    Value::TangentArc(_, true) => {
                        return Err(err(
                            *pos,
                            format!(
                                "`{fname}` draws a 2D profile; it got a `tangent_arc` with a 3D \
                                 point (3 numbers)."
                            ),
                            "In a profile give `tangent_arc([x, y])` in plane coordinates; a \
                             3D tangent arc belongs in `path3d([...])`, the path of a `sweep`.",
                        ));
                    }
                    Value::TangentArc(to, false) => [to[0], to[1]],
                    _ => unreachable!("checked above"),
                };
                if (to[0] - from[0]).hypot(to[1] - from[1]) <= 1e-7 {
                    return Err(err(
                        *pos,
                        format!(
                            "the end point {} of `{name}` is the same as the previous point of \
                             the path, so the arc has no length.",
                            short_pt(to)
                        ),
                        "Give the point where the arc ends, or remove the item.",
                    ));
                }
                let through = match item {
                    Value::RadiusArc(_, r, large) => {
                        path3::radius_arc_through(from, to, *r, *large).ok_or_else(|| {
                            let chord = (to[0] - from[0]).hypot(to[1] - from[1]);
                            err(
                                *pos,
                                format!(
                                    "the radius {} of `radius_arc` is too small for the chord \
                                     {} from {} to {}: the smallest radius is {} (half the \
                                     chord).",
                                    short(r.abs()),
                                    short(chord),
                                    short_pt(from),
                                    short_pt(to),
                                    short(chord / 2.0)
                                ),
                                "Use a radius of at least half the chord, or check the end \
                                 point.",
                            )
                        })?
                    }
                    _ => {
                        let t = self.end_direction(k, start, &segs, *pos)?;
                        let lift = |p: [f64; 2]| [p[0], p[1], 0.0];
                        let m = path3::tangent_arc_through(lift(from), lift(t), lift(to))
                            .ok_or_else(|| {
                                err(
                                    *pos,
                                    format!(
                                        "the end point {} of `tangent_arc` lies on the line \
                                         through {} along the path direction {}, so no finite \
                                         arc starting tangent there reaches it.",
                                        short_pt(to),
                                        short_pt(from),
                                        short_pt(t)
                                    ),
                                    format!(
                                        "Use a straight line to the point: write `{}` in \
                                         place of the `tangent_arc`.",
                                        short_pt(to)
                                    ),
                                )
                            })?;
                        [m[0], m[1]]
                    }
                };
                segs.push(Segment::Arc { through, to });
                continue;
            }
            let seg = match item {
                Value::Arc(through, to) if arcs => Segment::Arc {
                    through: *through,
                    to: *to,
                },
                Value::Spline(s) if arcs => {
                    // The previous point: the end of the last piece, or the start point.
                    let mut prev = segs.last().map(Segment::end).or(start);
                    for (p, ppos) in &s.points {
                        if prev.is_some_and(|q| (p[0] - q[0]).hypot(p[1] - q[1]) <= 1e-7) {
                            return Err(err(
                                *ppos,
                                format!(
                                    "the `spline` point [{}, {}] is the same as the previous \
                                     point of the path, so no curve passes through them.",
                                    p[0], p[1]
                                ),
                                "Remove the repeated point; the spline starts at the point \
                                 before it in the polyline.",
                            ));
                        }
                        prev = Some(*p);
                    }
                    let (to, _) = s.points[s.points.len() - 1];
                    Segment::Spline {
                        through: s.points[..s.points.len() - 1]
                            .iter()
                            .map(|(p, _)| *p)
                            .collect(),
                        to,
                        tangents: s.tangents,
                    }
                }
                Value::Arc3(..) => {
                    return Err(err(
                        *pos,
                        format!(
                            "`{fname}` draws a 2D profile; it got a 3D arc (points with 3 \
                             numbers)."
                        ),
                        "In a profile give `arc([x, y], [x, y])` in plane coordinates; a 3D \
                         arc belongs in `path3d([...])`, the path of a `sweep`.",
                    ));
                }
                Value::Arc(..)
                | Value::RadiusArc(..)
                | Value::TangentArc(..)
                | Value::Spline(_) => {
                    let what = match item {
                        Value::Arc(..) => "an `arc(...)`",
                        Value::RadiusArc(..) => "a `radius_arc(...)`",
                        Value::TangentArc(..) => "a `tangent_arc(...)`",
                        _ => "a `spline(...)`",
                    };
                    return Err(err(
                        *pos,
                        format!("`{fname}` has straight sides only; it got {what}."),
                        "Use `polyline([...])` for a path with arcs or splines; it closes \
                         itself with a straight side.",
                    ));
                }
                v => Segment::Line(self.point(i, v, *pos)?),
            };
            match (start, seg) {
                (None, Segment::Line(p)) => start = Some(p),
                (None, s) => {
                    let what = if matches!(s, Segment::Arc { .. }) {
                        "an arc"
                    } else {
                        "a spline"
                    };
                    return Err(err(
                        *pos,
                        format!("the `{fname}` path starts with {what}."),
                        "Start the path with a point: `polyline([[0, 0], [10, 0], \
                         arc([12, 2], [10, 4]), [0, 4], [0, 0]])`.",
                    ));
                }
                (Some(_), s) => segs.push(s),
            }
        }
        Ok((start.unwrap_or([0.0, 0.0]), segs))
    }

    /// Parameter `i` as a closed profile path (`polygon`, `polyline`): [`Self::path`] plus a
    /// straight closing side from the last point to the first, unless the path already ends
    /// at its first point.
    fn closed_path<K: Kernel<Shape = S>>(
        &self,
        i: usize,
        arcs: bool,
        k: &K,
    ) -> Result<([f64; 2], Vec<Segment>), LangError> {
        let (start, mut segs) = self.path(i, arcs, k)?;
        let straight = segs.iter().all(|s| matches!(s, Segment::Line(_)));
        if straight && segs.len() < 2 {
            let fname = self.b.names[0];
            return Err(err(
                self.call,
                format!("`{fname}` needs at least 3 points, got {}.", segs.len() + 1),
                format!("Give the corners: `{fname}([[0, 0], [10, 0], [0, 5]])`."),
            ));
        }
        // The kernel's closing tolerance: a last point this near the first closes the path.
        if segs
            .last()
            .is_some_and(|s| (s.end()[0] - start[0]).hypot(s.end()[1] - start[1]) > 1e-7)
        {
            segs.push(Segment::Line(start));
        }
        Ok((start, segs))
    }

    /// Parameter `i` as an open 3D sweep path: a `path3d(...)` value or its item list of 3D
    /// points and 3D arcs, checked (no repeated points, no straight arcs, tangent joins).
    fn path3(&self, i: usize) -> Result<Rc<Path3>, LangError> {
        let fname = self.b.names[0];
        let Some((v, pos)) = self.slot(i) else {
            unreachable!("paths are required")
        };
        let items = match v {
            Value::Path3(p) => return Ok(Rc::clone(p)),
            Value::List(items) => items,
            Value::Profile(..) => {
                return Err(err(
                    *pos,
                    format!("`{fname}` got a profile (a closed planar face) as its path."),
                    "A sweep path is open and 3D: `path3d([[0, 0, 0], [0, 0, 15], arc([...], \
                     [...])])` with points `[x, y, z]`; `polyline` draws profiles.",
                ))
            }
            v => return Err(self.type_err(i, "a 3D path", v, *pos)),
        };
        let mut start = None;
        let mut segs: Vec<PathSegment> = Vec::new();
        let mut poss = Vec::new();
        for (item, ipos) in items {
            let seg = match item {
                Value::Vector(c) if c.len() == 3 => PathSegment::Line([c[0], c[1], c[2]]),
                Value::Vector(c) => {
                    return Err(err(
                        *ipos,
                        format!(
                            "a point of the `{fname}` path must have 3 numbers [x, y, z] \
                             (global coordinates), got {}.",
                            c.len()
                        ),
                        "Write every path point as `[x, y, z]`: \
                         `path3d([[0, 0, 0], [0, 0, 15]])`.",
                    ))
                }
                Value::Arc3(through, to) => PathSegment::Arc {
                    through: *through,
                    to: *to,
                },
                Value::TangentArc(to, true) => {
                    let Some(from) = start else {
                        return Err(err(
                            *ipos,
                            format!("the `{fname}` path starts with a `tangent_arc`."),
                            "Start the path with a point and a line: \
                             `path3d([[0, 0, 0], [0, 0, 15], tangent_arc([10, 0, 25])])`.",
                        ));
                    };
                    let Some(last) = segs.last() else {
                        return Err(err(
                            *ipos,
                            "`tangent_arc` has no direction to continue: only the start point \
                             of the path comes before it, and the arc starts tangent to the \
                             piece before it.",
                            "Put a line before it: \
                             `path3d([[0, 0, 0], [0, 0, 15], tangent_arc([10, 0, 25])])`.",
                        ));
                    };
                    let last_from = match segs.len() {
                        1 => from,
                        n => segs[n - 2].end(),
                    };
                    let from = last.end();
                    if path3::norm(path3::sub(*to, from)) <= 1e-7 {
                        return Err(err(
                            *ipos,
                            format!(
                                "the end point of `tangent_arc` [{}, {}, {}] is the same as the \
                                 previous point of the path, so the arc has no length.",
                                short(to[0]),
                                short(to[1]),
                                short(to[2])
                            ),
                            "Give the point where the arc ends, or remove the item.",
                        ));
                    }
                    let (_, t) = path3::tangents(last_from, last);
                    let p3 = |p: [f64; 3]| format!("[{}]", p.map(short).join(", "));
                    if !t.iter().all(|v| v.is_finite()) {
                        return Err(err(
                            *ipos,
                            "`tangent_arc` cannot follow the piece before it: that piece has \
                                 no direction at its end (it repeats the point before it, or it \
                                 is an arc with its three points on a line).",
                            "Fix the piece before the `tangent_arc`: remove the repeated \
                                 point.",
                        ));
                    }
                    match path3::tangent_arc_through(from, t, *to) {
                        Some(through) => PathSegment::Arc { through, to: *to },
                        None => {
                            return Err(err(
                                *ipos,
                                format!(
                                    "the end point {} of `tangent_arc` lies on the line \
                                         through {} along the path direction {}, so no finite \
                                         arc starting tangent there reaches it.",
                                    p3(*to),
                                    p3(from),
                                    p3(t)
                                ),
                                format!(
                                    "Use a straight line to the point: write `{}` in place \
                                         of the `tangent_arc`.",
                                    p3(*to)
                                ),
                            ))
                        }
                    }
                }
                Value::TangentArc(_, false) => {
                    return Err(err(
                        *ipos,
                        format!("the `{fname}` path got a `tangent_arc` with a 2D point."),
                        "In a 3D path give the end point as `[x, y, z]`: \
                         `tangent_arc([10, 0, 25])`.",
                    ))
                }
                Value::Arc(..) => {
                    return Err(err(
                        *ipos,
                        format!("the `{fname}` path got an arc with 2D points."),
                        "In a 3D path give both arc points as `[x, y, z]`: \
                         `arc([10 - 10 * cos(45), 0, 15 + 10 * sin(45)], [10, 0, 25])`.",
                    ))
                }
                v => return Err(self.type_err(i, "a list of 3D points and arcs", v, *ipos)),
            };
            match (start, seg) {
                (None, PathSegment::Line(p)) => start = Some(p),
                (None, _) => {
                    return Err(err(
                        *ipos,
                        format!("the `{fname}` path starts with an arc."),
                        "Start the path with a point: \
                         `path3d([[0, 0, 0], [0, 0, 15], arc(...)])`.",
                    ))
                }
                (Some(_), s) => {
                    segs.push(s);
                    poss.push(*ipos);
                }
            }
        }
        let start = match start {
            Some(s) if !segs.is_empty() => s,
            _ => {
                return Err(err(
                    *pos,
                    format!(
                        "the `{fname}` path needs at least 2 points, got {}.",
                        items.len()
                    ),
                    "Give the start point and where the path goes: \
                     `path3d([[0, 0, 0], [0, 0, 15]])`.",
                ))
            }
        };
        path3::check(start, &segs).map_err(|e| match e {
            PathError::Repeated { piece } => err(
                poss[piece],
                format!(
                    "this item of the `{fname}` path repeats the point before it (an arc: \
                     two of its points are the same), so it has no length."
                ),
                "Remove the repeated point, or give the arc three different points.",
            ),
            PathError::Collinear { piece } => err(
                poss[piece],
                "the three points of this arc lie on a line (collinear), so they define no \
                 circle.",
                "Move the `through` point off the line from the previous point to the end \
                 point, or use a straight point instead of the arc.",
            ),
            PathError::Corner {
                piece,
                at,
                angle_deg,
                before,
                after,
            } => err(
                poss[piece],
                format!(
                    "the `{fname}` path has a sharp corner at [{}]: it turns by {}° \
                     (direction [{}] before, [{}] after). A sweep path must be tangent at \
                     every join.",
                    at.map(short).join(", "),
                    short(angle_deg),
                    before.map(short).join(", "),
                    after.map(short).join(", ")
                ),
                "Round the corner with a `tangent_arc(to)`: end the straight piece where the \
                 bend starts; the arc continues it, e.g. a quarter bend of radius 10 from \
                 [0, 0, 15] (going +Z) to [10, 0, 25] (going +X) is `tangent_arc([10, 0, \
                 25])`. An `arc(through, to)` needs its middle point exact; rounded numbers \
                 leave a small kink.",
            ),
        })?;
        Ok(Rc::new(Path3 {
            start,
            segs,
            pos: poss,
        }))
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

#[cfg(test)]
mod tests {
    use super::draft_openings;

    /// T270: faces that lean different ways get no single direction.
    #[test]
    fn draft_openings_split_faces_that_lean_different_ways() {
        let tilt = 5.0_f64.to_radians().sin();
        assert_eq!(
            draft_openings(&[tilt, tilt], [0.0, 0.0, 1.0]).as_deref(),
            Some("open toward +Z")
        );
        assert_eq!(
            draft_openings(&[tilt], [0.0, -1.0, 0.0]).as_deref(),
            Some("open toward -Y")
        );
        assert_eq!(
            draft_openings(&[tilt, -tilt, tilt], [0.0, 0.0, 1.0]).as_deref(),
            Some("open toward +Z 2 faces, -Z 1 face")
        );
        assert_eq!(draft_openings(&[], [0.0, 0.0, 1.0]), None);
    }
}
