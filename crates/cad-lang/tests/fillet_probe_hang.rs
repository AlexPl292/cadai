//! T191 acceptance checks: a fillet that fails fast is reported as its own failure, not as
//! a timeout, when a diagnosis probe (a trial fillet after the user's attempt failed)
//! hangs in the kernel.
//!
//! The reproducer is the round edges made by two earlier fillets (bench run 2026-12-22-0018,
//! ModelMania 2007). Its own fillet fails at once: build123d raises after 0.005 s on
//! cadai's STEP export of `s2` (issue #191). A diagnosis probe on it hangs in OCCT.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use cad_kernel::deadline::Scope;
use cad_kernel::{testing, OcctKernel};
use cad_lang::{eval, LangError};

/// Margin over the window for the error.
const MARGIN: Duration = Duration::from_secs(3);

/// Evaluates `src` on a new thread under a window of `limit`, with a hang injected into the
/// `nth` call of `op` (if any). Returns the error and how long the eval ran.
fn failed(
    src: &str,
    limit: Duration,
    hang: Option<(&'static str, usize)>,
) -> (LangError, Duration) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // The probe call limit stops the reproducer's real kernel hang: keep it under the
        // gate's switch.
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(limit);
        if let Some((op, nth)) = hang {
            testing::inject_hang_at(op, nth);
        }
        let t = Instant::now();
        let out = eval(&OcctKernel, &owned).map(|_| ());
        let _ = tx.send((out, t.elapsed()));
    });
    let (out, took) = rx
        .recv_timeout(limit + MARGIN + Duration::from_secs(5))
        .unwrap_or_else(|_| panic!("{src:?} did not return"));
    match out {
        Ok(()) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(took < limit + MARGIN, "took {took:?}: {e}");
            (e, took)
        }
    }
}

const REPRODUCER: &str = "\
cx = 149.15385094554745
cy = -72.55449276980534
r = 4575/130
side = polyline([[0,-45],[80,-45],[80,40],arc([80+r-r*0.8,40+r*0.6],[118.003194888179,75.079872204473]),arc([145,100],[115.835164150636,124.650641824258]),arc([cx-96,cy+sqrt(40000-96*96)],[16.948716351484,77.518164256602]),arc([2,54],[0,40]),[0,-45]])
blank = extrude(side,100,symmetric=true)
h = sqrt(4500)
end = polyline([[140,-10],[h,-10],arc([h-30,-20],[h*4/9,-60*4/9]),arc([-40,0],[h*4/9,60*4/9]),arc([h-30,20],[h,10]),[140,10],[140,-10]],plane=YZ)
upper = cylinder(25,50).move(120,100,-25)
padBase = box(200,220,20).move(-10,0,-10) + upper.edges().fillet(4)
blended = padBase.edges(radius=25,min_z=-11,max_z=11).fillet(4)
raw = blank & (extrude(end,150) + blended)
bulk = raw - cylinder(15,60).move(120,100,-30)
s2 = bulk.edges(radius=200).fillet(4).edges(radius=r).fillet(4)
result = s2.fillet(s2.edges(radius=4), 4)
";

#[test]
fn the_reproducer_reports_the_fillet_failure_not_a_timeout() {
    let (e, _) = failed(REPRODUCER, Duration::from_secs(10), None);
    // `fillet` of line 14 is at col 13 (awk index).
    assert_eq!((e.line, e.col), (14, 13), "position: {e}");
    assert_not_deadline(&e);
}

/// Not the deadline message. A plain kernel failure may say "BRepFilletAPI_MakeFillet did
/// not finish" (OCCT's `IsDone()` is false); the deadline message starts with "the kernel did
/// not finish" and names the time limit.
fn assert_not_deadline(e: &LangError) {
    assert!(!e.message.contains("the kernel did not finish"), "{e}");
    assert!(!e.message.contains("time limit"), "{e}");
}

/// A box whose four vertical edges cannot take a fillet of 6 (the faces are 10 wide). The
/// fillet fails at once, and its diagnosis tries the fillet again on single edges.
const TOO_BIG: &str = "a = box(10, 10, 10)\n\
                       r = a.fillet(a.edges(\"|Z\"), 6)\n";

#[test]
fn a_hanging_diagnosis_probe_gives_the_fillet_failure() {
    let limit = Duration::from_secs(2);
    // Call 1 is the user's fillet, call 2 the first probe.
    let (e, took) = failed(TOO_BIG, limit, Some(("fillet", 2)));
    // The probe hung (else this tests nothing): the eval used up the window.
    assert!(
        took >= limit - Duration::from_millis(100),
        "no hang: {took:?}: {e}"
    );
    // `fillet` of line 2 is at col 7 (awk index).
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert_not_deadline(&e);
}

/// Review check: the error after a stopped diagnosis names the failed fillet and says the
/// search for the cause stopped; its hint does not point at advice the message lacks.
#[test]
fn a_stopped_diagnosis_says_so_and_its_hint_stands_alone() {
    let (e, _) = failed(TOO_BIG, Duration::from_secs(2), Some(("fillet", 2)));
    assert!(e.message.contains("`fillet` in `"), "{e}");
    assert!(e.message.contains("failed on"), "{e}");
    assert!(
        e.message.contains("stopped its search for the cause"),
        "{e}"
    );
    assert!(!e.hint.contains("as the message says"), "hint: {}", e.hint);
}

#[test]
fn a_hang_in_the_users_own_fillet_is_still_a_deadline_error() {
    let limit = Duration::from_secs(1);
    let (e, _) = failed(TOO_BIG, limit, Some(("fillet", 1)));
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert!(e.message.contains("the kernel did not finish"), "{e}");
}
