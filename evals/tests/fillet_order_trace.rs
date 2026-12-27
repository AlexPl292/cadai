//! T285: the errors of the fillet order loop (issue #285, the reduced ModelMania 2016 P2 slot
//! rim; programs A, B and C as in `crates/cad-lang/tests/fillet_order_loop.rs`) keep their
//! trace causes: A `fillet/fail-together`, B and C `fillet/contact-at-earlier-round`.

use std::sync::mpsc;

use cad_evals::trace::cad_diagnostics;
use cad_kernel::testing::{set_limits_lifted, HANG_GUARD};
use cad_kernel::OcctKernel;

const PART: &str = "\
belt = hull([circle(20), circle(14, at=[0, 44])], plane=XZ)
body = revolve(belt & rect(40, 120, at=[20, 20], plane=XZ))
cyl = cylinder(20, 20).rotate(90, axis=X).move(0, 26, 44)
cutters = group([cyl, cyl.mirror(XZ)])
tabbed = body - cutters
slot = box(15, 60, 30).move(-7.5, -30, -30) + (sphere(22).rotate(90, axis=Y) & box(15, 60, 60, center=true))
cut = tabbed - slot
rim = cut.edges(created_by=slot) & cut.edges(created_by=body)
";

/// The `cad eval` output line of the error of `src` (lifted time limits).
fn error_line(src: String) -> String {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let out = cad_lang::eval(&OcctKernel, &src).map(|_| ());
        let _ = tx.send(out);
    });
    let e = rx
        .recv_timeout(HANG_GUARD)
        .expect("the eval did not finish")
        .expect_err("the program fails");
    format!("cad: m.cad: {e}")
}

fn cause(line: &str) -> Option<String> {
    let d = cad_diagnostics(line);
    assert_eq!(d.len(), 1, "{line}");
    assert_eq!(d[0].op, "fillet", "{line}");
    d[0].cause.clone()
}

#[test]
fn the_order_loop_errors_keep_their_causes() {
    let a = error_line(format!("{PART}result = cut.fillet(rim, 2)\n"));
    assert_eq!(cause(&a).as_deref(), Some("fail-together"), "{a}");
    let b = error_line(format!(
        "{PART}walls = cut.fillet(rim - cut.edges(created_by=slot, type=\"circle\", radius=18.5634), 2)\n\
         result = walls.fillet(walls.edges(created_by=slot, type=\"circle\", radius=18.5634), 2)\n"
    ));
    assert_eq!(
        cause(&b).as_deref(),
        Some("contact-at-earlier-round"),
        "{b}"
    );
    let c = error_line(format!(
        "{PART}circ = cut.fillet(cut.edges(created_by=slot, type=\"circle\", radius=18.5634), 2)\n\
         result = circ.fillet(circ.edges(created_by=slot) & circ.edges(created_by=body), 2)\n"
    ));
    assert_eq!(
        cause(&c).as_deref(),
        Some("contact-at-earlier-round"),
        "{c}"
    );
}
