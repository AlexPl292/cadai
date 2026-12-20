//! Paired comparison of cadai with each competitor backend over the published bench results
//! (`bench/results/`).
//!
//! A pair is one unit (a task, or a ModelMania year) that cadai and one competitor ran in the
//! same result file. A unit with one side only is listed as skipped for that competitor and
//! never compared. Session costs (tokens, turns, tool calls, wall time) belong to the session
//! pair; success counts per task or per scored ModelMania phase. Ratios are
//! cadai / competitor. build123d is the main competitor: its pair fills the top-level report
//! fields; every other backend found in the results goes into `others`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{json, Map, Value};

use crate::bench::row_passed;

const CADAI: &str = "cadai";
/// The competitor of the top-level report fields, the Markdown head and the README table.
const MAIN: &str = "build123d";
const COSTS: [&str; 6] = [
    "input_tokens",
    "output_tokens",
    "tokens",
    "turns",
    "tool_calls",
    "wall_ms",
];

/// Session costs of one backend, in `COSTS` order; `None` when the run did not record it.
type Costs = [Option<u64>; COSTS.len()];

/// A scored unit inside a pair: a task, or one ModelMania phase.
struct Scored {
    suite: &'static str,
    unit: String,
    tier: Option<String>,
    passed: [bool; 2],
}

struct Pair {
    costs: [Costs; 2],
    scored: Vec<Scored>,
}

#[derive(Default)]
struct Tally {
    pairs: u64,
    passed: [u64; 2],
    scored: [u64; 2],
    /// Per cost metric: sums over the pairs where both sides have it.
    sums: [Option<[u64; 2]>; COSTS.len()],
}

impl Tally {
    fn add_costs(&mut self, costs: &[Costs; 2]) {
        self.pairs += 1;
        for (i, sum) in self.sums.iter_mut().enumerate() {
            if let (Some(c), Some(b)) = (costs[0][i], costs[1][i]) {
                let s = sum.get_or_insert([0, 0]);
                s[0] += c;
                s[1] += b;
            }
        }
    }

    fn add_success(&mut self, passed: [bool; 2]) {
        for (side, pass) in passed.into_iter().enumerate() {
            self.scored[side] += 1;
            self.passed[side] += u64::from(pass);
        }
    }

    fn success_ratio(&self) -> Option<f64> {
        let rate = |side: usize| {
            (self.scored[side] > 0).then(|| self.passed[side] as f64 / self.scored[side] as f64)
        };
        ratio(rate(0)?, rate(1)?)
    }

    fn cost_ratio(&self, metric: usize) -> Option<f64> {
        let [c, b] = self.sums[metric]?;
        ratio(c as f64, b as f64)
    }

    /// `backend` names the competitor side.
    fn json(&self, backend: &str) -> Map<String, Value> {
        let side = |s: usize| {
            let mut side = json!({"passed": self.passed[s], "scored": self.scored[s]});
            for (i, key) in COSTS.iter().enumerate() {
                side[*key] = json!(self.sums[i].map(|sum| sum[s]));
            }
            side
        };
        let mut ratios = json!({"success": self.success_ratio()});
        for (i, key) in COSTS.iter().enumerate() {
            ratios[*key] = json!(self.cost_ratio(i));
        }
        let mut map = Map::new();
        map.insert("pairs".into(), json!(self.pairs));
        map.insert(CADAI.into(), side(0));
        map.insert(backend.into(), side(1));
        map.insert("ratio".into(), ratios);
        map
    }
}

fn ratio(cadai: f64, other: f64) -> Option<f64> {
    (other > 0.0).then(|| cadai / other)
}

/// `YYYY-MM-DD` or `YYYY-MM-DD-HHMM`.
fn is_stamp(stamp: &str) -> bool {
    let shape = match stamp.len() {
        10 => "dddd-dd-dd",
        15 => "dddd-dd-dd-dddd",
        _ => return false,
    };
    stamp
        .chars()
        .zip(shape.chars())
        .all(|(c, s)| if s == 'd' { c.is_ascii_digit() } else { c == s })
}

fn task_costs(row: &Value) -> Costs {
    let get = |key: &str| row[key].as_u64();
    let tokens = get("input_tokens")
        .zip(get("output_tokens"))
        .map(|(i, o)| i + o);
    [
        get("input_tokens"),
        get("output_tokens"),
        tokens,
        get("turns"),
        get("tool_calls"),
        get("wall_ms"),
    ]
}

/// A ModelMania usage error publishes `turns: 0, tokens: 0`: no usage recorded.
fn mania_costs(year: &Value) -> Costs {
    let report = &year["report"];
    let usage = report["turns"].as_u64().filter(|t| *t > 0).is_some();
    let get = |key: &str| report[key].as_u64().filter(|_| usage);
    [
        get("input_tokens"),
        get("output_tokens"),
        get("tokens"),
        get("turns"),
        get("tool_calls"),
        year["wall_ms"].as_u64(),
    ]
}

/// The pairs of cadai with one competitor.
#[derive(Default)]
struct PairSet {
    pairs: Vec<Pair>,
    skipped: Vec<Value>,
}

impl PairSet {
    fn skip(&mut self, run: &str, suite: &str, unit: &str, missing: &str) {
        self.skipped
            .push(json!({"run": run, "suite": suite, "unit": unit, "missing": missing}));
    }
}

/// Competitor → its pairs. The main competitor is always there; another backend joins a run's
/// comparison only when that run has a row of it, so older runs list no skips for it.
struct Reader {
    sets: BTreeMap<String, PairSet>,
}

impl Reader {
    /// The competitors of one run: the main one and every other backend of the run.
    fn competitors<'a>(backends: impl Iterator<Item = &'a str>) -> BTreeSet<&'a str> {
        backends.filter(|b| *b != CADAI).chain([MAIN]).collect()
    }

    fn tasks(&mut self, run: &str, file: &str, value: &Value) -> Result<(), String> {
        let rows = value
            .as_array()
            .ok_or_else(|| format!("{file}: expected a list of task rows"))?;
        let mut units: BTreeMap<&str, BTreeMap<&str, &Value>> = BTreeMap::new();
        for (index, row) in rows.iter().enumerate() {
            let task = row["task"]
                .as_str()
                .ok_or_else(|| format!("{file}: row {index}: expected a task name"))?;
            let backend = row["backend"]
                .as_str()
                .filter(|b| !b.is_empty())
                .ok_or_else(|| {
                    format!(
                        "{file}: row {index} ({task}): expected a backend name (cadai, \
                         build123d, text-to-cad, ...), got {}",
                        row["backend"]
                    )
                })?;
            if units
                .entry(task)
                .or_default()
                .insert(backend, row)
                .is_some()
            {
                return Err(format!("{file}: {task} has two {backend} rows"));
            }
        }
        let backends = Self::competitors(units.values().flat_map(|u| u.keys().copied()));
        for backend in backends {
            let set = self.sets.entry(backend.to_owned()).or_default();
            for (task, rows) in &units {
                match (rows.get(CADAI), rows.get(backend)) {
                    (Some(c), Some(b)) => set.pairs.push(Pair {
                        costs: [task_costs(c), task_costs(b)],
                        scored: vec![Scored {
                            suite: "tasks",
                            unit: (*task).to_owned(),
                            tier: None,
                            passed: [row_passed(c), row_passed(b)],
                        }],
                    }),
                    (None, Some(_)) => set.skip(run, "tasks", task, CADAI),
                    (Some(_), None) => set.skip(run, "tasks", task, backend),
                    (None, None) => {}
                }
            }
        }
        Ok(())
    }

    fn mania(&mut self, run: &str, file: &str, value: &Value) -> Result<(), String> {
        let object = value
            .as_object()
            .ok_or_else(|| format!("{file}: expected an object keyed by backend"))?;
        let mut years_of: BTreeMap<&str, &Map<String, Value>> = BTreeMap::new();
        for (backend, entry) in object {
            let years = entry["years"]
                .as_object()
                .ok_or_else(|| format!("{file}: expected {backend}.years to be an object"))?;
            years_of.insert(backend, years);
        }
        let cadai = years_of.get(CADAI).copied();
        for backend in Self::competitors(years_of.keys().copied()) {
            let sides = [cadai, years_of.get(backend).copied()];
            let set = self.sets.entry(backend.to_owned()).or_default();
            set.mania(run, file, backend, sides)?;
        }
        Ok(())
    }
}

impl PairSet {
    fn mania(
        &mut self,
        run: &str,
        file: &str,
        backend: &str,
        sides: [Option<&Map<String, Value>>; 2],
    ) -> Result<(), String> {
        let years: BTreeSet<&String> = sides.iter().flatten().flat_map(|y| y.keys()).collect();
        for year in years {
            let rows = sides.map(|s| s.and_then(|y| y.get(year)));
            let [Some(c), Some(b)] = rows else {
                let missing = if rows[0].is_none() { CADAI } else { backend };
                self.skip(run, "modelmania", year, missing);
                continue;
            };
            let passed = |row: &Value| -> Result<[Option<bool>; 2], String> {
                serde_json::from_value(row["passed"].clone())
                    .map_err(|e| format!("{file}: {year}: check the passed flags: {e}"))
            };
            let (pc, pb) = (passed(c)?, passed(b)?);
            let mut scored = Vec::new();
            for phase in 0..2 {
                if let (Some(pass_c), Some(pass_b)) = (pc[phase], pb[phase]) {
                    let tier = |row: &Value| row["tier"][phase].as_str().map(str::to_owned);
                    scored.push(Scored {
                        suite: "modelmania",
                        unit: format!("{year} phase{}", phase + 1),
                        tier: tier(c).or_else(|| tier(b)),
                        passed: [pass_c, pass_b],
                    });
                }
            }
            self.pairs.push(Pair {
                costs: [mania_costs(c), mania_costs(b)],
                scored,
            });
        }
        Ok(())
    }
}

fn groups(scored: &Scored) -> Vec<String> {
    match scored.suite {
        "tasks" => vec!["tasks".into(), "all".into()],
        _ => vec![
            "modelmania".into(),
            format!(
                "modelmania {}",
                scored.tier.as_deref().unwrap_or("untiered")
            ),
            "all".into(),
        ],
    }
}

const GROUP_ORDER: [&str; 6] = [
    "tasks",
    "modelmania",
    "modelmania official",
    "modelmania community",
    "modelmania untiered",
    "all",
];

fn fmt_ratio(value: Option<f64>) -> String {
    value.map_or("–".into(), |v| format!("{v:.2}"))
}

/// One table row; `tier` is `None` in the totals table, which has no tier column.
fn md_row(name: &str, tier: Option<&str>, tally: &Tally) -> String {
    let mut cells = vec![name.to_owned()];
    cells.extend(tier.map(str::to_owned));
    cells.extend([
        tally.pairs.to_string(),
        format!("{}/{}", tally.passed[0], tally.scored[0]),
        format!("{}/{}", tally.passed[1], tally.scored[1]),
        fmt_ratio(tally.success_ratio()),
    ]);
    cells.extend((0..COSTS.len()).map(|i| fmt_ratio(tally.cost_ratio(i))));
    format!("| {} |\n", cells.join(" | "))
}

/// Table head after the name columns; `backend` names the competitor.
fn md_head(backend: &str) -> String {
    format!(
        "| pairs | success cadai | success {backend} | success ratio | input tokens | \
         output tokens | tokens | turns | tool calls | wall |\n"
    )
}

/// Reads every `<stamp>.json` and `modelmania-<stamp>.json` in `dir` and returns the report
/// as JSON (`advantage.json`) and Markdown (`advantage.md`).
pub fn report(dir: &Path) -> Result<(Value, String), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // (stamp, is ModelMania) → file name; sorted by run, tasks before ModelMania.
    let mut files: BTreeMap<(String, bool), String> = BTreeMap::new();
    for entry in entries {
        let name = entry
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .file_name()
            .to_string_lossy()
            .into_owned();
        let Some(stem) = name.strip_suffix(".json") else {
            continue;
        };
        let (stamp, mania) = match stem.strip_prefix("modelmania-") {
            Some(stamp) => (stamp, true),
            None => (stem, false),
        };
        if is_stamp(stamp) {
            files.insert((stamp.to_owned(), mania), name);
        }
    }
    if files.is_empty() {
        return Err(format!(
            "no bench results in {}: expected <stamp>.json or modelmania-<stamp>.json \
             (stamp YYYY-MM-DD or YYYY-MM-DD-HHMM), published by scripts/bench.sh",
            dir.display()
        ));
    }
    let mut reader = Reader {
        sets: BTreeMap::from([(MAIN.to_owned(), PairSet::default())]),
    };
    let mut runs = BTreeSet::new();
    for ((stamp, mania), name) in &files {
        let bytes = fs::read(dir.join(name)).map_err(|e| format!("{name}: {e}"))?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))?;
        if *mania {
            reader.mania(stamp, name, &value)?;
        } else {
            reader.tasks(stamp, name, &value)?;
        }
        runs.insert(stamp.clone());
    }

    let runs: Vec<String> = runs.into_iter().collect();
    let mut md = String::from("# cadai vs build123d: paired bench results\n\n");
    md.push_str(&format!("Runs: {}.\n\n", runs.join(", ")));
    md.push_str(
        "A pair is one task or ModelMania year that both backends ran in the same run. \
         Ratio = cadai / build123d: success above 1 and costs below 1 favour cadai. \
         A cost ratio covers only the pairs where both sides recorded it (older ModelMania \
         runs have no input/output split); `–` = no such pair. Sums are in `advantage.json`.\n\n",
    );
    let (main, main_md) = pair_report(
        MAIN,
        &reader.sets[MAIN],
        [
            "Totals".into(),
            "Units, worst for cadai first".into(),
            "Skipped (one backend only)".into(),
        ],
    );
    md.push_str(&main_md);
    let mut others = Map::new();
    for (backend, set) in reader.sets.iter().filter(|(b, _)| *b != MAIN) {
        md.push_str(&format!(
            "\n# cadai vs {backend}\n\nA pair is one task or ModelMania year that cadai and \
             {backend} ran in the same run. Ratio = cadai / {backend}.\n\n"
        ));
        let (json, section) = pair_report(
            backend,
            set,
            [
                format!("{backend}: totals"),
                format!("{backend}: units, worst for cadai first"),
                format!("{backend}: skipped (one side only)"),
            ],
        );
        md.push_str(&section);
        others.insert(backend.clone(), Value::Object(json));
    }
    let mut json = json!({"runs": runs});
    json.as_object_mut().unwrap().extend(main);
    json["others"] = Value::Object(others);
    Ok((json, md))
}

/// The `skipped`, `units` and `groups` fields and the Markdown sections (totals, units,
/// skipped; `headings` in that order) of cadai vs `backend`.
fn pair_report(
    backend: &str,
    set: &PairSet,
    headings: [String; 3],
) -> (Map<String, Value>, String) {
    let mut units: BTreeMap<(&str, &str, Option<&str>), Tally> = BTreeMap::new();
    let mut group_tallies: BTreeMap<String, Tally> = BTreeMap::new();
    for pair in &set.pairs {
        let mut touched = BTreeSet::new();
        for scored in &pair.scored {
            let unit = units
                .entry((scored.suite, &scored.unit, scored.tier.as_deref()))
                .or_default();
            unit.add_costs(&pair.costs);
            unit.add_success(scored.passed);
            for group in groups(scored) {
                group_tallies
                    .entry(group.clone())
                    .or_default()
                    .add_success(scored.passed);
                touched.insert(group);
            }
        }
        for group in touched {
            group_tallies
                .entry(group)
                .or_default()
                .add_costs(&pair.costs);
        }
    }

    let unit_json: Vec<Value> = units
        .iter()
        .map(|((suite, unit, tier), tally)| {
            let mut map = Map::new();
            map.insert("suite".into(), json!(suite));
            map.insert("unit".into(), json!(unit));
            map.insert("tier".into(), json!(tier));
            map.extend(tally.json(backend));
            Value::Object(map)
        })
        .collect();
    let ordered_groups: Vec<(&str, &Tally)> = GROUP_ORDER
        .iter()
        .filter_map(|g| group_tallies.get(*g).map(|t| (*g, t)))
        .collect();
    let group_json: Vec<Value> = ordered_groups
        .iter()
        .map(|(group, tally)| {
            let mut map = Map::new();
            map.insert("group".into(), json!(group));
            map.extend(tally.json(backend));
            Value::Object(map)
        })
        .collect();
    let mut json = Map::new();
    json.insert("skipped".into(), json!(set.skipped));
    json.insert("units".into(), json!(unit_json));
    json.insert("groups".into(), json!(group_json));

    let [totals, units_heading, skipped] = headings;
    let head = md_head(backend);
    let mut md = format!("## {totals}\n\n| group {head}");
    md.push_str(&"|---".repeat(5 + COSTS.len()));
    md.push_str("|\n");
    for (group, tally) in &ordered_groups {
        md.push_str(&md_row(group, None, tally));
    }
    md.push_str(&format!("\n## {units_heading}\n\n| unit | tier {head}"));
    md.push_str(&"|---".repeat(6 + COSTS.len()));
    md.push_str("|\n");
    let mut worst: Vec<(String, Option<&str>, &Tally)> = units
        .iter()
        .map(|((suite, unit, tier), tally)| (format!("{suite} {unit}"), *tier, tally))
        .collect();
    // Success ratio ascending, then token ratio descending, missing ratios last; then name.
    // A unit that neither backend solves sorts as a success tie (1.0): it is no cadai win.
    let success = |t: &Tally| {
        if t.passed == [0, 0] {
            1.0
        } else {
            t.success_ratio().unwrap_or(f64::INFINITY)
        }
    };
    let high_first = |v: Option<f64>| -v.unwrap_or(f64::NEG_INFINITY);
    worst.sort_by(|a, b| {
        success(a.2)
            .total_cmp(&success(b.2))
            .then(high_first(a.2.cost_ratio(2)).total_cmp(&high_first(b.2.cost_ratio(2))))
            .then_with(|| a.0.cmp(&b.0))
    });
    for (name, tier, tally) in &worst {
        md.push_str(&md_row(name, Some(tier.unwrap_or("")), tally));
    }
    if !set.skipped.is_empty() {
        md.push_str(&format!("\n## {skipped}\n\n"));
        for s in &set.skipped {
            md.push_str(&format!(
                "- {} {} {}: no {} session\n",
                s["run"].as_str().unwrap_or_default(),
                s["suite"].as_str().unwrap_or_default(),
                s["unit"].as_str().unwrap_or_default(),
                s["missing"].as_str().unwrap_or_default(),
            ));
        }
    }
    (json, md)
}

/// First line of the generated README block.
pub const README_BEGIN: &str =
    "<!-- bench:begin (generated by `advantage --readme` from bench/results/advantage.json) -->";
/// Last line of the generated README block.
pub const README_END: &str = "<!-- bench:end -->";

/// README rows: report group and its label.
const README_GROUPS: [(&str, &str); 3] = [
    ("tasks", "tasks"),
    ("modelmania", "ModelMania"),
    ("all", "all"),
];
/// README ratio columns: `ratio` keys of a report group.
const README_RATIOS: [&str; 4] = ["input_tokens", "output_tokens", "tool_calls", "wall_ms"];
/// Labels of `README_RATIOS` in the per-competitor lines.
const README_RATIO_LABELS: [&str; 4] = ["input tokens", "output tokens", "tool calls", "wall time"];

const README_REGENERATE: &str =
    "regenerate it with `cargo run -q -p cad-evals --bin advantage -- bench/results --readme README.md`";

/// The README benchmark block for an `advantage.json` report, markers included.
pub fn readme_block(report: &Value) -> String {
    let runs: Vec<&str> = report["runs"]
        .as_array()
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let day = |stamp: &str| stamp.get(..10).unwrap_or(stamp).to_owned();
    let first = runs.first().map(|s| day(s)).unwrap_or_default();
    let last = runs.last().map(|s| day(s)).unwrap_or_default();
    let when = if first == last {
        format!("on {first}")
    } else {
        format!("from {first} to {last}")
    };
    let groups: Vec<&Value> = report["groups"]
        .as_array()
        .map(|g| g.iter().collect())
        .unwrap_or_default();
    let group = |name: &str| groups.iter().copied().find(|g| g["group"] == name);
    let count = |g: &Value, side: &str| {
        [
            g[side]["passed"].as_u64().unwrap_or(0),
            g[side]["scored"].as_u64().unwrap_or(0),
        ]
    };

    let mut lines = vec![
        README_BEGIN.to_owned(),
        String::new(),
        format!(
            "Paired runs {when} ([advantage.md](bench/results/advantage.md)). \
             Ratios are cadai / build123d; below 1 favours cadai."
        ),
        String::new(),
        "| suite | pairs | cadai | build123d | input tokens | output tokens | tool calls | wall time |"
            .to_owned(),
        "|---|---|---|---|---|---|---|---|".to_owned(),
    ];
    for (key, label) in README_GROUPS {
        let Some(g) = group(key) else { continue };
        let [pc, sc] = count(g, "cadai");
        let [pb, sb] = count(g, "build123d");
        let mut cells = vec![
            label.to_owned(),
            g["pairs"].as_u64().unwrap_or(0).to_string(),
            format!("{pc}/{sc}"),
            format!("{pb}/{sb}"),
        ];
        cells.extend(
            README_RATIOS
                .iter()
                .map(|r| fmt_ratio(g["ratio"][*r].as_f64())),
        );
        lines.push(format!("| {} |", cells.join(" | ")));
    }
    lines.push(String::new());
    let mut bullets = Vec::new();
    if let Some(all) = group("all") {
        let [pc, sc] = count(all, "cadai");
        let [pb, sb] = count(all, "build123d");
        // Rates compared without rounding: pc/sc against pb/sb.
        let (c, b) = (pc * sb, pb * sc);
        let verdict = match c.cmp(&b) {
            std::cmp::Ordering::Equal => "no measured win yet",
            std::cmp::Ordering::Greater => "cadai solves more",
            std::cmp::Ordering::Less => "build123d solves more",
        };
        let counts = if [pc, sc] == [pb, sb] {
            format!("{pc}/{sc} for each backend")
        } else {
            format!("cadai {pc}/{sc}, build123d {pb}/{sb}")
        };
        bullets.push(format!("- Success: **{verdict}**, {counts}."));
        if let Some(input) = all["ratio"]["input_tokens"].as_f64() {
            bullets.push(format!(
                "- Input tokens: cadai uses {input:.2} times the input tokens of build123d \
                 over {} pairs.",
                all["pairs"].as_u64().unwrap_or(0)
            ));
        }
    }
    // One line per other competitor, over its `all` group.
    if let Some(others) = report["others"].as_object() {
        for (backend, other) in others {
            let Some(all) = other["groups"]
                .as_array()
                .and_then(|g| g.iter().find(|g| g["group"] == "all"))
            else {
                continue;
            };
            let [pc, sc] = count(all, "cadai");
            let [pb, sb] = count(all, backend);
            let ratios: Vec<String> = README_RATIOS
                .iter()
                .zip(README_RATIO_LABELS)
                .map(|(key, label)| format!("{label} {}", fmt_ratio(all["ratio"][*key].as_f64())))
                .collect();
            bullets.push(format!(
                "- {backend}: cadai {pc}/{sc}, {backend} {pb}/{sb} over {} pairs; \
                 cadai / {backend} ratios: {}.",
                all["pairs"].as_u64().unwrap_or(0),
                ratios.join(", ")
            ));
        }
    }
    if !bullets.is_empty() {
        lines.extend(bullets);
        lines.push(String::new());
    }
    lines.push(README_END.to_owned());
    lines.push(String::new());
    lines.join("\n")
}

/// Byte range of the block in `readme`: from the start of the begin line to the end of the
/// end line, its newline included.
fn block_range(readme: &str) -> Result<std::ops::Range<usize>, String> {
    let begin_prefix = "<!-- bench:begin";
    let mut begins = Vec::new();
    let mut ends = Vec::new();
    let mut at = 0;
    for line in readme.split_inclusive('\n') {
        let text = line.trim_end();
        if text.starts_with(begin_prefix) {
            begins.push(at);
        } else if text == README_END {
            ends.push(at + line.len());
        }
        at += line.len();
    }
    match (begins.as_slice(), ends.as_slice()) {
        ([b], [e]) if b < e => Ok(*b..*e),
        _ => Err(format!(
            "the README needs one benchmark block: a line starting with `{begin_prefix}`, then a \
             line `{README_END}` (found {} begin and {} end lines); add both markers where the \
             benchmark table goes, then {README_REGENERATE}",
            begins.len(),
            ends.len()
        )),
    }
}

/// `readme` with the text between the block markers replaced by `block`.
pub fn splice_readme(readme: &str, block: &str) -> Result<String, String> {
    let range = block_range(readme)?;
    Ok(format!(
        "{}{block}{}",
        &readme[..range.start],
        &readme[range.end..]
    ))
}

/// Checks that the README block equals the generator output for `report`.
pub fn check_readme(readme: &str, report: &Value) -> Result<(), String> {
    let range = block_range(readme)?;
    let have = &readme[range];
    let want = readme_block(report);
    if have == want {
        return Ok(());
    }
    let (h, w): (Vec<&str>, Vec<&str>) = (have.lines().collect(), want.lines().collect());
    if h == w {
        return Err(format!(
            "the README benchmark block lacks the newline after `{README_END}`; add it, or \
             {README_REGENERATE}"
        ));
    }
    let diff: Vec<String> = (0..h.len().max(w.len()))
        .filter(|i| h.get(*i) != w.get(*i))
        .map(|i| {
            format!(
                "  README:    {}\n  generated: {}",
                h.get(i).unwrap_or(&"(none)"),
                w.get(i).unwrap_or(&"(none)")
            )
        })
        .collect();
    Err(format!(
        "the README benchmark block differs from advantage.json; {README_REGENERATE}:\n{}",
        diff.join("\n")
    ))
}

/// Rewrites the benchmark block of the README at `path` from the report in `dir`.
pub fn write_readme(dir: &Path, path: &Path) -> Result<(), String> {
    let (json, _) = report(dir)?;
    let readme = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = splice_readme(&readme, &readme_block(&json))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes `advantage.json` and `advantage.md` into `dir`.
pub fn write(dir: &Path) -> Result<(), String> {
    let (json, md) = report(dir)?;
    let text = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())? + "\n";
    let path = dir.join("advantage.json");
    fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    let path = dir.join("advantage.md");
    fs::write(&path, md).map_err(|e| format!("{}: {e}", path.display()))
}
