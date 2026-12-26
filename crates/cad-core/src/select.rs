//! Semantic selectors: pick faces or edges of a shape by direction, geometry type, creating
//! feature (tag), size and position. Filters combine with AND.

use std::collections::BTreeMap;

use cad_kernel::{Concavity, GeomKind, SubShape};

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

    /// Size measure of this entity: "area" or "length".
    pub fn size_name(self) -> &'static str {
        match self {
            Entity::Face => "area",
            Entity::Edge => "length",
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
    /// Items that carry this tag (`created_by=bore`). If no item of the shape carries it:
    /// the items of [`Filter::MadeBy`] with this name.
    CreatedBy(String),
    /// Items that the statement of this name moved, grouped or cut with
    /// ([`SubShape::made_by`]).
    MadeBy(String),
    /// Radius in `[min, max]`.
    Radius { min: f64, max: f64 },
    /// Area (faces) or length (edges) in `[min, max]`.
    Size { min: f64, max: f64 },
    /// Centre coordinate `axis` (0 = x, 1 = y, 2 = z) in `[min, max]`.
    Position { axis: usize, min: f64, max: f64 },
    /// Sharp edges with this corner kind (`concave=true`, `convex=true`). Smooth edges and
    /// edges with one face have neither kind.
    Convexity(Concavity),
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

/// The edges around selected faces: what a selection on these faces picks from.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceEdges {
    /// Number of selected faces.
    pub faces: usize,
    /// Indices of their edges in the shape's edge list, each once.
    pub edges: Vec<usize>,
}

/// A failed selection. Written for an LLM reader.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectError {
    pub message: String,
    pub hint: String,
    /// The selector is well-formed, but nothing matches it.
    pub no_match: bool,
}

fn error(message: impl Into<String>, hint: impl Into<String>) -> SelectError {
    SelectError {
        message: message.into(),
        hint: hint.into(),
        no_match: false,
    }
}

fn no_match(message: impl Into<String>, hint: impl Into<String>) -> SelectError {
    SelectError {
        no_match: true,
        ..error(message, hint)
    }
}

/// Short syntax reference, used in hints.
pub const SELECTOR_SYNTAX: &str = "Selector strings: \">Z\" / \"<Z\" (farthest along +Z / -Z), \
     \"+Z\" / \"-Z\" (planar faces facing +Z / -Z), \"|Z\" (parallel to Z), \"#Z\" \
     (perpendicular to Z), \"%CIRCLE\" (geometry type); axes X, Y, Z; words top, bottom, \
     left, right, front, back.";

const KIND_NAMES: &[(&str, GeomKind)] = &[
    ("plane", GeomKind::Plane),
    ("planar", GeomKind::Plane),
    ("flat", GeomKind::Plane),
    ("cylinder", GeomKind::Cylinder),
    ("cylindrical", GeomKind::Cylinder),
    ("cone", GeomKind::Cone),
    ("conical", GeomKind::Cone),
    ("sphere", GeomKind::Sphere),
    ("spherical", GeomKind::Sphere),
    ("torus", GeomKind::Torus),
    ("toroidal", GeomKind::Torus),
    ("line", GeomKind::Line),
    ("linear", GeomKind::Line),
    ("straight", GeomKind::Line),
    ("circle", GeomKind::Circle),
    ("circular", GeomKind::Circle),
    ("arc", GeomKind::Circle),
    ("ellipse", GeomKind::Ellipse),
    ("spline", GeomKind::Spline),
    ("bspline", GeomKind::Spline),
    ("bezier", GeomKind::Spline),
    ("other", GeomKind::Other),
];

fn axis(c: char) -> Option<[f64; 3]> {
    match c.to_ascii_uppercase() {
        'X' => Some([1.0, 0.0, 0.0]),
        'Y' => Some([0.0, 1.0, 0.0]),
        'Z' => Some([0.0, 0.0, 1.0]),
        _ => None,
    }
}

fn neg(v: [f64; 3]) -> [f64; 3] {
    [-v[0], -v[1], -v[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Parses a selector string: `>Z <X +Z -Y |Z #X %CIRCLE`, or a word `top bottom left right
/// front back`.
pub fn parse_selector(text: &str) -> Result<Filter, SelectError> {
    let t = text.trim();
    let word = match t.to_lowercase().as_str() {
        "top" => Some(Filter::Extreme([0.0, 0.0, 1.0])),
        "bottom" => Some(Filter::Extreme([0.0, 0.0, -1.0])),
        "right" => Some(Filter::Extreme([1.0, 0.0, 0.0])),
        "left" => Some(Filter::Extreme([-1.0, 0.0, 0.0])),
        "back" => Some(Filter::Extreme([0.0, 1.0, 0.0])),
        "front" => Some(Filter::Extreme([0.0, -1.0, 0.0])),
        _ => None,
    };
    if let Some(f) = word {
        return Ok(f);
    }
    let bad = || {
        error(
            format!("`\"{text}\"` is not a selector."),
            SELECTOR_SYNTAX.to_string(),
        )
    };
    let mut chars = t.chars();
    let op = chars.next().ok_or_else(bad)?;
    let rest: String = chars.collect();
    let rest = rest.trim();
    if op == '%' && !rest.is_empty() {
        return parse_kind(rest).map(Filter::Kind);
    }
    let mut rc = rest.chars();
    let dir = match (rc.next(), rc.next()) {
        (Some(c), None) => axis(c).ok_or_else(bad)?,
        _ => return Err(bad()),
    };
    match op {
        '>' => Ok(Filter::Extreme(dir)),
        '<' => Ok(Filter::Extreme(neg(dir))),
        '+' => Ok(Filter::Normal(dir)),
        '-' => Ok(Filter::Normal(neg(dir))),
        '|' => Ok(Filter::Parallel(dir)),
        '#' => Ok(Filter::Perpendicular(dir)),
        _ => Err(bad()),
    }
}

/// Parses a geometry type name (`circle`, `CYLINDER`, ...).
pub fn parse_kind(text: &str) -> Result<GeomKind, SelectError> {
    let lower = text.trim().to_lowercase();
    if let Some(&(_, k)) = KIND_NAMES.iter().find(|(n, _)| *n == lower) {
        return Ok(k);
    }
    let canonical = [
        GeomKind::Plane,
        GeomKind::Cylinder,
        GeomKind::Cone,
        GeomKind::Sphere,
        GeomKind::Torus,
        GeomKind::Line,
        GeomKind::Circle,
        GeomKind::Ellipse,
        GeomKind::Spline,
        GeomKind::Other,
    ]
    .map(GeomKind::name);
    let mut hint = format!("Types: {}.", canonical.join(", "));
    if let Some(s) = suggest(&lower, KIND_NAMES.iter().map(|(n, _)| *n)) {
        hint = format!("Did you mean `{s}`? {hint}");
    }
    Err(error(format!("unknown geometry type `{text}`."), hint))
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

/// `true` if `v` lies in `[min, max]`, with a small relative tolerance.
fn within(v: f64, min: f64, max: f64) -> bool {
    let tol = |b: f64| 1e-6 * b.abs().max(1.0);
    (min == f64::NEG_INFINITY || v >= min - tol(min))
        && (max == f64::INFINITY || v <= max + tol(max))
}

/// Cosine tolerance for "parallel" and "perpendicular".
const ANGLE_TOL: f64 = 1e-7;

/// Planar face normal or line edge direction.
fn orientation(item: &SubShape) -> Option<[f64; 3]> {
    item.normal.or(item.direction)
}

/// `true` if item `i` of `all` passes `filter`. `convexity` holds the corner kind of every
/// edge of `all` (see [`select`]).
fn keep(filter: &Filter, i: usize, all: &[SubShape], convexity: &[Option<Concavity>]) -> bool {
    let item = &all[i];
    match filter {
        Filter::Convexity(want) => convexity.get(i).copied().flatten() == Some(*want),
        Filter::Extreme(_) => true,
        Filter::Normal(d) => item.normal.is_some_and(|n| dot(n, *d) >= 1.0 - ANGLE_TOL),
        Filter::Parallel(d) => {
            orientation(item).is_some_and(|n| dot(n, *d).abs() >= 1.0 - ANGLE_TOL)
        }
        Filter::Perpendicular(d) => {
            orientation(item).is_some_and(|n| dot(n, *d).abs() <= ANGLE_TOL)
        }
        Filter::Kind(k) => item.kind == *k,
        Filter::CreatedBy(tag) => item.tags.contains(tag),
        Filter::MadeBy(name) => item.made_by.contains(name),
        Filter::Radius { min, max } => item.radius.is_some_and(|r| within(r, *min, *max)),
        Filter::Size { min, max } => within(item.size, *min, *max),
        Filter::Position { axis, min, max } => within(item.center[*axis], *min, *max),
    }
}

/// `step`, with a [`Filter::CreatedBy`] whose tag no item of `all` carries turned into the
/// [`Filter::MadeBy`] of that name, if that one matches an item.
fn resolve_name(step: &Step, all: &[SubShape]) -> Step {
    let filter = match &step.filter {
        Filter::CreatedBy(name)
            if !all.iter().any(|i| i.tags.contains(name))
                && all.iter().any(|i| i.made_by.contains(name)) =>
        {
            Filter::MadeBy(name.clone())
        }
        f => f.clone(),
    };
    Step {
        label: step.label.clone(),
        filter,
    }
}

/// Keeps the items whose centre projects farthest along `dir`.
fn extreme(items: Vec<usize>, all: &[SubShape], dir: [f64; 3]) -> Vec<usize> {
    let proj = |i: usize| dot(all[i].center, dir);
    let Some(best) = items.iter().map(|&i| proj(i)).reduce(f64::max) else {
        return items;
    };
    let tol = 1e-6 * best.abs().max(1.0);
    items
        .into_iter()
        .filter(|&i| proj(i) >= best - tol)
        .collect()
}

/// Number formatted for messages: at most 4 decimals, no trailing zeros.
fn num(v: f64) -> String {
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

/// "plane ×4, cylinder ×2; tags: bore, plate" for the given items.
fn summary(all: &[SubShape], items: &[usize]) -> String {
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut tags: BTreeMap<&str, ()> = BTreeMap::new();
    for &i in items {
        *kinds.entry(all[i].kind.name()).or_default() += 1;
        for t in &all[i].tags {
            tags.insert(t, ());
        }
    }
    let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} ×{n}")).collect();
    let tags: Vec<&str> = tags.keys().copied().collect();
    let tags = if tags.is_empty() {
        "none".to_string()
    } else {
        tags.join(", ")
    };
    format!("{}; tags: {tags}", kinds.join(", "))
}

/// One line per item: type, centre, size and radius.
fn describe(entity: Entity, item: &SubShape) -> String {
    let c = item.center;
    let mut s = format!(
        "{} at ({}, {}, {}), {} {}",
        item.kind.name(),
        num(c[0]),
        num(c[1]),
        num(c[2]),
        entity.size_name(),
        num(item.size)
    );
    if let Some(r) = item.radius {
        s.push_str(&format!(", radius {}", num(r)));
    }
    if !item.tags.is_empty() {
        s.push_str(&format!(", created by {}", item.tags.join("+")));
    }
    s
}

/// Applies `steps` to `all` (every face or every edge of one shape). Extreme filters run
/// after all other filters. An empty result is an error that says which step removed the
/// last item and what was there. `convexity` holds the corner kind of every edge of `all`
/// (`Kernel::edge_concavity`); it is needed only for [`Filter::Convexity`] steps and may be
/// empty otherwise. `within` limits an edge selection to the edges of some faces; `None`
/// picks from all of `all`.
pub fn select(
    entity: Entity,
    all: &[SubShape],
    steps: &[Step],
    convexity: &[Option<Concavity>],
    within: Option<&FaceEdges>,
) -> Result<Selection, SelectError> {
    let noun = entity.plural();
    let owner = match within {
        None => "the shape has".to_string(),
        Some(w) if w.faces == 1 => "the selected face has".to_string(),
        Some(w) => format!("the {} selected faces have", w.faces),
    };
    if entity == Entity::Edge {
        if let Some(s) = steps.iter().find(|s| matches!(s.filter, Filter::Normal(_))) {
            return Err(error(
                format!(
                    "`{}` selects planar faces by their outward normal; edges have no normal.",
                    s.label
                ),
                "For edges along an axis use \"|Z\"; for the edges at the top use \">Z\".",
            ));
        }
    }
    let steps: Vec<Step> = steps.iter().map(|s| resolve_name(s, all)).collect();
    let ordered: Vec<&Step> = steps
        .iter()
        .filter(|s| !matches!(s.filter, Filter::Extreme(_)))
        .chain(
            steps
                .iter()
                .filter(|s| matches!(s.filter, Filter::Extreme(_))),
        )
        .collect();
    // Round walls (cylinder/cone faces around the step axis) that a "#" step removed, by
    // the index of that step in `ordered`.
    let mut round_drops: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut current: Vec<usize> = match within {
        None => (0..all.len()).collect(),
        Some(w) => w.edges.clone(),
    };
    if current.is_empty() {
        return Err(no_match(
            format!("{owner} no {noun}."),
            "Select from a solid part.",
        ));
    }
    let mut trace = vec![format!("{owner} {} {noun}", current.len())];
    for (k, step) in ordered.iter().enumerate() {
        let before = current.clone();
        current = match step.filter {
            Filter::Extreme(d) => extreme(current, all, d),
            ref f => current
                .into_iter()
                .filter(|&i| keep(f, i, all, convexity))
                .collect(),
        };
        if let (Entity::Face, Filter::Perpendicular(d)) = (entity, &step.filter) {
            let walls: Vec<usize> = before
                .iter()
                .copied()
                .filter(|i| !current.contains(i))
                .filter(|&i| {
                    let item = &all[i];
                    matches!(item.kind, GeomKind::Cylinder | GeomKind::Cone)
                        && item
                            .axis
                            .is_some_and(|a| dot(a, *d).abs() >= 1.0 - ANGLE_TOL)
                })
                .collect();
            if !walls.is_empty() {
                round_drops.push((k, walls));
            }
        }
        trace.push(format!("after {}: {}", step.label, current.len()));
        if current.is_empty() {
            let mut message = format!(
                "no {noun} match: {}. Before `{}` there were {} {noun} ({}).",
                trace.join(", "),
                step.label,
                before.len(),
                summary(all, &before)
            );
            if let Filter::CreatedBy(tag) = &step.filter {
                let mut known: Vec<&str> = all
                    .iter()
                    .flat_map(|i| i.tags.iter().map(String::as_str))
                    .collect();
                known.sort_unstable();
                known.dedup();
                if !known.contains(&tag.as_str()) {
                    message.push_str(&format!(
                        " Nothing in the shape is created by `{tag}`; tags of the shape: {}.",
                        known.join(", ")
                    ));
                    // A name that starts with no letter marks a union's own result
                    // (`+body`), which `created_by=` does not take.
                    let made_by = all
                        .iter()
                        .flat_map(|i| i.made_by.iter())
                        .filter(|n| n.starts_with(|c: char| c.is_alphabetic() || c == '_'));
                    let names = known.iter().copied().chain(made_by.map(String::as_str));
                    if let Some(s) = suggest(tag, names) {
                        message.push_str(&format!(" Did you mean `{s}`?"));
                    }
                }
            }
            if let Filter::Convexity(want) = &step.filter {
                let (word, corner) = match want {
                    Concavity::Concave => ("concave", "inner"),
                    Concavity::Convex => ("convex", "outer"),
                };
                message.push_str(&format!(
                    " There are no {word} edges ({corner} corners) among them; smooth \
                     (tangent) edges are neither concave nor convex."
                ));
            }
            let mut hint = format!(
                "Remove or relax `{}`, or select from another part.",
                step.label
            );
            // A round wall removed by a "#" step that every later step up to here keeps.
            let dropping_step = round_drops.iter().find_map(|(k0, walls)| {
                walls
                    .iter()
                    .any(|&i| {
                        ordered[k0 + 1..=k]
                            .iter()
                            .all(|s| keep(&s.filter, i, all, convexity))
                    })
                    .then_some(ordered[*k0])
            });
            if let Some(hash_step) = dropping_step {
                hint.push_str(&format!(
                    " `{}` keeps planar faces only; round walls around that axis are \
                     cylinder or cone faces: select them with `type=\"cylinder\"` (or \
                     \"%CYLINDER\", `type=\"cone\"`), e.g. `part.faces(type=\"cylinder\")\
                     .draft(5, XY)`.",
                    hash_step.label
                ));
            }
            return Err(no_match(message, format!("{hint} {SELECTOR_SYNTAX}")));
        }
    }
    Ok(Selection {
        entity,
        items: current.iter().map(|&i| all[i].clone()).collect(),
        indices: current,
    })
}

/// Like [`select`], but exactly one item must match; otherwise the error lists the matches.
pub fn select_one(
    entity: Entity,
    all: &[SubShape],
    steps: &[Step],
    convexity: &[Option<Concavity>],
    within: Option<&FaceEdges>,
) -> Result<Selection, SelectError> {
    let s = select(entity, all, steps, convexity, within)?;
    if s.items.len() == 1 {
        return Ok(s);
    }
    const SHOWN: usize = 10;
    let mut lines: Vec<String> = s
        .items
        .iter()
        .take(SHOWN)
        .enumerate()
        .map(|(n, item)| format!("{}. {}", n + 1, describe(entity, item)))
        .collect();
    if s.items.len() > SHOWN {
        lines.push(format!("... and {} more", s.items.len() - SHOWN));
    }
    Err(error(
        format!(
            "expected exactly 1 of the {}, but {} {} match: {}.",
            entity.plural(),
            s.items.len(),
            entity.plural(),
            lines.join("; ")
        ),
        "Add a filter that tells them apart, e.g. \">X\", type=\"circle\", radius=..., \
         or min_x=... / max_x=... on the centre; or use the plural form to select all of them.",
    ))
}
