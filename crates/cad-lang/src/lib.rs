//! Text model language: parser, evaluator, error messages, grammar.
//!
//! A `.cad` file is a list of statements `name = expr`, one per line. See `grammar/cad.ebnf`.

use std::fmt;
use std::rc::Rc;

pub use cad_core::select::Selection;
use cad_kernel::Kernel;

mod eval;
mod hull;
mod lexer;
mod parser;
mod path3;
mod session;

pub use eval::{
    fillet_cause_builds, fillet_cause_rounds, fillet_chain_steps, fillet_nudges,
    fillet_order_builds, fillet_reliefs, fillet_two_steps, with_cause_search_builds,
    with_cause_search_rounds, with_cause_search_stop_at, with_note_search_probes,
    with_order_search_builds, with_order_search_stop_at, EARLIER_ORDER_BUILDS, MAX_ORDER_BUILDS,
};
pub use session::{warning_lines, EvalFailure, PartEvalError, Session, SessionError};

/// A language error at a source position. Written for an LLM reader.
#[derive(Debug, Clone, PartialEq)]
pub struct LangError {
    /// 1-based line.
    pub line: usize,
    /// 1-based column, in characters.
    pub col: usize,
    /// What failed.
    pub message: String,
    /// What to try.
    pub hint: String,
}

impl fmt::Display for LangError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, col {}: {} Hint: {}",
            self.line, self.col, self.message, self.hint
        )
    }
}

impl std::error::Error for LangError {}

/// 1-based source position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub line: usize,
    pub col: usize,
}

/// Parsed program: statements in source order.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Stmt>,
}

/// `name = value`, or a bare `expect(...)` / `material(...)` statement (`name` is `None`,
/// `value` is the call). `pos` is the position of `name`, or of the bare statement's first
/// token.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub name: Option<String>,
    pub pos: Pos,
    pub value: Expr,
}

/// An expression. `pos`: the operator for binary ops, the name for calls and methods,
/// the first character otherwise.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub pos: Pos,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Num(f64),
    /// String literal, without the quotes.
    Str(String),
    Var(String),
    Vector(Vec<Expr>),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Call {
        name: String,
        args: Vec<Arg>,
    },
    /// `recv.name(args)`, evaluated as `name(recv, args)`.
    Method {
        recv: Box<Expr>,
        name: String,
        args: Vec<Arg>,
    },
    /// `recv[index]`: an item of a list or vector; `pos` is the `[`.
    Index {
        recv: Box<Expr>,
        index: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    And,
    /// `x ** y`, also written `x ^ y`.
    Pow,
}

/// A call argument; `keyword` is set for `name=value`.
#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    pub keyword: Option<String>,
    pub pos: Pos,
    pub value: Expr,
}

/// Parses a `.cad` source without evaluating it.
pub fn parse(src: &str) -> Result<Program, LangError> {
    parser::parse(src)
}

/// Result of evaluating a `.cad` source.
pub struct Model<S> {
    /// Named shapes in order of first assignment, each with its final value.
    /// Two names may share one shape (`b = a`).
    pub parts: Vec<(String, Rc<S>)>,
    /// Named selections (`top = part.faces(">Z")`) in order of first assignment, each with
    /// its final value.
    pub selections: Vec<(String, Selection)>,
    /// Name of the output part: `result` if assigned, else the last assigned shape.
    pub result_name: String,
    /// Steps that evaluated but had no effect (a cut that removes nothing, a union that adds
    /// nothing), in program order.
    pub warnings: Vec<LangError>,
    /// Results of the `expect` statements, one per checked quantity, in program order.
    pub checks: Vec<Check>,
    /// Density of the part in g/cm³, set by `material(...)`.
    pub density: Option<f64>,
    /// One echo per feature that took a selection, in program order.
    pub echoes: Vec<Echo>,
    /// Short notes on what was not checked, one per source line, in program order:
    /// `line 3: self-intersection check skipped (too slow)`.
    pub notes: Vec<String>,
    /// One report per `printability(...)` call, in evaluation order.
    pub printability: Vec<Rc<Printability>>,
    /// One result per `best_orientation(...)` call, in evaluation order.
    pub orientations: Vec<Rc<BestOrientation>>,
    /// Number of statements after the output part that were not evaluated
    /// ([`Session::eval_part`]); 0 for a whole program.
    pub left_out: usize,
}

/// The stable flat-face print orientations of one part (`best_orientation(part, ...)`).
#[derive(Debug, Clone, PartialEq)]
pub struct BestOrientation {
    /// Position of the `best_orientation` call.
    pub pos: Pos,
    /// Each stable orientation, in the order of the part's faces.
    pub candidates: Vec<OrientationCandidate>,
    /// Index of the pick in `candidates`.
    pub best: usize,
    /// The result as observation lines, without a trailing line feed.
    pub text: String,
}

/// The part resting on one planar face of its convex hull.
#[derive(Debug, Clone, PartialEq)]
pub struct OrientationCandidate {
    /// Print direction (`up=` of `printability`): against the face's outward normal.
    pub up: [f64; 3],
    /// Shadow on the bed of the overhangs that need support (bridges excluded), mm².
    pub support_area: f64,
    /// Surface area of those overhangs, mm².
    pub overhang_area: f64,
    /// Part height above the bed, mm.
    pub height: f64,
    /// Whether the part fits the bed (also turned 90° about z), when `bed=` is given.
    pub fits_bed: Option<bool>,
    /// Tags of the features that made the face on the bed.
    pub tags: Vec<String>,
}

/// The 3D-print check of one part (`printability(part, ...)`). Coordinates are in the print
/// frame: the part turned so that `up` is +z; the bed is the plane at the part's lowest z.
#[derive(Debug, Clone, PartialEq)]
pub struct Printability {
    /// Position of the `printability` call.
    pub pos: Pos,
    /// Faces that overhang more than `max_overhang` from vertical, and bridges; largest
    /// area first.
    pub overhangs: Vec<Overhang>,
    /// Walls thinner than 2 × nozzle.
    pub thin_walls: Vec<ThinWall>,
    /// Holes and pins with a diameter below the nozzle.
    pub small_features: Vec<SmallFeature>,
    /// Part size against the bed, when `bed=` is given.
    pub bed: Option<BedFit>,
    /// Shadow on the bed of the overhangs that need support (bridges excluded), mm².
    pub support_area: f64,
    /// Surface area of the overhangs that need support (bridges excluded), mm².
    pub overhang_area: f64,
    /// Surface area of the bridges, mm².
    pub bridge_area: f64,
    /// The report as observation lines, without a trailing line feed.
    pub text: String,
}

/// The part of one face that needs support, or a bridge face.
#[derive(Debug, Clone, PartialEq)]
pub struct Overhang {
    /// A horizontal face under which walls rise on two opposite sides.
    pub bridge: bool,
    /// Surface area of the region that overhangs, mm².
    pub area: f64,
    /// Shadow of that region on the bed, mm².
    pub support: f64,
    /// Largest angle from vertical in the region, degrees (90 = facing straight down).
    pub worst_angle: f64,
    /// Bounding box of the face.
    pub bbox: cad_kernel::BBox,
    /// Tags of the features that made the face.
    pub tags: Vec<String>,
}

/// A wall between two parallel faces closer than 2 × nozzle.
#[derive(Debug, Clone, PartialEq)]
pub struct ThinWall {
    pub thickness: f64,
    /// Bounding box of the two faces.
    pub bbox: cad_kernel::BBox,
}

/// A cylindrical hole or pin with a diameter below the nozzle.
#[derive(Debug, Clone, PartialEq)]
pub struct SmallFeature {
    /// A hole (material around it); else a pin.
    pub hole: bool,
    pub diameter: f64,
    pub bbox: cad_kernel::BBox,
}

/// The part size in the print frame against the bed size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BedFit {
    pub size: [f64; 3],
    pub bed: [f64; 3],
}

impl BedFit {
    /// Every size is at most the bed size on its axis.
    pub fn fits(&self) -> bool {
        (0..3).all(|i| self.size[i] <= self.bed[i] + 1e-9)
    }
}

/// What a feature's selection picked, as observation text.
#[derive(Debug, Clone, PartialEq)]
pub struct Echo {
    /// Count, tangent additions and location:
    /// ``select fillet `r` 1 edge +7 tangent x 0..40 y 0..20 z=10``.
    pub line: String,
    /// The line without the location: ``select fillet `r` 1 edge +7 tangent``.
    pub short: String,
}

/// One quantity checked by an `expect` statement.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    /// Position of the `expect` (its name, or the method name in `part.expect(...)`).
    pub pos: Pos,
    /// What was measured: `volume`, `area`, `mass`, `bbox x`, `bbox y`, `bbox z`.
    pub quantity: String,
    pub measured: f64,
    pub expected: f64,
    /// Relative tolerance (0.001 = 0.1 %).
    pub tol: f64,
}

impl Check {
    /// The measured value is within the tolerance of the expected value.
    pub fn passed(&self) -> bool {
        (self.measured - self.expected).abs() <= self.tol * self.expected.abs() + 1e-9
    }
}

impl<S> Model<S> {
    /// The selection assigned to `name`, if any.
    pub fn selection(&self, name: &str) -> Option<&Selection> {
        self.selections
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, s)| s)
    }

    /// The output part.
    pub fn result(&self) -> &S {
        &self
            .parts
            .iter()
            .find(|(n, _)| *n == self.result_name)
            .expect("result_name names a part")
            .1
    }
}

/// What a selector picked on a part ([`select_part`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    /// The picked faces or edges; empty when nothing matches.
    pub selection: Selection,
    /// Why nothing matches (the selector trace), when the pick is empty.
    pub no_match: Option<String>,
}

/// What `selector` picks on `part`: a selector call as written after a part
/// (`faces(">Z")`, `edges("|Z", min_x=10)`, `faces(type="cylinder")`), with literal
/// arguments. A selector that matches nothing is an empty pick, not an error. Error positions
/// count inside `selector` (line 1).
pub fn select_part<K: Kernel>(
    kernel: &K,
    part: &Rc<K::Shape>,
    selector: &str,
) -> Result<Pick, LangError> {
    eval::select_part(kernel, part, selector)
}

/// Parses and evaluates a `.cad` source with `kernel`.
pub fn eval<K: Kernel>(kernel: &K, src: &str) -> Result<Model<K::Shape>, LangError> {
    eval::run(kernel, &parse(src)?)
}
