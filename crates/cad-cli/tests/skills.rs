//! T050: product skills in `skills/` — Agent Skills format, `cad skills` CLI, benchmark
//! integrity and the benchmark session prompt.
//!
//! Provenance of expected values: the files in `skills/` themselves (the CLI must serve them
//! byte for byte); the Agent Skills frontmatter rules from agentskills.io/specification
//! (name 1–64 of `[a-z0-9-]`, no leading, trailing or double hyphen, equal to the directory;
//! description 1–1024 characters; body under 500 lines); forbidden values from
//! `bench/modelmania/manifest.json`, `bench/tasks/*/reference.json` and the
//! `evals/parts/*/expected.json` they point to.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

/// Skills the task requires.
const REQUIRED: &[&str] = &["cadai-modeling", "cadai-from-drawing"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn skills_dir() -> PathBuf {
    root().join("skills")
}

/// Skill directory names on disk, sorted.
fn skill_names() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(skills_dir())
        .unwrap_or_else(|e| panic!("skills/ must exist: {e}"))
        .map(|e| e.unwrap())
        .filter(|e| e.file_type().unwrap().is_dir())
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// Files of one skill, relative to its directory with `/` separators, sorted.
fn skill_files(name: &str) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap();
                let parts: Vec<String> = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                out.push(parts.join("/"));
            }
        }
    }
    let base = skills_dir().join(name);
    let mut out = Vec::new();
    walk(&base, &base, &mut out);
    out.sort();
    out
}

/// Frontmatter key/value pairs and the body of a SKILL.md.
fn frontmatter(text: &str) -> (BTreeMap<String, String>, String) {
    let rest = text
        .strip_prefix("---\n")
        .expect("SKILL.md starts with `---` and a line feed");
    let end = rest
        .find("\n---\n")
        .expect("frontmatter ends with a `---` line");
    let mut map = BTreeMap::new();
    for line in rest[..end].lines() {
        let (k, v) = line
            .split_once(": ")
            .unwrap_or_else(|| panic!("frontmatter line `{line}` must be `key: value`"));
        assert!(
            map.insert(k.to_string(), v.to_string()).is_none(),
            "duplicate key `{k}`"
        );
    }
    (map, rest[end + 5..].to_string())
}

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

#[test]
fn required_skills_exist() {
    let names = skill_names();
    for r in REQUIRED {
        assert!(names.iter().any(|n| n == r), "skill `{r}` in {names:?}");
    }
}

#[test]
fn skill_files_follow_the_agent_skills_format() {
    let names = skill_names();
    assert!(!names.is_empty(), "no skills in skills/");
    for name in &names {
        let path = skills_dir().join(name).join("SKILL.md");
        let src =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let (fm, body) = frontmatter(&src);
        for k in fm.keys() {
            assert!(
                ["name", "description", "license", "compatibility"].contains(&k.as_str()),
                "{name}: unknown or non-flat frontmatter key `{k}`"
            );
        }
        for (k, v) in &fm {
            // A YAML plain scalar: no indicator at the start, no `: ` or ` #` inside.
            assert!(
                !v.is_empty()
                    && !v.starts_with(|c: char| "-?:,[]{}#&*!|>'\"%@`".contains(c))
                    && !v.contains(": ")
                    && !v.contains(" #")
                    && v.trim() == v,
                "{name}: `{k}` must be a plain YAML scalar: `{v}`"
            );
        }
        let n = fm.get("name").expect("frontmatter `name`");
        assert_eq!(n, name, "frontmatter name equals the directory name");
        assert!(
            (1..=64).contains(&n.len())
                && n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                && !n.starts_with('-')
                && !n.ends_with('-')
                && !n.contains("--"),
            "bad skill name `{n}`"
        );
        let d = fm.get("description").expect("frontmatter `description`");
        assert!(
            (1..=1024).contains(&d.chars().count()),
            "{name}: description length {}",
            d.chars().count()
        );
        if let Some(c) = fm.get("compatibility") {
            assert!(c.chars().count() <= 500, "{name}: compatibility too long");
        }
        let lines = body.lines().count();
        assert!(lines > 10, "{name}: body too short ({lines} lines)");
        assert!(
            lines < 500,
            "{name}: body has {lines} lines, keep it under 500"
        );
        // Every relative link points at a file of the skill.
        for file in skill_files(name) {
            assert!(
                !file.contains('\\') && !file.starts_with('.'),
                "{name}: file `{file}`"
            );
        }
        for target in body
            .split("](")
            .skip(1)
            .filter_map(|s| s.split(')').next())
            .filter(|t| !t.contains("://"))
        {
            assert!(
                skill_files(name).iter().any(|f| f == target),
                "{name}: link `{target}` is not a file of the skill"
            );
        }
    }
}

#[test]
fn cli_lists_every_skill_with_its_description() {
    let o = cad(&["skills", "list"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let out = text(&o.stdout);
    let names = skill_names();
    assert_eq!(
        out.lines().count(),
        names.len(),
        "one line per skill:\n{out}"
    );
    for name in names {
        let src = std::fs::read_to_string(skills_dir().join(&name).join("SKILL.md")).unwrap();
        let (fm, _) = frontmatter(&src);
        let line = format!("{name}: {}", fm["description"]);
        assert!(out.lines().any(|l| l == line), "line `{line}` in:\n{out}");
    }
}

#[test]
fn cli_shows_every_skill_file_byte_for_byte() {
    for name in skill_names() {
        let disk = std::fs::read(skills_dir().join(&name).join("SKILL.md")).unwrap();
        let o = cad(&["skills", "show", &name]);
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        assert!(
            o.stdout == disk,
            "`cad skills show {name}` differs from SKILL.md"
        );
        for file in skill_files(&name) {
            let disk = std::fs::read(skills_dir().join(&name).join(&file)).unwrap();
            let o = cad(&["skills", "show", &name, &file]);
            assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
            assert!(o.stdout == disk, "`cad skills show {name} {file}` differs");
        }
    }
}

#[test]
fn cli_unknown_skill_or_file_is_a_clear_error() {
    let o = cad(&["skills", "show", "nope"]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(err.contains("nope"), "{err}");
    for r in REQUIRED {
        assert!(err.contains(r), "hint lists `{r}`: {err}");
    }

    for bad in [
        "missing.md",
        "../cadai-from-drawing/SKILL.md",
        "/etc/passwd",
    ] {
        let o = cad(&["skills", "show", "cadai-modeling", bad]);
        assert_eq!(o.status.code(), Some(1), "{bad}");
        let err = text(&o.stderr);
        assert!(err.contains(bad) && err.contains("SKILL.md"), "{err}");
        assert!(o.stdout.is_empty(), "{bad}: no output on error");
    }

    let o = cad(&["skills"]);
    assert_eq!(o.status.code(), Some(2), "usage error");
    let o = cad(&["help"]);
    assert!(text(&o.stdout).contains("skills"), "help mentions skills");
}

/// Every number in `v`, recursively.
fn numbers(v: &Value, out: &mut Vec<f64>) {
    match v {
        Value::Number(n) => out.push(n.as_f64().unwrap()),
        Value::Array(a) => a.iter().for_each(|x| numbers(x, out)),
        Value::Object(o) => o.values().for_each(|x| numbers(x, out)),
        _ => {}
    }
}

fn read_json(p: &Path) -> Value {
    let s = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    serde_json::from_str(&s).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Numbers in `text` with their count of decimals.
fn text_numbers(text: &str) -> Vec<(f64, usize, String)> {
    let mut out = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let starts = chars[i].is_ascii_digit()
            && (i == 0 || !(chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '_'));
        if !starts {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
        let mut decimals = 0;
        if j + 1 < chars.len() && chars[j] == '.' && chars[j + 1].is_ascii_digit() {
            j += 1;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
                decimals += 1;
            }
        }
        let s: String = chars[i..j].iter().collect();
        out.push((s.parse().unwrap(), decimals, s));
        i = j;
    }
    out
}

/// A value that a skill must not contain: non-integer or at least 100 in magnitude.
fn distinctive(v: f64) -> bool {
    v.abs() >= 1e-6 && (v.fract() != 0.0 || v.abs() >= 100.0)
}

#[test]
fn skills_hold_no_benchmark_answers() {
    let mut forbidden: Vec<f64> = Vec::new();
    let mut names: Vec<String> = Vec::new();

    let manifest = read_json(&root().join("bench/modelmania/manifest.json"));
    let years = manifest["years"].as_array().expect("manifest years");
    assert!(!years.is_empty());
    for y in years {
        numbers(&y["answers"], &mut forbidden);
        numbers(&y["other_answers"], &mut forbidden);
        if let Some(t) = y["title"].as_str() {
            names.push(t.to_lowercase());
        }
    }
    let tasks = root().join("bench/tasks");
    for e in std::fs::read_dir(&tasks).unwrap() {
        let dir = e.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        names.push(dir.file_name().unwrap().to_string_lossy().to_lowercase());
        let reference = read_json(&dir.join("reference.json"));
        numbers(&reference, &mut forbidden);
        if let Some(oracle) = reference["oracle"].as_str() {
            numbers(&read_json(&dir.join(oracle)), &mut forbidden);
        }
    }
    for e in std::fs::read_dir(root().join("evals/parts")).unwrap() {
        let p = e.unwrap().path().join("expected.json");
        if p.exists() {
            numbers(&read_json(&p), &mut forbidden);
        }
    }
    forbidden.retain(|v| distinctive(*v));
    assert!(forbidden.len() > 20, "too few answers found: {forbidden:?}");

    let required: Vec<String> = skill_names();
    for r in REQUIRED {
        assert!(required.iter().any(|n| n == r), "skill `{r}` must exist");
    }
    for name in skill_names() {
        for file in skill_files(&name) {
            let src = std::fs::read_to_string(skills_dir().join(&name).join(&file)).unwrap();
            let lower = src.to_lowercase();
            for n in &names {
                assert!(
                    !contains_word(&lower, n),
                    "{name}/{file} names benchmark item `{n}`"
                );
            }
            for (value, decimals, s) in text_numbers(&src) {
                if !distinctive(value) {
                    continue;
                }
                let half = 0.5 * 10f64.powi(-(decimals as i32));
                for f in &forbidden {
                    assert!(
                        (f.abs() - value).abs() > half * (1.0 + 1e-9),
                        "{name}/{file}: number {s} matches benchmark value {f}"
                    );
                }
            }
        }
    }
}

/// `word` occurs in `text` with no letter, digit, `_` or `-` right before or after it.
fn contains_word(text: &str, word: &str) -> bool {
    let inner = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !before.is_some_and(inner) && !after.is_some_and(inner)
    })
}

#[test]
fn integrity_scan_catches_a_rounded_answer() {
    assert!(contains_word("build a pin here", "pin"));
    assert!(!contains_word("spinning", "pin"));
    assert!(contains_word("the l_bracket task", "l_bracket"));
    // 1570.8 is π·5²·20 = 1570.796... rounded; 75.29 is 75.29.
    let found = text_numbers("volume 1570.8 and pz 75.29, size 12");
    let half = |d: usize| 0.5 * 10f64.powi(-(d as i32));
    let hit = |f: f64| {
        found
            .iter()
            .any(|(v, d, _)| distinctive(*v) && (f - v).abs() <= half(*d) * (1.0 + 1e-9))
    };
    assert!(hit(std::f64::consts::PI * 25.0 * 20.0));
    assert!(hit(75.29));
    assert!(!hit(12.5));
}

/// The prompt that `scripts/bench-agent.sh` gives a session.
fn bench_prompt(suite: &str, backend: &str) -> String {
    let job = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("skills-bench")
        .join(format!(
            "{suite}-{backend}-{:?}",
            std::thread::current().id()
        ));
    let _ = std::fs::remove_dir_all(&job);
    std::fs::create_dir_all(&job).unwrap();
    let out = job.with_extension("prompt");
    let o = Command::new("bash")
        .arg(root().join("scripts/bench-agent.sh"))
        .current_dir(&job)
        .env("BENCH_AGENT", "fake")
        .env("BENCH_SUITE", suite)
        .env("BENCH_BACKEND", backend)
        .env("BENCH_T2C_HOME", job.with_extension("t2c-home"))
        .env("FAKE_AGENT_PROMPT_OUT", &out)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o.stderr));
    std::fs::read_to_string(&out).unwrap_or_else(|e| panic!("prompt file: {e}"))
}

#[test]
fn bench_sessions_get_the_skills_like_a_cli_user() {
    let p = bench_prompt("tasks", "cadai");
    assert!(p.contains("cad skills show cadai-modeling"), "{p}");
    let p = bench_prompt("modelmania", "cadai");
    assert!(p.contains("cad skills show cadai-modeling"), "{p}");
    assert!(p.contains("cad skills show cadai-from-drawing"), "{p}");
    let p = bench_prompt("tasks", "build123d");
    assert!(
        !p.contains("cad skills"),
        "build123d sessions get no cadai skills: {p}"
    );
}

/// The backticked spans of `prompt` that are one shell command line running every command of
/// `parts` as its own simple command (split on `;`, `&&` and `||`).
fn one_line_commands<'a>(prompt: &'a str, parts: &[&str]) -> Vec<&'a str> {
    prompt
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|span| {
            let simple: Vec<&str> = span
                .split(';')
                .flat_map(|s| s.split("&&"))
                .flat_map(|s| s.split("||"))
                .map(str::trim)
                .collect();
            !span.contains('\n') && parts.iter().all(|p| simple.contains(p))
        })
        .collect()
}

/// No sentence of the prompt tells the agent to read a skill first on its own.
fn no_skill_alone_first(p: &str) {
    for sentence in p.split(". ") {
        let lower = sentence.to_lowercase();
        assert!(
            !(lower.contains("first") && lower.contains("skill") && !lower.contains("cat ")),
            "a skill alone comes first: {sentence:?}\n{p}"
        );
    }
}

/// T187: a cadai session reads the task and its skills in one shell call.
#[test]
fn cadai_sessions_read_the_task_and_skill_in_one_call() {
    let p = bench_prompt("tasks", "cadai");
    let cmds = one_line_commands(&p, &["cat prompt.md", "cad skills show cadai-modeling"]);
    assert!(!cmds.is_empty(), "no one-line task + skill command: {p}");
    no_skill_alone_first(&p);

    let p = bench_prompt("modelmania", "cadai");
    let cmds = one_line_commands(
        &p,
        &[
            "cat bench/modelmania/task.md",
            "cad skills show cadai-modeling",
            "cad skills show cadai-from-drawing",
        ],
    );
    assert!(
        !cmds.is_empty(),
        "no one-line task + both skills command: {p}"
    );
    no_skill_alone_first(&p);
}

/// T187 review: the one-call read is the first thing a cadai prompt asks for, before any
/// sentence that names a task read alone.
#[test]
fn cadai_prompt_opens_with_the_one_call_read() {
    for (suite, read) in [
        ("tasks", "cat prompt.md"),
        ("modelmania", "cat bench/modelmania/task.md"),
    ] {
        let p = bench_prompt(suite, "cadai");
        let first = p.split(". ").next().unwrap_or_default();
        assert!(
            first.contains(read) && first.contains("cad skills show cadai-modeling"),
            "{suite}: first sentence {first:?}\n{p}"
        );
    }
}

/// T187: other backends keep their prompt. Expected texts: `scripts/bench-agent.sh` at the base
/// commit f93f9bd (fake agent, no BENCH_OUTPUTS/BENCH_PARTS, `FAKE_AGENT_PROMPT_OUT`).
#[test]
fn other_backends_keep_their_bench_prompt() {
    let tail = "Units are mm. Work only in this directory. The host measures your saved files; you do not need to report numbers.";
    let b123d = "Use build123d 0.14 in Python. Run scripts with `bench-python <file>`. The script binds the final part to the global `result`.";
    let t2c = "Use text-to-cad: build123d models in Python, run and exported with its `cad` command. Follow its `cad` skill.";
    let tasks_py = "Read prompt.md in this directory and build that part. Save the final model as model.py in this directory.";
    let tasks_t2c = "Read prompt.md in this directory and build that part. Save the final model script as model.py and export the part as model.step in this directory.";
    let mania_py = "Read the task file under bench/modelmania/ in this directory and its drawings. Build Phase 1 and save it as phase1.py in this directory. Then, if the task has a Phase 2, edit that model for Phase 2 and save it as phase2.py.";
    let mania_t2c = "Read the task file under bench/modelmania/ in this directory and its drawings. Build Phase 1, save the model script as phase1.py and export the part as phase1.step in this directory. Then, if the task has a Phase 2, edit that model for Phase 2, save it as phase2.py and export it as phase2.step.";
    for (suite, backend, expected) in [
        ("tasks", "build123d", format!("{tasks_py} {b123d} {tail}")),
        (
            "modelmania",
            "build123d",
            format!("{mania_py} {b123d} {tail}"),
        ),
        ("tasks", "text-to-cad", format!("{tasks_t2c} {t2c} {tail}")),
        (
            "modelmania",
            "text-to-cad",
            format!("{mania_t2c} {t2c} {tail}"),
        ),
    ] {
        assert_eq!(bench_prompt(suite, backend), expected, "{suite} {backend}");
    }
}

/// The `## Loop` section of a skill body: from its heading to the next `## ` heading.
fn loop_section(text: &str) -> String {
    let start = text.find("\n## Loop\n").expect("a `## Loop` section");
    let rest = &text[start + 1..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
    rest[..end].to_string()
}

/// T182: in the modeling loop the preview is conditional; drawings keep it.
/// Size limit: `skills/cadai-modeling/SKILL.md` is 5042 chars (5045 bytes) at commit 849a233
/// (`git show 849a233:skills/cadai-modeling/SKILL.md | wc -m`), + 200 allowed.
#[test]
fn modeling_loop_previews_only_when_the_observation_cannot_confirm() {
    let modeling = std::fs::read_to_string(skills_dir().join("cadai-modeling/SKILL.md")).unwrap();
    let section = loop_section(&modeling);
    let view_line = section
        .lines()
        .find(|l| l.contains("--view"))
        .unwrap_or_else(|| panic!("a `--view` line in the loop:\n{section}"));
    assert!(view_line.contains("only when"), "{view_line}");
    assert!(section.contains("without a preview"), "{section}");
    assert!(
        modeling.chars().count() <= 5042 + 200,
        "cadai-modeling grew to {} chars",
        modeling.chars().count()
    );
    let drawing =
        std::fs::read_to_string(skills_dir().join("cadai-from-drawing/SKILL.md")).unwrap();
    assert!(drawing.contains("--view sheet"), "{drawing}");
}

fn modeling_file(rel: &str) -> String {
    std::fs::read_to_string(skills_dir().join("cadai-modeling").join(rel)).unwrap()
}

/// `name(` occurs in `text` as a call: no letter, digit or `_` right before it.
fn names_call(text: &str, name: &str) -> bool {
    let call = format!("{name}(");
    text.match_indices(&call).any(|(i, _)| {
        !text[..i]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// T184: the language card leads to `rib` and shows its drafted form on the same line.
#[test]
fn modeling_card_names_rib_with_draft() {
    let skill = modeling_file("SKILL.md");
    assert!(names_call(&skill, "rib"), "SKILL.md never names `rib(`");
    assert!(
        skill
            .lines()
            .any(|l| names_call(l, "rib") && l.contains("draft=")),
        "no SKILL.md line holds both `rib(` and `draft=`"
    );
}

/// T184: `references/features.md` has a rib entry with the growth direction.
#[test]
fn features_reference_has_a_rib_entry() {
    let features = modeling_file("references/features.md");
    assert!(
        names_call(&features, "rib"),
        "features.md never names `rib(`"
    );
    assert!(
        features.contains("direction="),
        "features.md has no `direction=`"
    );
}

/// T184: every feature builtin with its own `cad spec` topic is named as a call in the
/// modeling skill (SKILL.md or a file in `references/`). Provenance of the list: the task
/// criteria; `cad spec` must know each name.
#[test]
fn modeling_skill_names_every_feature_builtin() {
    const FEATURES: &[&str] = &[
        "rib",
        "full_round",
        "draft",
        "thread",
        "hull",
        "loft",
        "sweep",
        "shell",
        "hole",
    ];
    let out = cad(&[&["spec"][..], FEATURES].concat());
    assert!(out.status.success(), "{}", text(&out.stderr));
    let texts: Vec<String> = skill_files("cadai-modeling")
        .iter()
        .filter(|f| f.as_str() == "SKILL.md" || f.starts_with("references/"))
        .map(|f| modeling_file(f))
        .collect();
    let missing: Vec<&str> = FEATURES
        .iter()
        .copied()
        .filter(|n| !texts.iter().any(|t| names_call(t, n)))
        .collect();
    assert!(
        missing.is_empty(),
        "cadai-modeling never names: {missing:?}"
    );
}

/// Hole keywords the card must name. Provenance: the task criteria; each must be a
/// parameter in `cad spec hole` (checked below).
const HOLE_KEYWORDS: &[&str] = &[
    "depth=",
    "cbore_diameter=",
    "cbore_depth=",
    "csk_diameter=",
    "csk_angle=",
];

/// The one SKILL.md line that names `hole(` with every keyword of `HOLE_KEYWORDS`.
fn hole_keyword_line(skill: &str) -> Option<String> {
    skill
        .lines()
        .find(|l| names_call(l, "hole") && HOLE_KEYWORDS.iter().all(|k| l.contains(k)))
        .map(str::to_string)
}

/// T186: one card line names `hole(` with its depth, counterbore and countersink keywords.
#[test]
fn modeling_card_names_hole_keywords() {
    let skill = modeling_file("SKILL.md");
    assert!(
        hole_keyword_line(&skill).is_some(),
        "no SKILL.md line holds `hole(` and all of {HOLE_KEYWORDS:?}"
    );
}

/// T186: every `name=` keyword on the hole line is a parameter in `cad spec hole`.
#[test]
fn hole_line_keywords_are_spec_parameters() {
    let skill = modeling_file("SKILL.md");
    let line = hole_keyword_line(&skill).expect("the hole keyword line");
    let out = cad(&["spec", "hole"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let spec = text(&out.stdout);
    let signature = spec
        .lines()
        .skip_while(|l| !l.trim_start().starts_with("hole("))
        .take_while(|l| !l.contains("[drill]"))
        .chain(spec.lines().filter(|l| l.contains("[drill]")))
        .collect::<Vec<_>>()
        .join(" ");
    let words: Vec<&str> = signature
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    let mut names = Vec::new();
    for (i, _) in line.match_indices('=') {
        let name: String = line[..i]
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if !name.is_empty() {
            names.push(name);
        }
    }
    assert!(!names.is_empty(), "no keywords on: {line}");
    for n in &names {
        assert!(
            words.contains(&n.as_str()),
            "`{n}=` is not a parameter of `hole(` in `cad spec hole`:\n{signature}"
        );
    }
}

/// T186: the language card block evaluates to a valid solid and shows a counterbored
/// `hole(`. The card block is the only runnable `hole(` example in SKILL.md.
#[test]
fn card_hole_example_is_a_valid_solid() {
    let skill = modeling_file("SKILL.md");
    let start = skill.find("```\n").expect("a code block") + 4;
    let block = &skill[start..start + skill[start..].find("```").expect("block end")];
    assert!(
        block
            .lines()
            .any(|l| names_call(l, "hole") && l.contains("cbore_diameter=")),
        "the card block has no counterbored `hole(`:\n{block}"
    );
    let dir = std::env::temp_dir().join(format!("cadai-skills-card-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("card.cad");
    std::fs::write(&file, block).unwrap();
    let out = cad(&["eval", file.to_str().unwrap()]);
    let stdout = text(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("valid, 1 solid"),
        "card block does not give a valid solid:\n{stdout}{}",
        text(&out.stderr)
    );
}

/// The phrase on the loop's `cad spec` line that rules out a lookup before the first model.
/// Provenance: the wording chosen for T294.
const NO_LOOKUP_FIRST: &str = "No `cad spec` before the first eval";

/// T294: the loop line that names `cad spec` tells the agent to write and eval the first
/// model from the card with no lookup, because a wrong argument's error prints the usage.
#[test]
fn modeling_loop_writes_the_first_model_without_a_spec_lookup() {
    let modeling = modeling_file("SKILL.md");
    let section = loop_section(&modeling);
    let lines: Vec<&str> = section.lines().filter(|l| l.contains("cad spec")).collect();
    assert_eq!(lines.len(), 1, "one loop line names `cad spec`:\n{section}");
    let line = lines[0];
    assert!(line.contains(NO_LOOKUP_FIRST), "{line}");
    assert!(line.contains("card"), "{line}");
    assert!(line.contains("Usage") || line.contains("usage"), "{line}");
}

/// The `## Language card` section of the modeling skill: from its heading to the next `## `.
fn card_section(text: &str) -> String {
    let start = text
        .find("\n## Language card\n")
        .expect("a `## Language card` section");
    let rest = &text[start + 1..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
    rest[..end].to_string()
}

/// Every `name(` call on `text`: an identifier right before `(`, with no identifier
/// character before it.
fn called_names(text: &str) -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    for (i, _) in text.match_indices('(') {
        let name: String = text[..i]
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if name
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
            && names_call(text, &name)
        {
            names.insert(name);
        }
    }
    names.into_iter().collect()
}

/// Per card function: a program that builds its required arguments and passes the unknown
/// keyword `zz_unknown=1` to that call. Written by hand (T294).
const UNKNOWN_KEYWORD_PROGRAMS: &[(&str, &str)] = &[
    (
        "arc",
        "result = extrude(polyline([[0, 0], [10, 0], arc([15, 5], [10, 10], zz_unknown=1), [0, 10]]), 5)",
    ),
    ("box", "result = box(10, 10, 10, zz_unknown=1)"),
    (
        "chamfer",
        "result = box(10, 10, 10).edges(\"|Z\").chamfer(1, zz_unknown=1)",
    ),
    ("circle", "result = extrude(circle(5, zz_unknown=1), 5)"),
    ("cone", "result = cone(5, 2, 10, zz_unknown=1)"),
    ("cylinder", "result = cylinder(5, 10, zz_unknown=1)"),
    (
        "draft",
        "result = box(10, 10, 10).faces(\"#Z\").draft(5, XY, zz_unknown=1)",
    ),
    (
        "edges",
        "result = box(10, 10, 10).edges(\"|Z\", zz_unknown=1).fillet(1)",
    ),
    ("ellipse", "result = extrude(ellipse(10, 5, zz_unknown=1), 5)"),
    (
        "face",
        "b = box(10, 10, 10)\nresult = b.pad(circle(2, at=[5, 5], plane=b.face(\">Z\", zz_unknown=1)), 3)",
    ),
    (
        "faces",
        "result = box(10, 10, 10).faces(\">Z\", zz_unknown=1).shell(1)",
    ),
    (
        "fillet",
        "result = box(10, 10, 10).edges(\"|Z\").fillet(1, zz_unknown=1)",
    ),
    (
        "fillet2d",
        "result = extrude(fillet2d(rect(10, 10), 1, zz_unknown=1), 5)",
    ),
    (
        "full_round",
        "result = box(40, 10, 10).faces(\"|Y\").full_round(zz_unknown=1)",
    ),
    (
        "group",
        "result = box(30, 10, 10) - group([cylinder(1, 10), cylinder(1, 10).move(10, 5, 0)], zz_unknown=1)",
    ),
    (
        "hole",
        "b = box(20, 20, 10)\nresult = b.hole(b.face(\">Z\"), at=[10, 10, 10], diameter=4, through=true, zz_unknown=1)",
    ),
    (
        "hull",
        "result = extrude(hull([circle(10), circle(5, at=[30, 0])], zz_unknown=1), 5)",
    ),
    (
        "loft",
        "result = loft([rect(10, 10), circle(3, plane=XY.offset(10))], zz_unknown=1)",
    ),
    (
        "loft_add",
        "result = loft_add(box(20, 20, 5).move(-10, -10, -5), [rect(10, 10), circle(3, plane=XY.offset(10))], zz_unknown=1)",
    ),
    (
        "loft_cut",
        "result = loft_cut(box(20, 20, 20).move(-10, -10, 0), [rect(10, 10, plane=XY.offset(5)), circle(3, plane=XY.offset(15))], zz_unknown=1)",
    ),
    ("mirror", "result = box(10, 10, 10).mirror(YZ, zz_unknown=1)"),
    ("move", "result = box(10, 10, 10).move(1, 2, 3, zz_unknown=1)"),
    (
        "offset",
        "result = extrude(rect(10, 10, plane=XY.offset(5, zz_unknown=1)), 5)",
    ),
    (
        "offset2d",
        "result = extrude(offset2d(rect(10, 10), 1, zz_unknown=1), 5)",
    ),
    (
        "outline",
        "result = extrude(outline(box(10, 10, 10).face(\">Z\"), zz_unknown=1), 5)",
    ),
    (
        "pad",
        "result = box(10, 10, 10).pad(circle(2, at=[5, 5], plane=XY.offset(10)), 3, zz_unknown=1)",
    ),
    (
        "path3d",
        "result = sweep(circle(2), path3d([[0, 0, 0], [0, 0, 10], [10, 0, 10]], zz_unknown=1))",
    ),
    (
        "pattern_circular",
        "result = cylinder(1, 5).move(10, 0, 0).pattern_circular(6, zz_unknown=1)",
    ),
    (
        "pattern_linear",
        "result = cylinder(1, 5).pattern_linear(X, 3, 10, zz_unknown=1)",
    ),
    (
        "plane",
        "result = extrude(rect(10, 10, plane=plane(origin=[0, 0, 5], normal=[0, 0, 1], zz_unknown=1)), 5)",
    ),
    (
        "polyline",
        "result = extrude(polyline([[0, 0], [10, 0], [0, 10]], zz_unknown=1), 5)",
    ),
    (
        "radius_arc",
        "result = extrude(polyline([[0, 0], [30, 0], radius_arc([30, 20], 10, zz_unknown=1), [0, 20]]), 5)",
    ),
    ("rect", "result = extrude(rect(10, 10, zz_unknown=1), 5)"),
    (
        "regular_polygon",
        "result = extrude(regular_polygon(10, 6, zz_unknown=1), 5)",
    ),
    (
        "rib",
        "result = box(100, 10, 10).rib([[0, 30], [100, 20]], 3, plane=XZ, direction=[0, -1], zz_unknown=1)",
    ),
    (
        "rotate",
        "result = box(10, 10, 10).rotate(45, axis=Z, zz_unknown=1)",
    ),
    (
        "shell",
        "result = box(10, 10, 10).faces(\">Z\").shell(1, zz_unknown=1)",
    ),
    ("slot", "result = extrude(slot(20, 5, zz_unknown=1), 5)"),
    (
        "slot_center",
        "result = extrude(slot_center(20, 5, zz_unknown=1), 5)",
    ),
    ("sphere", "result = sphere(5, zz_unknown=1)"),
    (
        "spline",
        "result = extrude(polyline([[0, 0], [10, 0], spline([[5, 5], [0, 10]], zz_unknown=1)]), 5)",
    ),
    (
        "sweep",
        "result = sweep(circle(2), path3d([[0, 0, 0], [0, 0, 10]]), zz_unknown=1)",
    ),
    (
        "sweep_add",
        "result = sweep_add(box(10, 10, 2).move(-5, -5, -2), circle(2), path3d([[0, 0, 0], [0, 0, 10]]), zz_unknown=1)",
    ),
    (
        "sweep_cut",
        "result = sweep_cut(box(10, 10, 10).move(-5, -5, 0), circle(2), path3d([[0, 0, 0], [0, 0, 10]]), zz_unknown=1)",
    ),
    (
        "tangent_arc",
        "result = extrude(polyline([[0, 0], [10, 0], tangent_arc([15, 5], zz_unknown=1), [0, 10]]), 5)",
    ),
    (
        "thread",
        "result = cylinder(3, 10).thread(\"M6\", 10, zz_unknown=1)",
    ),
    (
        "threaded_rod",
        "result = threaded_rod(\"M6\", 20, zz_unknown=1)",
    ),
];

/// Names called on the card that are not built-in functions, with the reason. Each must be
/// an unknown function to `cad eval`.
const CARD_NAMES_NOT_BUILTIN: &[(&str, &str)] = &[(
    "f",
    "placeholder in `a.f(x)` = `f(a, x)`, the method-call notation",
)];

/// T294: the loop's claim holds. Every built-in function called on the language card,
/// given the unknown keyword `zz_unknown=1`, fails with an error that prints its usage.
#[test]
fn every_card_function_prints_its_usage_on_an_unknown_keyword() {
    let card = card_section(&modeling_file("SKILL.md"));
    let names = called_names(&card);
    assert!(names.len() > 20, "too few card calls found: {names:?}");
    let dir = std::env::temp_dir().join(format!("cadai-skills-usage-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut failures = Vec::new();
    for name in &names {
        let file = dir.join(format!("{name}.cad"));
        if let Some((_, reason)) = CARD_NAMES_NOT_BUILTIN.iter().find(|(n, _)| n == name) {
            std::fs::write(&file, format!("result = box(1, 1, 1).{name}(2)\n")).unwrap();
            let out = cad(&["eval", file.to_str().unwrap()]);
            let err = text(&out.stderr);
            if !err.contains(&format!("unknown function `{name}`")) {
                failures.push(format!(
                    "`{name}` is excluded ({reason}) but is known:\n{err}"
                ));
            }
            continue;
        }
        let Some((_, program)) = UNKNOWN_KEYWORD_PROGRAMS.iter().find(|(n, _)| n == name) else {
            failures.push(format!("card function `{name}` has no program in the test"));
            continue;
        };
        std::fs::write(&file, format!("{program}\n")).unwrap();
        let out = cad(&["eval", file.to_str().unwrap()]);
        let err = text(&out.stderr);
        let usage = err.find("Usage:").map(|i| &err[i..]);
        if out.status.success()
            || !err.contains(&format!("`{name}` has no argument `zz_unknown`"))
            || !usage.is_some_and(|u| u.contains(&format!("{name}(")))
        {
            failures.push(format!(
                "`{name}`: no usage on an unknown keyword:\n{program}\n{err}{}",
                text(&out.stdout)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
