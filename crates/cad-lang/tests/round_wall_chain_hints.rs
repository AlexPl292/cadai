//! T082 acceptance checks: a `"#Z"` step that drops a round wall along Z earlier in a filter
//! chain gets the `type="cylinder"` hint when a later filter empties the selection.
//! No expected geometric values: the checks assert error text only.

use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn round_wall_dropped_earlier_in_the_chain_names_the_type_filter() {
    let e = err("plate = box(40, 20, 5)\n\
                 boss = translate(cylinder(6, 20), 30, 10, 0)\n\
                 part = plate + boss\n\
                 result = part.faces(\"#Z\", created_by=boss)\n");
    assert!(e.hint.contains("type=\"cylinder\""), "{e}");
}

#[test]
fn chain_without_dropped_round_walls_keeps_its_hint() {
    let e = err("b = box(10, 10, 10)\nresult = b.faces(\"#Z\", min_z=50)\n");
    assert!(!e.hint.contains("type=\"cylinder\""), "{e}");
}
