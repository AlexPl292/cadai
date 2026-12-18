//! T112 review check: a round face that `draft` adds as a tangent neighbour of a selected
//! wall (a corner fillet) gets the same diagnosis as a selected round face when the neutral
//! plane is not perpendicular to the pull. No expected values (error text only).

use cad_kernel::OcctKernel;
use cad_lang::eval;

#[test]
fn rounded_corner_next_to_a_wall_drafted_about_an_inclined_plane_is_named() {
    let src = "b0 = box(40, 60, 60).move(-20, -60, 0)\n\
               blank = b0.edges(\"|Z\").fillet(5)\n\
               result = blank.faces(\"#Z\").draft(15, plane(origin=[0, 0, 20], \
               normal=[0, sin(20), cos(20)]), pull=Z)\n";
    if let Err(e) = eval(&OcctKernel, src) {
        let text = e.to_string().to_lowercase();
        for w in ["cylindrical", "circle", "next to"] {
            assert!(text.contains(w), "error {text:?} does not mention {w:?}");
        }
        assert!(
            !text.contains("cannot be extended to meet it"),
            "error {text:?} still blames the extension of a selected face"
        );
    }
}
