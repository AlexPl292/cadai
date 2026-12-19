//! Compact text observation of a part and of its change between two evaluations.
//!
//! Format (one item per line):
//! ```text
//! part `result`: valid, 1 solid
//! volume 47057.5 (was 48000) area 11339.9 (was 11120) mass 367.049 g (was 374.4 g) (7.8 g/cm3)
//! bbox x 0..80 y 0..50 z 0..12
//! faces 7 (was 6) (plane 6, cylinder 1; was plane 6), edges 15 (was 12)
//! features: plate 6, hole 1
//! added: hole
//! ```
//! `mass` shows only with a density. Numbers have 6 significant digits. A changed value shows its previous value; an unchanged
//! part reads `no change`.

use cad_kernel::{Metrics, SubShape};

/// Features shown in the summary before `+N more`.
const MAX_FEATURES: usize = 8;
/// Names shown in an added/removed list before `+N more`.
const MAX_CHANGED: usize = 5;

/// What an agent needs to know about one part after an evaluation.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// Name of the part (the variable that holds it).
    pub part: String,
    pub metrics: Metrics,
    /// Feature (statement) name and the number of faces it tagged, in program order.
    /// Features that tag no face are left out.
    pub features: Vec<(String, usize)>,
    /// Density in g/cm³; with it the observation shows the mass in g (volume in mm³).
    pub density: Option<f64>,
}

impl Snapshot {
    /// Snapshot of a part with `metrics` and `faces`. `order` lists the statement names in
    /// program order; it sets the order of the feature summary.
    pub fn new(part: &str, metrics: Metrics, faces: &[SubShape], order: &[String]) -> Self {
        let mut features: Vec<(String, usize)> = Vec::new();
        for name in order {
            if features.iter().any(|(n, _)| n == name) {
                continue;
            }
            let count = faces.iter().filter(|f| f.tags.contains(name)).count();
            if count > 0 {
                features.push((name.clone(), count));
            }
        }
        Snapshot {
            part: part.to_string(),
            metrics,
            features,
            density: None,
        }
    }

    /// The same snapshot with a density in g/cm³.
    pub fn with_density(mut self, density: Option<f64>) -> Self {
        self.density = density;
        self
    }
}

/// Text observation of `next`. With `prev`, every changed number shows its previous value,
/// added and removed features are listed, and an unchanged part reads `no change`.
pub fn observe(prev: Option<&Snapshot>, next: &Snapshot) -> String {
    let now = Lines::of(next);
    let Some(prev) = prev else {
        return now.plain();
    };
    let was = Lines::of(prev);
    if now == was && next.features == prev.features {
        let m = &next.metrics;
        return format!(
            "part `{}`: no change (volume {}, faces {})",
            next.part,
            num(m.volume),
            m.faces
        );
    }

    let part = if now.part == was.part {
        format!("`{}`", now.part)
    } else {
        format!("`{}` (was `{}`)", now.part, was.part)
    };
    let header = format!("part {part}: {}", changed(&now.status, &was.status));
    let volume = changed(&now.volume, &was.volume);
    let area = changed(&now.area, &was.area);
    let bbox = changed(&now.bbox, &was.bbox);
    let faces = changed(&now.faces, &was.faces);
    let edges = changed(&now.edges, &was.edges);
    let types = match (now.types.is_empty(), now.types == was.types) {
        (true, true) => String::new(),
        (false, true) => format!(" ({})", now.types),
        (true, false) => format!(" (none; was {})", was.types),
        (false, false) if was.types.is_empty() => format!(" ({}; was none)", now.types),
        (false, false) => format!(" ({}; was {})", now.types, was.types),
    };
    let mass = if now.mass.is_empty() {
        String::new()
    } else if was.mass.is_empty() {
        format!(" mass {} ({})", now.mass, now.density)
    } else {
        format!(
            " mass {} ({})",
            changed(&now.mass, &was.mass),
            changed(&now.density, &was.density)
        )
    };
    let mut out = format!(
        "{header}\nvolume {volume} area {area}{mass}\nbbox {bbox}\nfaces {faces}{types}, edges {edges}\n{}",
        feature_line(next, Some(prev))
    );

    let has = |s: &Snapshot, name: &str| s.features.iter().any(|(n, _)| n == name);
    let added: Vec<&str> = next
        .features
        .iter()
        .map(|(n, _)| n.as_str())
        .filter(|n| !has(prev, n))
        .collect();
    let removed: Vec<&str> = prev
        .features
        .iter()
        .map(|(n, _)| n.as_str())
        .filter(|n| !has(next, n))
        .collect();
    let mut changes = Vec::new();
    if !added.is_empty() {
        changes.push(format!("added: {}", capped(&added)));
    }
    if !removed.is_empty() {
        changes.push(format!("removed: {}", capped(&removed)));
    }
    if !changes.is_empty() {
        out.push('\n');
        out.push_str(&changes.join("; "));
    }
    out
}

/// The formatted fields of a snapshot; two snapshots that print the same are unchanged.
#[derive(PartialEq)]
struct Lines {
    part: String,
    /// Validity and solid count.
    status: String,
    volume: String,
    area: String,
    bbox: String,
    faces: String,
    types: String,
    edges: String,
    features: String,
    /// Mass in g, empty without a density.
    mass: String,
    /// Density in g/cm³, empty without one.
    density: String,
}

impl Lines {
    fn of(s: &Snapshot) -> Self {
        let m = &s.metrics;
        let validity = if m.valid { "valid" } else { "INVALID" };
        let solids = if m.solids == 1 {
            "1 solid".to_string()
        } else {
            format!("{} solids", m.solids)
        };
        let scale = (0..3).fold(0.0_f64, |a, i| a.max(m.bbox.max[i] - m.bbox.min[i]));
        let bbox = ["x", "y", "z"]
            .iter()
            .enumerate()
            .map(|(i, axis)| {
                format!(
                    "{axis} {}..{}",
                    fixed(m.bbox.min[i], scale),
                    fixed(m.bbox.max[i], scale)
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let t = &m.face_types;
        let types = [
            ("plane", t.plane),
            ("cylinder", t.cylinder),
            ("cone", t.cone),
            ("sphere", t.sphere),
            ("torus", t.torus),
            ("spline", t.spline),
            ("other", t.other),
        ]
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(name, n)| format!("{name} {n}"))
        .collect::<Vec<_>>()
        .join(", ");
        let features = feature_line(s, None);
        Lines {
            part: s.part.clone(),
            status: format!("{validity}, {solids}"),
            volume: num(m.volume),
            area: num(m.area),
            bbox,
            faces: m.faces.to_string(),
            types,
            edges: m.edges.to_string(),
            features,
            mass: s.density.map_or(String::new(), |d| {
                format!("{} g", num(m.volume * d / 1000.0))
            }),
            density: s
                .density
                .map_or(String::new(), |d| format!("{} g/cm3", num(d))),
        }
    }

    fn plain(&self) -> String {
        let types = if self.types.is_empty() {
            String::new()
        } else {
            format!(" ({})", self.types)
        };
        let mass = if self.mass.is_empty() {
            String::new()
        } else {
            format!(" mass {} ({})", self.mass, self.density)
        };
        format!(
            "part `{}`: {}\nvolume {} area {}{mass}\nbbox {}\nfaces {}{types}, edges {}\n{}",
            self.part,
            self.status,
            self.volume,
            self.area,
            self.bbox,
            self.faces,
            self.edges,
            self.features
        )
    }
}

/// `features: name count, ...`, at most [`MAX_FEATURES`] names, then `+N more`. With `prev`,
/// a count that differs from the count of the same feature in `prev` shows `(was old)`.
fn feature_line(s: &Snapshot, prev: Option<&Snapshot>) -> String {
    let mut shown: Vec<String> = s
        .features
        .iter()
        .take(MAX_FEATURES)
        .map(|(n, c)| {
            let old = prev.and_then(|p| p.features.iter().find(|(pn, _)| pn == n));
            match old {
                Some((_, o)) if o != c => format!("{n} {c} (was {o})"),
                _ => format!("{n} {c}"),
            }
        })
        .collect();
    if s.features.len() > MAX_FEATURES {
        shown.push(format!("+{} more", s.features.len() - MAX_FEATURES));
    }
    if shown.is_empty() {
        "features: none tagged".to_string()
    } else {
        format!("features: {}", shown.join(", "))
    }
}

/// `now`, followed by `(was old)` if it differs.
fn changed(now: &str, was: &str) -> String {
    if now == was {
        now.to_string()
    } else {
        format!("{now} (was {was})")
    }
}

/// Up to [`MAX_CHANGED`] names, then `+N more`.
fn capped(names: &[&str]) -> String {
    let mut out = names
        .iter()
        .take(MAX_CHANGED)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    if names.len() > MAX_CHANGED {
        out.push_str(&format!(" +{} more", names.len() - MAX_CHANGED));
    }
    out
}

/// `x` with 6 significant digits.
pub fn num(x: f64) -> String {
    fixed(x, x.abs())
}

/// `x` rounded to 6 significant digits of `scale`, trailing zeros trimmed, `-0` as `0`.
pub fn fixed(x: f64, scale: f64) -> String {
    if !x.is_finite() {
        return x.to_string();
    }
    let decimals = if scale > 0.0 && scale.is_finite() {
        (5 - scale.log10().floor() as i64).max(0) as usize
    } else {
        0
    };
    let mut s = format!("{x:.decimals$}");
    if s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if s == "-0" {
        s = "0".to_string();
    }
    s
}
