//! T206 acceptance checks: the switch `CADAI_LIFT_TIME_LIMITS=1` lifts the time limits, and
//! the gate sets it. One test in this binary: it sets the env var before the first kernel
//! call reads it.

use cad_kernel::deadline::limits_lifted;

#[test]
fn the_env_var_lifts_the_limits_and_the_gate_sets_it() {
    std::env::set_var("CADAI_LIFT_TIME_LIMITS", "1");
    assert!(limits_lifted());
    let gate = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/gate.sh"
    ))
    .expect("read scripts/gate.sh");
    assert!(
        gate.lines()
            .any(|l| l.trim() == "export CADAI_LIFT_TIME_LIMITS=1"),
        "scripts/gate.sh must export CADAI_LIFT_TIME_LIMITS=1"
    );
}
