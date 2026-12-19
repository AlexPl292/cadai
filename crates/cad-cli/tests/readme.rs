//! T136: the root README.
//!
//! Provenance of expected values: the acceptance criteria of T136 (structure, text rules,
//! benchmark numbers only from `bench/results/advantage.json` or a cited file, code blocks that
//! evaluate, links that exist). Command names come from `cad help`, not from this file.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn readme() -> String {
    std::fs::read_to_string(root().join("README.md")).expect("README.md at the repo root")
}

/// One line of the README with its context.
struct Line<'a> {
    text: &'a str,
    /// Info string of the fenced block the line is in (`Some("")` for a bare fence).
    fence: Option<&'a str>,
    /// Text of the last H2 heading above the line.
    h2: &'a str,
}

/// Every line outside the fence markers themselves.
fn lines(src: &str) -> Vec<Line<'_>> {
    let mut out = Vec::new();
    let mut fence: Option<&str> = None;
    let mut h2 = "";
    for text in src.lines() {
        if let Some(info) = text.trim_start().strip_prefix("```") {
            fence = match fence {
                Some(_) => None,
                None => Some(info.trim()),
            };
            continue;
        }
        if fence.is_none() {
            if let Some(h) = text.strip_prefix("## ") {
                h2 = h.trim();
            }
        }
        out.push(Line { text, fence, h2 });
    }
    out
}

/// Fenced blocks as `(info string, content)`.
fn blocks(src: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cur: Option<(String, String)> = None;
    for text in src.lines() {
        if let Some(info) = text.trim_start().strip_prefix("```") {
            match cur.take() {
                Some(b) => out.push(b),
                None => cur = Some((info.trim().to_string(), String::new())),
            }
            continue;
        }
        if let Some((_, body)) = cur.as_mut() {
            body.push_str(text);
            body.push('\n');
        }
    }
    out
}

fn headings(src: &str, level: &str) -> Vec<String> {
    lines(src)
        .iter()
        .filter(|l| l.fence.is_none())
        .filter_map(|l| l.text.strip_prefix(level))
        .map(|h| h.trim().to_string())
        .collect()
}

/// Markdown link targets `](target)` in prose (images included).
fn link_targets(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("](") {
        let after = &rest[i + 2..];
        match after.find(')') {
            Some(j) => {
                out.push(after[..j].to_string());
                rest = &after[j + 1..];
            }
            None => break,
        }
    }
    out
}

/// `text` without the targets of markdown links (a file name is not a claim).
fn without_link_targets(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("](") {
        out.push_str(&rest[..i + 1]);
        let after = &rest[i + 2..];
        match after.find(')') {
            Some(j) => rest = &after[j + 1..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

fn is_relative(target: &str) -> bool {
    !(target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with('#')
        || target.starts_with("mailto:"))
}

/// Numbers in `text` as written: digit runs with an optional decimal part.
fn numbers(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            out.push(chars[start..i].iter().collect());
        } else {
            i += 1;
        }
    }
    out
}

/// A README number has a source if the source holds the same integer, or a number that
/// rounds to it at the README's number of decimals.
fn has_source(n: &str, source: &[String]) -> bool {
    match n.split_once('.') {
        None => source.iter().any(|s| s == n),
        Some((_, frac)) => {
            let want: f64 = n.parse().unwrap();
            let d = frac.len();
            source.iter().any(|s| {
                s.parse::<f64>()
                    .map(|v| format!("{v:.d$}") == format!("{want:.d$}"))
                    .unwrap_or(false)
            })
        }
    }
}

fn is_benchmark_section(h2: &str) -> bool {
    let h = h2.to_lowercase();
    h.contains("compar") || h.contains("benchmark")
}

#[test]
fn opens_with_a_one_line_answer() {
    let src = readme();
    let mut it = src.lines().filter(|l| !l.trim().is_empty());
    let h1 = it.next().unwrap_or_default();
    assert!(
        h1.starts_with("# ") && h1.contains("cadai"),
        "first line: {h1}"
    );
    let answer = it.next().unwrap_or_default().to_lowercase();
    for word in ["cad", "llm", "rust", "b-rep"] {
        assert!(
            answer.contains(word),
            "the answer line lacks `{word}`: {answer}"
        );
    }
    assert!(
        answer.contains("occt") || answer.contains("opencascade"),
        "the answer line does not name the kernel: {answer}"
    );
}

#[test]
fn sections_in_order() {
    let h2: Vec<String> = headings(&readme(), "## ")
        .iter()
        .map(|h| h.to_lowercase())
        .collect();
    let want = [
        "quick start",
        "how it works",
        "compar",
        "benchmark",
        "faq",
        "status",
        "license",
    ];
    let mut at = 0;
    for w in want {
        match h2[at..].iter().position(|h| h.contains(w)) {
            Some(i) => at += i + 1,
            None => panic!("no H2 with `{w}` after the earlier sections; H2s: {h2:?}"),
        }
    }
}

#[test]
fn faq_questions_are_h3() {
    let src = readme();
    let faq: Vec<String> = lines(&src)
        .iter()
        .filter(|l| l.fence.is_none() && l.h2.to_lowercase().contains("faq"))
        .filter_map(|l| l.text.strip_prefix("### "))
        .map(|h| h.to_lowercase())
        .collect();
    for topic in [
        &["python"][..],
        &["occt", "opencascade"],
        &["license"],
        &["status"],
    ] {
        assert!(
            faq.iter()
                .any(|q| topic.iter().any(|t| q.contains(t)) && q.ends_with('?')),
            "no FAQ question (H3 ending in `?`) about {topic:?}; FAQ H3s: {faq:?}"
        );
    }
}

#[test]
fn example_image_comes_from_the_example_model() {
    let src = readme();
    let first_h2 = src.find("\n## ").expect("an H2");
    let head = &src[..first_h2];
    let img = head.find("![").expect("an image before the first H2");
    let alt_end = head[img..].find("](").expect("image link") + img;
    let alt = &head[img + 2..alt_end];
    assert!(alt.trim().len() >= 10, "image alt text too short: `{alt}`");
    let target = &link_targets(&head[img..])[0];
    assert!(
        target.starts_with("docs/img/") && target.ends_with(".png"),
        "{target}"
    );
    let png = std::fs::read(root().join(target)).expect("image file");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "{target} is not a PNG");

    let model = root().join(target.replace(".png", ".cad"));
    let model = std::fs::read_to_string(&model)
        .unwrap_or_else(|e| panic!("{}: {e} (the image source)", model.display()));
    let first_cad = blocks(&src)
        .into_iter()
        .find(|(info, _)| info == "cad")
        .expect("a ```cad block");
    assert_eq!(
        first_cad.1, model,
        "the first ```cad block differs from the model the image was made from"
    );
}

#[test]
fn cad_blocks_evaluate() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cads: Vec<String> = blocks(&readme())
        .into_iter()
        .filter(|(info, _)| info == "cad")
        .map(|(_, b)| b)
        .collect();
    assert!(!cads.is_empty(), "no ```cad block in the README");
    for (i, src) in cads.iter().enumerate() {
        let file = dir.join(format!("block{i}.cad"));
        std::fs::write(&file, src).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_cad"))
            .arg("eval")
            .arg(&file)
            .output()
            .expect("run cad");
        assert!(
            o.status.success(),
            "README ```cad block {i} does not evaluate:\n{src}\n{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
    }
}

/// Review check: the ```text block after the first ```cad block is its real `cad eval` output.
#[test]
fn shown_observation_is_the_real_output() {
    let all = blocks(&readme());
    let at = all
        .iter()
        .position(|(info, _)| info == "cad")
        .expect("a ```cad block");
    let (info, shown) = all
        .get(at + 1)
        .expect("a block after the first ```cad block");
    assert_eq!(
        info, "text",
        "the block after the first ```cad block is not ```text"
    );
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme-observation");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("example.cad");
    std::fs::write(&file, &all[at].1).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("eval")
        .arg(&file)
        .output()
        .expect("run cad");
    assert_eq!(
        shown.trim_end(),
        String::from_utf8_lossy(&o.stdout).trim_end(),
        "the README observation differs from `cad eval` of the example"
    );
}

#[test]
fn shell_commands_exist() {
    let help = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("help")
        .output()
        .expect("run cad");
    let help =
        String::from_utf8_lossy(&help.stdout).to_string() + &String::from_utf8_lossy(&help.stderr);
    let commands: BTreeSet<String> = help
        .lines()
        .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect();
    assert!(
        commands.contains("eval"),
        "cad help lists no commands: {help}"
    );

    let src = readme();
    let mut seen = 0;
    for (info, body) in blocks(&src) {
        if !matches!(info.as_str(), "sh" | "bash" | "shell" | "console") {
            continue;
        }
        for line in body.lines() {
            let line = line.trim().trim_start_matches("$ ");
            for part in line.split("&&") {
                let mut w = part.split_whitespace();
                let first = w.next().unwrap_or_default();
                if first == "cad" || first.ends_with("/cad") {
                    let cmd = w.next().unwrap_or_default();
                    assert!(
                        commands.contains(cmd),
                        "README runs `cad {cmd}`, which `cad help` does not list: {line}"
                    );
                    seen += 1;
                }
            }
        }
    }
    assert!(seen >= 2, "the quick start runs fewer than 2 cad commands");
    for needle in ["claude mcp add", "mcp_servers", "cad skills"] {
        assert!(
            src.contains(needle),
            "the README lacks `{needle}` (MCP / skills setup)"
        );
    }
}

#[test]
fn relative_links_exist() {
    let src = readme();
    let mut n = 0;
    for l in lines(&src).iter().filter(|l| l.fence.is_none()) {
        for t in link_targets(l.text).into_iter().filter(|t| is_relative(t)) {
            n += 1;
            let path = t.split('#').next().unwrap();
            assert!(
                root().join(path).exists(),
                "README links to `{t}`, which does not exist"
            );
        }
    }
    // The image, the vision, the benchmark report and the license at least.
    assert!(
        n >= 4,
        "only {n} relative links; the README cites its sources by link"
    );
}

#[test]
fn benchmark_numbers_have_a_source() {
    let src = readme();
    let prose: Vec<Line> = lines(&src)
        .into_iter()
        .filter(|l| l.fence.is_none() && is_benchmark_section(l.h2))
        .collect();
    assert!(!prose.is_empty(), "no comparison or benchmark section");

    let mut files = vec!["bench/results/advantage.json".to_string()];
    for l in &prose {
        files.extend(link_targets(l.text).into_iter().filter(|t| is_relative(t)));
    }
    let mut source = Vec::new();
    let mut source_text = String::new();
    for f in &files {
        let path = f.split('#').next().unwrap();
        let text = std::fs::read_to_string(root().join(path))
            .unwrap_or_else(|e| panic!("cited file {path}: {e}"));
        source.extend(numbers(&text));
        source_text.push_str(&text);
    }

    let mut missing = Vec::new();
    for l in &prose {
        if l.text.starts_with('#') {
            continue;
        }
        for n in numbers(&without_link_targets(l.text)) {
            if !has_source(&n, &source) {
                missing.push(format!("{n} in `{}`", l.text.trim()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "benchmark numbers without a source in {files:?}:\n{}",
        missing.join("\n")
    );

    let advantage =
        std::fs::read_to_string(root().join("bench/results/advantage.md")).expect("advantage.md");
    let runs = advantage
        .lines()
        .find(|l| l.starts_with("Runs:"))
        .expect("Runs: line");
    let dated = prose.iter().any(|l| {
        l.text
            .split(|c: char| !(c.is_ascii_digit() || c == '-'))
            .any(|w| w.len() == 10 && w.matches('-').count() == 2 && runs.contains(w))
    });
    assert!(
        dated,
        "the benchmark sections give no run date from advantage.md ({runs})"
    );
    assert!(
        source_text.contains("ratio"),
        "advantage.json is not the ratio report"
    );
}

#[test]
fn comparison_table_covers_tools_and_topics() {
    let src = readme();
    let rows: Vec<&str> = lines(&src)
        .into_iter()
        .filter(|l| l.fence.is_none() && l.h2.to_lowercase().contains("compar"))
        .map(|l| l.text)
        .filter(|t| t.trim_start().starts_with('|'))
        .collect();
    let header = rows
        .first()
        .expect("a table in the comparison section")
        .to_lowercase();
    for tool in ["cadai", "build123d", "cadquery", "openscad", "freecad"] {
        assert!(
            header.contains(tool),
            "comparison header lacks {tool}: {header}"
        );
    }
    let firsts: Vec<String> = rows
        .iter()
        .map(|r| {
            r.trim()
                .trim_matches('|')
                .split('|')
                .next()
                .unwrap()
                .to_lowercase()
        })
        .collect();
    for topic in [
        "language",
        "sandbox",
        "kernel",
        "error",
        "token",
        "benchmark",
    ] {
        assert!(
            firsts.iter().any(|f| f.contains(topic)),
            "no comparison row about {topic}; rows: {firsts:?}"
        );
    }
    let h3 = lines(&src)
        .into_iter()
        .filter(|l| l.fence.is_none() && l.h2.to_lowercase().contains("compar"))
        .filter_map(|l| l.text.strip_prefix("### "))
        .any(|h| h.to_lowercase().contains("not better"));
    assert!(
        h3,
        "no honesty block (H3 `... not better ...`) in the comparison section"
    );
}

#[test]
fn text_rules() {
    let src = readme();
    let mut words = 0;
    let mut para: Vec<&str> = Vec::new();
    let mut long = Vec::new();
    let flush = |para: &mut Vec<&str>, long: &mut Vec<String>| {
        let chars: usize = para.iter().map(|l| l.trim().chars().count() + 1).sum();
        if para.len() > 4 || chars > 400 {
            long.push(para.join(" "));
        }
        para.clear();
    };
    for l in lines(&src) {
        let t = l.text.trim();
        let table = t.starts_with('|');
        if l.fence.is_none() && !table {
            words += without_link_targets(t)
                .split_whitespace()
                .filter(|w| w.chars().any(char::is_alphanumeric))
                .count();
        }
        let prose = l.fence.is_none()
            && !t.is_empty()
            && !table
            && !t.starts_with('#')
            && !t.starts_with("- ")
            && !t.starts_with("* ")
            && !t.starts_with("![")
            && !t.chars().next().unwrap().is_ascii_digit();
        if prose {
            para.push(t);
        } else {
            flush(&mut para, &mut long);
        }
    }
    flush(&mut para, &mut long);
    assert!(
        (300..=1000).contains(&words),
        "{words} words without code and tables (want 300-1000)"
    );
    assert!(
        long.is_empty(),
        "paragraphs over 4 lines:\n{}",
        long.join("\n\n")
    );

    let outside: String = lines(&src)
        .iter()
        .filter(|l| l.fence.is_none())
        .map(|l| format!("{}\n", l.text))
        .collect();
    let bold = outside.matches("**").count() / 2;
    assert!((2..=3).contains(&bold), "{bold} bold spans (want 2-3)");
    assert!(
        !outside.contains('—'),
        "em dash in prose (humanizer: dashes as connectors)"
    );

    let heads: Vec<String> = headings(&src, "## ")
        .into_iter()
        .chain(headings(&src, "### "))
        .map(|h| h.to_lowercase())
        .collect();
    let keywords = [
        "ai cad",
        "llm cad",
        "text to cad",
        "cadquery alternative",
        "build123d alternative",
        "opencascade",
    ];
    let found: Vec<&str> = keywords
        .iter()
        .copied()
        .filter(|k| heads.iter().any(|h| h.contains(k)))
        .collect();
    assert!(
        found.len() >= 4,
        "search keywords in H2/H3: {found:?}; want at least 4 of {keywords:?}"
    );
}
