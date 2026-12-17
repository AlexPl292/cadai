//! Semantic selectors: pick faces or edges of a shape by direction, geometry type, creating
//! feature (tag), size and position. Filters combine with AND.

use cad_kernel::{GeomKind, SubShape};

/// What a selector picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entity {
    Face,
    Edge,
}

impl Entity {
    /// Plural noun for messages: "faces" or "edges".
    pub fn plural(self) -> &'static str {
        match self {
            Entity::Face => "faces",
            Entity::Edge => "edges",
        }
    }
}

/// One selection condition.
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    /// Keep the items whose centre is farthest along `dir` (`>Z`), ties within tolerance.
    Extreme([f64; 3]),
    /// Planar faces whose outward normal points along `dir` (`+Z`, `-Z`).
    Normal([f64; 3]),
    /// Planar faces with normal, or line edges with direction, parallel to `dir` (`|Z`).
    Parallel([f64; 3]),
    /// Planar faces with normal, or line edges with direction, perpendicular to `dir` (`#Z`).
    Perpendicular([f64; 3]),
    /// Geometry type (`%CIRCLE`, `type="circle"`).
    Kind(GeomKind),
    /// Items that carry this tag (`created_by=bore`).
    CreatedBy(String),
    /// Radius in `[min, max]`.
    Radius { min: f64, max: f64 },
    /// Area (faces) or length (edges) in `[min, max]`.
    Size { min: f64, max: f64 },
    /// Centre coordinate `axis` (0 = x, 1 = y, 2 = z) in `[min, max]`.
    Position { axis: usize, min: f64, max: f64 },
}

/// A filter with the text the user wrote for it (used in error messages).
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub label: String,
    pub filter: Filter,
}

/// The faces or edges that a selector picked.
#[derive(Debug, Clone, PartialEq)]
pub struct Selection {
    pub entity: Entity,
    /// Indices into the shape's face or edge list (`Kernel::faces` / `Kernel::edges`).
    pub indices: Vec<usize>,
    /// Descriptors of the picked items, in the order of `indices`.
    pub items: Vec<SubShape>,
}

/// A failed selection. Written for an LLM reader.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectError {
    pub message: String,
    pub hint: String,
}

/// Parses a selector string: `>Z <X +Z -Y |Z #X %CIRCLE`, or a word `top bottom left right
/// front back`.
pub fn parse_selector(_text: &str) -> Result<Filter, SelectError> {
    todo!("T007: parse selector strings")
}

/// Parses a geometry type name (`circle`, `CYLINDER`, ...).
pub fn parse_kind(_text: &str) -> Result<GeomKind, SelectError> {
    todo!("T007: parse geometry type names")
}

/// Applies `steps` to `all` (every face or every edge of one shape). Extreme filters run
/// after all other filters. An empty result is an error that says which step removed the
/// last item and what was there.
pub fn select(
    _entity: Entity,
    _all: &[SubShape],
    _steps: &[Step],
) -> Result<Selection, SelectError> {
    todo!("T007: apply selector steps")
}

/// Like [`select`], but exactly one item must match; otherwise the error lists the matches.
pub fn select_one(
    _entity: Entity,
    _all: &[SubShape],
    _steps: &[Step],
) -> Result<Selection, SelectError> {
    todo!("T007: select exactly one item")
}
