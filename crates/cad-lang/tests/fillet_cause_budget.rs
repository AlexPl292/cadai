//! T280 acceptance checks: the search for the cause groups of a failed fillet (T279) counts
//! its kernel fillet builds (the fillet of the rest, the two-step and chain-by-chain
//! fallbacks, the overlapping-pair probes) and stops at a cap; a probe stop inside a round
//! ends the search as "stopped", never as "no further independent cause".
//!
//! Fixtures: the T279 reproducer (`fillet_cause_groups.rs`: a 3-high step whose R2 rounds
//! overlap, and an overhanging boss whose contours at z = 51 OCCT reports as faulty) and the
//! same part with a peg tangent to a block side (a cause the search does not find). The edge
//! texts are the analytic ones of `fillet_cause_groups.rs`. No expected value comes from
//! cadai: the checks count builds (cadai's count against the kernel's own call count) and
//! read the claim the error makes.

use std::sync::mpsc;

use cad_kernel::testing::{long_calls, set_limits_lifted, HANG_GUARD};
use cad_kernel::OcctKernel;
use cad_lang::{
    eval, fillet_cause_builds, with_cause_search_builds, with_cause_search_stop_at, LangError,
};

const PART: &str = "\
body = box(48, 22, 51).move(-24, -11, 0)
boss = cylinder(13, 16).move(0, 0, 51)
step = box(20, 22, 3).move(4, -11, 0)
p = body + boss - step
";

fn reproducer() -> String {
    format!("{PART}result = p.fillet(p.edges() - p.edges(\">Z\"), 2)\n")
}

fn with_peg() -> String {
    format!(
        "{PART}peg = cylinder(5, 10).move(-14, -6, 51)\nq = p + peg\n\
         result = q.fillet(q.edges() - q.edges(\">Z\"), 2)\n"
    )
}

const PAIR: [&str; 2] = [
    "line (length 22) at (4, 0, 0)",
    "line (length 22) at (4, 0, 3)",
];

const FAULTY: [&str; 4] = [
    "line (length 13.8564) at (0, -11, 51)",
    "line (length 13.8564) at (0, 11, 51)",
    "circle (radius 13) at (0, -12.3262, 51)",
    "circle (radius 13) at (0, 12.3262, 51)",
];

/// The claim that the fillet of the rest works.
const WORKS: &str = "works (cadai ran it; the result is valid)";

/// The claim that the rest fails and has no further cause.
const NO_CAUSE: &str = "found no further independent cause";

/// How a check sets up the search.
#[derive(Clone, Copy)]
enum Setup {
    /// At most this many kernel builds per search.
    Cap(usize),
    /// The probe stops in this build of the search (1 = the first).
    StopAt(usize),
}

/// One evaluation of `src` on a thread with lifted time limits.
struct Run {
    out: Result<(), LangError>,
    /// Kernel fillet builds that cadai counted for the search.
    counted: usize,
    /// Kernel fillet calls of the whole evaluation (the kernel's own count).
    kernel: u64,
}

fn run(src: &str, setup: Setup) -> Run {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let (counted, kernel) = (fillet_cause_builds(), long_calls("fillet"));
        let go = || eval(&OcctKernel, &owned).map(|_| ());
        let out = match setup {
            Setup::Cap(n) => with_cause_search_builds(n, go),
            Setup::StopAt(n) => with_cause_search_stop_at(n, go),
        };
        let _ = tx.send(Run {
            out,
            counted: fillet_cause_builds() - counted,
            kernel: long_calls("fillet") - kernel,
        });
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

fn names_both_causes(e: &LangError) {
    for edge in PAIR.iter().chain(&FAULTY) {
        assert!(e.message.contains(edge), "{edge} not named: {e}");
    }
}

/// The error says the search stopped, and claims neither that the rest works nor that it
/// has no further cause.
fn says_stopped(e: &LangError, what: &str) {
    assert!(e.message.contains("stopped"), "{what}: {e}");
    assert!(!e.message.contains(WORKS), "{what}: {e}");
    assert!(!e.message.contains(NO_CAUSE), "{what}: {e}");
}

/// Caps below the 15 builds that the full search of the reproducer takes: the search finds
/// the second group in its first build, then stops at the cap, in the first build of round
/// 2 or inside its fallbacks. Every kernel fillet of the search is counted: the kernel's
/// calls beyond those of a search with no build (cap 0) equal cadai's count.
#[test]
fn the_search_counts_every_build_and_stops_at_its_cap() {
    let base = run(&reproducer(), Setup::Cap(0));
    assert!(base.out.is_err(), "the fillet fails");
    assert_eq!(base.counted, 0, "cap 0 runs no search build");
    for cap in [1, 4, 8] {
        let r = run(&reproducer(), Setup::Cap(cap));
        let e = r.out.expect_err("the fillet fails");
        assert!(r.counted <= cap, "cap {cap}: {} builds counted", r.counted);
        assert_eq!(
            r.kernel - base.kernel,
            r.counted as u64,
            "cap {cap}: kernel fillet calls beyond the diagnosis vs counted builds"
        );
        names_both_causes(&e);
        says_stopped(&e, &format!("cap {cap}"));
    }
}

/// A probe stop in any build of the first rounds, the fallback trials (two steps, chain by
/// chain) and the pair probes included, ends the search as "stopped".
#[test]
fn a_probe_stop_inside_a_round_says_stopped() {
    for (name, src) in [("reproducer", reproducer()), ("peg", with_peg())] {
        for nth in 2..=9 {
            let r = run(&src, Setup::StopAt(nth));
            let e = r.out.expect_err("the fillet fails");
            assert!(
                r.counted >= nth,
                "{name}, stop at build {nth}: the search ran {} builds",
                r.counted
            );
            names_both_causes(&e);
            says_stopped(&e, &format!("{name}, stop at build {nth}"));
        }
    }
}
