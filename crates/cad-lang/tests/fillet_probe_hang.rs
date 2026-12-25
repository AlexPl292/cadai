//! T191 acceptance checks: a fillet that fails fast is reported as its own failure, not as
//! a timeout, when a diagnosis probe (a trial fillet after the user's attempt failed)
//! hangs in the kernel.
//!
//! The reproducer is the round edges made by two earlier fillets (bench run 2026-12-22-0018,
//! ModelMania 2007). Its own fillet fails at once: build123d raises after 0.005 s on
//! cadai's STEP export of `s2` (issue #191). A diagnosis probe on it hangs in OCCT.

use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{self, long_calls, HANG_GUARD};
use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

/// Evaluates `src` on a new thread under a window that outlasts the hang guard. With
/// `hang_in: Some(n)`, fillet call `n` hangs and the window ends as it starts, so the window
/// runs out in that call on an idle and on a loaded machine. Returns the error and the
/// number of fillet calls that ran.
fn failed(src: &str, hang_in: Option<usize>) -> (LangError, u64) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // The probe call limit stops the reproducer's real kernel hang: keep it under the
        // gate's switch.
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(2 * HANG_GUARD);
        if let Some(nth) = hang_in {
            testing::inject_window_end_at("fillet", nth);
        }
        let out = eval(&OcctKernel, &owned).map(|_| ());
        let _ = tx.send((out, long_calls("fillet")));
    });
    let (out, fillets) = rx
        .recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not return"));
    match out {
        Ok(()) => panic!("expected an error for {src:?}"),
        Err(e) => (e, fillets),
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
    let (e, _) = failed(REPRODUCER, None);
    // The 14 selected R4 arcs are 2 seams and 12 junctions between rounds of one tangent
    // edge chain (their faces' normals agree within 1e-10°): no edge has a corner. The edge
    // argument of line 14 is at col 20 (awk index).
    assert_eq!((e.line, e.col), (14, 20), "position: {e}");
    assert!(e.message.contains("no edge with a corner"), "{e}");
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
    // Call 1 is the user's fillet, call 2 the first probe.
    let (e, fillets) = failed(TOO_BIG, Some(2));
    // The probe ran (else this tests nothing) and hung, and it was the last fillet.
    assert_eq!(fillets, 2, "fillet calls that ran: {e}");
    // `fillet` of line 2 is at col 7 (awk index).
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert_not_deadline(&e);
}

/// Review check: the error after a stopped diagnosis names the failed fillet and says the
/// search for the cause stopped; its hint does not point at advice the message lacks.
#[test]
fn a_stopped_diagnosis_says_so_and_its_hint_stands_alone() {
    let (e, _) = failed(TOO_BIG, Some(2));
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
    let (e, _) = failed(TOO_BIG, Some(1));
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert!(e.message.contains("the kernel did not finish"), "{e}");
}
