//! T110 review check: the way out in a draft deadline error uses the draft's own angle, not
//! a fixed example.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::OcctKernel;
use cad_lang::eval;

#[test]
fn deadline_way_out_uses_the_draft_angle() {
    let src = "tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)\n\
               result = tool.draft(tool.faces(type=\"cylinder\"), 3.1, XY)\n";
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // The draft's own limit stops the kernel loop: keep it under the gate's switch.
        cad_kernel::testing::set_limits_lifted(Some(false));
        let _ = tx.send(eval(&OcctKernel, src).err().map(|e| e.message));
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(Some(m)) if m.contains("did not finish") => {
            assert!(
                m.contains("tan(3.1)"),
                "the way out uses the angle 3.1: {m}"
            );
            assert!(!m.contains("tan(3)"), "no fixed example angle: {m}");
        }
        Ok(_) => {}
        Err(_) => panic!("the draft did not return in {HANG_GUARD:?}"),
    }
}
