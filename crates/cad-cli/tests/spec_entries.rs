//! T173: `cad spec <function>` prints only that function's entry; several topics in one call.
//!
//! Provenance of expected values: the acceptance criteria of T173. The size budget 1500 chars
//! comes from the criteria (one entry is ~300–900 chars, the `profiles` section 5415). The
//! reference text is the file `grammar/cad.ebnf` (`cad spec` prints it whole).

use std::path::Path;
use std::process::{Command, Output};

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn spec(topics: &[&str]) -> String {
    let mut args = vec!["spec"];
    args.extend_from_slice(topics);
    let o = cad(&args);
    assert!(
        o.status.success(),
        "cad spec {topics:?}: {}",
        text(&o.stderr)
    );
    text(&o.stdout)
}

fn grammar() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../grammar/cad.ebnf"))
        .unwrap()
}

/// Built-in function names, from the hint of an unknown function.
fn functions() -> Vec<String> {
    let dir = std::env::temp_dir().join(format!("cadai-t173-fn-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("m.cad");
    std::fs::write(&f, "result = nosuchfunction(1)\n").unwrap();
    let o = cad(&["eval", f.to_str().unwrap()]);
    let err = text(&o.stderr);
    let list = err
        .split("Known functions: ")
        .nth(1)
        .unwrap_or_else(|| panic!("no function list in {err}"));
    let list = list.trim().trim_end_matches('.');
    let names: Vec<String> = list.split(", ").map(str::to_string).collect();
    assert!(names.len() > 40, "{names:?}");
    names
}

/// Section topics, from the hint of an unknown topic (`one of: `a`, `b`.`).
fn sections() -> Vec<String> {
    let o = cad(&["spec", "nosuchtopic"]);
    let err = text(&o.stderr);
    let list = err
        .split("one of: ")
        .nth(1)
        .unwrap_or_else(|| panic!("no topic list in {err}"));
    list.trim()
        .trim_end_matches('.')
        .split(", ")
        .map(|t| t.trim_matches('`').to_string())
        .filter(|t| t != "grammar")
        .collect()
}

/// Splits `out` into (body, section topic) at its last line `more: cad spec <topic>`.
fn split_more(name: &str, out: &str) -> (String, String) {
    let body = out.trim_end_matches('\n');
    let (body, last) = body
        .rsplit_once('\n')
        .unwrap_or_else(|| panic!("cad spec {name}: one line:\n{out}"));
    let topic = last.strip_prefix("more: cad spec ").unwrap_or_else(|| {
        panic!("cad spec {name}: last line is not `more: cad spec <section>`:\n{out}")
    });
    (format!("{body}\n"), topic.to_string())
}

/// `body` is the section itself, or header lines that start the section followed by one
/// contiguous excerpt of it.
fn is_excerpt(body: &str, section: &str) -> bool {
    if body == section {
        return true;
    }
    let first = match section.split_inclusive('\n').next() {
        Some(l) => l,
        None => return false,
    };
    if !body.starts_with(first) {
        return false;
    }
    let mut head = 0;
    for line in body.split_inclusive('\n') {
        head += line.len();
        let (h, rest) = body.split_at(head);
        if !rest.is_empty() && section.starts_with(h) && section[h.len()..].contains(rest) {
            return true;
        }
        if !section.starts_with(h) {
            return false;
        }
    }
    false
}

#[test]
fn every_function_prints_an_excerpt_of_its_section() {
    let sections = sections();
    for name in functions() {
        let out = spec(&[&name]);
        assert!(
            out.contains(&format!("{name}(")),
            "cad spec {name} lacks `{name}(`:\n{out}"
        );
        // A name that is also a section (`group`, `sweep`) prints the whole section.
        if sections.contains(&name) {
            assert!(!out.contains("more: cad spec"), "cad spec {name}:\n{out}");
            continue;
        }
        let (body, topic) = split_more(&name, &out);
        assert!(
            sections.contains(&topic),
            "cad spec {name}: `more:` names `{topic}`, not a section of {sections:?}"
        );
        let section = spec(&[&topic]);
        assert!(
            is_excerpt(&body, &section),
            "cad spec {name} is not an excerpt of cad spec {topic}:\n{body}"
        );
    }
}

#[test]
fn aliases_print_the_entry_of_their_function() {
    for (alias, word) in [
        ("bspline", "spline("),
        ("cube", "box("),
        ("translate", "move("),
        ("round_corners", "fillet2d("),
    ] {
        let out = spec(&[alias]);
        assert!(out.contains(word), "cad spec {alias} lacks {word}:\n{out}");
        let (body, topic) = split_more(alias, &out);
        assert!(
            is_excerpt(&body, &spec(&[&topic])),
            "cad spec {alias} is not an excerpt of cad spec {topic}:\n{body}"
        );
    }
}

#[test]
fn function_entries_fit_the_budget() {
    let profiles = spec(&["profiles"]);
    for name in ["polyline", "spline", "fillet2d", "hull"] {
        let out = spec(&[name]);
        assert!(
            out.chars().count() <= 1500,
            "cad spec {name} is {} chars, budget 1500 (profiles section {}):\n{out}",
            out.chars().count(),
            profiles.chars().count()
        );
        assert!(
            out.lines()
                .next()
                .unwrap()
                .trim_start()
                .starts_with("Profiles ("),
            "cad spec {name} does not start with the section header:\n{out}"
        );
        assert!(
            out.trim_end().ends_with("more: cad spec profiles"),
            "cad spec {name}:\n{out}"
        );
    }
}

/// A function that shares its entry line with others prints that line.
#[test]
fn shared_entry_lines() {
    for (name, word) in [
        ("edges", "faces(shape"),
        ("difference", "union(a, b)"),
        ("sqrt", "abs(x)"),
        ("edge", "face(...)"),
    ] {
        let out = spec(&[name]);
        assert!(out.contains(word), "cad spec {name} lacks {word}:\n{out}");
        assert!(out.trim().len() > word.len(), "cad spec {name}:\n{out}");
        assert!(
            out.contains("more: cad spec ") && out.chars().count() <= 1500,
            "cad spec {name} is not one entry:\n{out}"
        );
    }
}

/// A section name prints the whole section, as before T173: a contiguous part of the full
/// reference that runs up to the next section header, with no `more:` line.
#[test]
fn section_names_print_the_whole_section() {
    let full = grammar();
    assert_eq!(spec(&[]), full, "bare cad spec is the whole reference");
    for topic in [
        "profiles",
        "selectors",
        "edge-features",
        "numbers",
        "sweep",
        "group",
    ] {
        let out = spec(&[topic]);
        assert!(!out.contains("more: cad spec"), "cad spec {topic}:\n{out}");
        let body = out.trim_end_matches('\n');
        let at = full
            .find(body)
            .unwrap_or_else(|| panic!("cad spec {topic} is not a part of the reference"));
        let after = full[at + body.len()..].trim_start_matches('\n');
        assert!(
            after.starts_with("   ")
                && after[3..].starts_with(|c: char| c.is_ascii_uppercase())
                && body.starts_with("   ")
                && body[3..].starts_with(|c: char| c.is_ascii_uppercase()),
            "cad spec {topic} does not run from one section header to the next:\n{out}"
        );
    }
}

#[test]
fn several_topics_print_each_once_in_order() {
    let polyline = spec(&["polyline"]);
    let sweep = spec(&["sweep"]);
    let fillet = spec(&["fillet"]);
    assert_eq!(
        spec(&["polyline", "sweep", "fillet"]),
        format!("{polyline}\n{sweep}\n{fillet}")
    );
    assert_eq!(
        spec(&["fillet", "polyline"]),
        format!("{fillet}\n{polyline}")
    );
    assert_eq!(spec(&["fillet", "fillet"]), fillet);
    let chamfer = spec(&["chamfer"]);
    assert_eq!(
        spec(&["chamfer", "bevel"]),
        chamfer,
        "an alias of a printed entry"
    );
    let profiles = spec(&["profiles"]);
    assert_eq!(spec(&["profiles", "polyline"]), profiles);
    assert_eq!(spec(&["polyline", "profiles"]), profiles);
    assert_eq!(
        spec(&["sweep", "polyline", "profiles"]),
        format!("{sweep}\n{profiles}")
    );
}

#[test]
fn an_unknown_topic_among_several_prints_nothing_else() {
    let o = cad(&["spec", "polyline", "nosuch", "sweep"]);
    assert!(!o.status.success(), "{}", text(&o.stdout));
    assert!(o.stdout.is_empty(), "stdout: {}", text(&o.stdout));
    let err = text(&o.stderr);
    assert!(err.contains("no reference topic `nosuch`"), "{err}");
    assert!(!err.contains("panicked"), "{err}");
    assert!(!err.contains("usage:"), "{err}");
}

#[test]
fn modeling_skill_says_spec_takes_several_topics() {
    let s = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    let several = s.lines().filter(|l| l.contains("cad spec")).any(|l| {
        l.split("`cad spec ").skip(1).any(|rest| {
            let call = rest.split('`').next().unwrap_or("");
            call.split_whitespace().count() >= 2 && !call.contains('<')
        })
    });
    assert!(
        several,
        "no line of cadai-modeling shows `cad spec a b` with two topics"
    );
}

/// T202: the edge-feature reference says that a mixed concave/convex selection is rounded in
/// two steps, concave first.
#[test]
fn edge_features_say_mixed_selection_runs_concave_first() {
    let out = spec(&["edge-features"]);
    let one_line = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        one_line.contains("rounded concave first, then convex"),
        "{out}"
    );
}

/// T214: the edge-feature reference says that a corner OCCT cannot close gets one edge with a
/// radius 1 % smaller.
#[test]
fn edge_features_say_a_blocked_corner_gets_a_smaller_radius_on_one_edge() {
    let out = spec(&["edge-features"]);
    let one_line = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        one_line.contains("one edge at that corner gets a radius 1% smaller"),
        "{out}"
    );
}

/// T208: the edge-feature reference says that a fillet or chamfer that fails as one call is
/// also tried in two steps, in either order.
#[test]
fn edge_features_say_failed_call_is_tried_in_two_steps() {
    let out = spec(&["edge-features"]);
    let one_line = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        one_line.contains(
            "is also tried in two steps: the convex edges first, or the concave edges first"
        ),
        "{out}"
    );
}

/// T248: the edge-feature reference says that a mixed selection that fails at a tangent
/// contact is retried convex first, then concave.
#[test]
fn edge_features_say_tangent_contact_is_retried_convex_first() {
    let out = spec(&["edge-features"]);
    let one_line = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        one_line.contains(
            "fails at a tangent contact is first retried in two steps: the convex edges \
             first, then the concave edges"
        ),
        "{out}"
    );
}

/// T218: the reference and the modeling skill show the edges of a selected face.
#[test]
fn edges_of_a_face_are_documented() {
    for topic in ["selectors", "edges"] {
        let out = spec(&[topic]);
        assert!(
            out.contains("part.face(\">Z\").edges("),
            "cad spec {topic}:\n{out}"
        );
    }
    let o = cad(&["skills", "show", "cadai-modeling"]);
    let skill = text(&o.stdout);
    assert!(skill.contains(".face(\">Z\").edges("), "{skill}");
}
