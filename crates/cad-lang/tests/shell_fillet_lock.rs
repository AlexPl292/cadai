//! T311 acceptance check: the fillets that a `shell` fallback builds run under the lock of
//! the fillet and chamfer builds. OCCT's fillet code keeps state that is not thread-local,
//! so a fillet on another thread of the process in the middle of the fallback made the
//! T305 shells fail ("BRepOffsetAPI_MakeThickSolid did not finish") when the test threads
//! of `shell_spline_round` interleaved on a loaded machine. The check holds the shell at
//! the first fillet of its fallback (a test hook, no clock) and looks at the lock there.
//!
//! The part and the expected volumes are those of `shell_spline_round.rs` (T305); their
//! provenance is there (build123d, no `offset` on a solid; `oracle/measure.py`, cross-checked
//! with a scipy integral): t = 3 → 23455.36793365331, t = 2 → 16113.263625667605.
//!
//! One test in this binary: the hold is process-wide.

use cad_kernel::{testing, Kernel, OcctKernel};

fn part(thickness: f64) -> String {
    format!(
        "prof = hull([circle(20, at=[-30, 0]), circle(20, at=[30, 0])], radius=40)\n\
         block = extrude(prof, 30)\n\
         dome = cylinder(70, 60).rotate(90, X).move(0, 30, -40)\n\
         outer = block & dome\n\
         rounded = outer.edges(\">Z\").fillet(3)\n\
         result = rounded.shell(rounded.faces(\"<Z\"), {thickness})\n"
    )
}

#[test]
fn shell_fallback_fillets_hold_the_fillet_lock() {
    for (thickness, want) in [(3.0, 23455.36793365331), (2.0, 16113.263625667605)] {
        testing::hold_shell_fillet();
        let src = part(thickness);
        let shell = std::thread::spawn(move || {
            let m = cad_lang::eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{src}\n{e}"));
            assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
            OcctKernel.volume(m.result()).unwrap()
        });
        // Counts no time: the shell either reaches the hold or ends without it.
        while !testing::shell_fillet_held() && !shell.is_finished() {
            std::thread::yield_now();
        }
        let held = testing::shell_fillet_held();
        let locked = testing::edge_feature_locked();
        testing::release_shell_fillet();
        let got = shell.join().expect("the shell thread panicked");
        assert!(held, "t = {thickness}: the shell built no fallback fillet");
        assert!(
            locked,
            "t = {thickness}: a shell fallback builds a fillet without the fillet lock, \
             so a fillet on another thread can change its result"
        );
        assert!(
            (got - want).abs() <= 1e-6 * want,
            "t = {thickness}: got {got}, expected {want}"
        );
    }
}
