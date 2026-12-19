//! T126 acceptance checks: a hint that writes an example statement for a new variable uses
//! a name that no variable uses at the failing statement (`o` if free, else `o2`, `o3`,
//! ...), and uses that same name in all its places.
//!
//! No geometric values: the checks are about hint text only. The models are the
//! reproducers of the hints' own tasks (T087 yoke, T096 web and boss, T124 trimmed yoke,
//! T103 pocket and spherical hub); the substrings of the regression guards are what the
//! base commit gives for those inputs.

use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// T087 reproducer (ModelMania 2018 yoke).
const YOKE: &str = "h = 67\n\
    c = 40\n\
    ro = 24\n\
    ri = 11\n\
    a = 7\n\
    b = 2\n\
    xb = ro - c * tan(a)\n\
    outer = polyline([[-xb, 0], [xb, 0], [ro, c], arc([0, c + ro], [-ro, c]), [-xb, 0]], plane=XZ)\n\
    slot = rect(2 * ri, c + 1, center=true, plane=XZ).move(0, 0, (c - 1) / 2) + circle(ri, at=[0, c], plane=XZ)\n\
    yt = 10 * cos(b)\n\
    zt = 10 - 10 * sin(b)\n\
    ytop = yt + (70 - zt) * tan(b)\n\
    side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)\n\
    arms = extrude(outer, 40, symmetric=true) & side\n\
    hub = arms + cylinder(13, h - c).move(0, 0, c)\n\
    cut = hub - extrude(slot, 40, symmetric=true)\n";

/// The T087 contact case with the earlier fillet named `name`.
fn contact(name: &str) -> LangError {
    err(&format!(
        "{YOKE}{name} = (cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(\"|Z\") - cut.edges(created_by=cut)).fillet(2)\n\
         rest = {name}.edges() - {name}.edges(created_by={name}) - {name}.edges(\">Z\") - ({name}.edges(created_by=cut) & {name}.edges(created_by=hub))\n\
         result = rest.fillet(2)\n"
    ))
}

#[test]
fn contact_hint_after_a_fillet_named_o_uses_o2() {
    let e = contact("o");
    assert!(
        e.message.contains("tangent contact"),
        "names the contact: {e}"
    );
    assert!(!e.hint.contains("`o` on `o`"), "no `o` on `o`: {e}");
    assert!(
        e.hint.contains("`o2 = (<those edges>).fillet(2)`"),
        "the example is named `o2`: {e}"
    );
    assert!(
        e.hint.contains("then `o` on `o2` instead"),
        "the text after the example uses `o2`: {e}"
    );
}

#[test]
fn contact_hint_with_o_free_is_unchanged() {
    let e = contact("cc");
    assert!(
        e.hint.contains("`o = (<those edges>).fillet(2)`")
            && e.hint.contains("then `cc` on `o` instead"),
        "the base text: {e}"
    );
}

#[test]
fn split_hint_with_o_taken_uses_o2() {
    let e = err(&format!(
        "{YOKE}o = 1\n\
         result = (cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(\"|Z\") - cut.edges(created_by=cut)).fillet(2).edges(\"%ELLIPSE\", created_by=arms, min_z=41).fillet(2)\n"
    ));
    assert!(e.hint.contains("Split `result`"), "the split variant: {e}");
    assert!(
        e.hint.contains("`o2 = (<those edges>).fillet(2)`"),
        "the example is named `o2`: {e}"
    );
    assert!(
        e.hint.contains("then the first `fillet` on `o2`"),
        "the text after the example uses `o2`: {e}"
    );
}

#[test]
fn split_hint_when_the_statement_itself_is_o_uses_o2() {
    let e = err(&format!(
        "{YOKE}o = (cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(\"|Z\") - cut.edges(created_by=cut)).fillet(2).edges(\"%ELLIPSE\", created_by=arms, min_z=41).fillet(2)\n"
    ));
    assert!(e.hint.contains("Split `o`"), "the split variant: {e}");
    assert!(
        e.hint.contains("`o2 = (") && e.hint.contains("on `o2`"),
        "the example is named `o2`, not the failing statement's own name: {e}"
    );
}

#[test]
fn split_hint_with_o_and_o2_taken_uses_o3() {
    let e = err(&format!(
        "{YOKE}o = 1\n\
         o2 = 2\n\
         result = (cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(\"|Z\") - cut.edges(created_by=cut)).fillet(2).edges(\"%ELLIPSE\", created_by=arms, min_z=41).fillet(2)\n"
    ));
    assert!(
        e.hint.contains("`o3 = (") && e.hint.contains("on `o3`"),
        "the first free name is `o3`: {e}"
    );
}

/// T096 reproducer: web and boss, `a` rounds the boss junction.
const BODY: &str = "web_prof = polyline([[0, 0], [0, 40], arc([4.565294762957869, 60.873130096444484], [17.427502400923856, 77.93458053225552]), arc([63.64966391672016, 107.66967283994254], [116.22034189128703, 123.70051021774091]), arc([144.0, 100], [118.45322245322245, 76.04989604989605]), arc([91.41762671916194, 66.35453149956057], [80, 40]), [80, 0], [0, 0]], plane=XZ)\n\
    web = extrude(web_prof, 20, symmetric=true)\n\
    boss = cylinder(25, 50, center=true).rotate(90, X).move(120, 0, 100)\n\
    body = web + boss\n";

#[test]
fn sliver_hint_with_o_taken_uses_o2() {
    let e = err(&format!(
        "{BODY}o = 1\n\
         a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)\n\
         result = a.fillet(a.edges() - a.edges(created_by=a), 4)\n"
    ));
    assert!(e.message.contains("sliver face"), "the sliver error: {e}");
    assert!(!e.hint.contains("`o = ("), "no example named `o`: {e}");
    assert!(
        e.hint.contains("`o2 = (")
            && e.hint.contains("on `o2`")
            && e.hint.contains("o2.edges(created_by=o2)"),
        "the example and the text after it use `o2`: {e}"
    );
}

#[test]
fn sliver_hint_with_o_free_is_unchanged() {
    let e = err(&format!(
        "{BODY}a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)\n\
         result = a.fillet(a.edges() - a.edges(created_by=a), 4)\n"
    ));
    assert!(
        e.hint.contains("`o = (<those edges>).fillet(4)`")
            && e.hint.contains("then `a` on `o`")
            && e.hint.contains("o.edges(created_by=o)"),
        "the base text: {e}"
    );
}

/// T124 trimmed 2018 yoke: a selection that runs from concave into convex edges.
const TRIMMED_YOKE: &str = "xb = 24 - 40 * tan(7)\n\
    outer = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)\n\
    yt = 10 * cos(2)\n\
    zt = 10 - 10 * sin(2)\n\
    ytop = yt + (70 - zt) * tan(2)\n\
    side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)\n\
    arms = extrude(outer, 40, symmetric=true) & side\n\
    hub = arms + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n\
    sel = cut.edges() - cut.edges(\">Z\")\n";

#[test]
fn mixed_loop_hint_with_a_taken_uses_a2() {
    let e = err(&format!("{TRIMMED_YOKE}a = 1\nresult = sel.fillet(2)\n"));
    assert!(
        e.message.contains("cannot change from concave to convex"),
        "the split error: {e}"
    );
    assert!(!e.hint.contains("`a = ("), "no example named `a`: {e}");
    assert!(
        e.hint.contains("`a2 = (")
            && e.hint.contains("selection on a2>")
            && e.hint.contains("a2.edges(created_by=a2)")
            && e.hint.contains("a2.edges(convex=true)"),
        "the examples use `a2` everywhere: {e}"
    );
}

#[test]
fn mixed_loop_hint_with_a_free_is_unchanged() {
    let e = err(&format!("{TRIMMED_YOKE}result = sel.fillet(2)\n"));
    assert!(
        e.hint.contains("`a = (<your selection> & cut.edges(concave=true)).fillet(2)`")
            && e.hint.contains("`(<the same selection on a> - a.edges(created_by=a) & a.edges(convex=true)).fillet(2)`"),
        "the base text: {e}"
    );
}

/// T103 reproducer A with the spherical hub.
fn hub_wall(prefix: &str) -> LangError {
    err(&format!(
        "plate = extrude(rect(80, 80, center=true), 12)\n\
         {prefix}p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)\n\
         hub = sphere(14.212670403551895).move(0, 0, 3) & box(40, 40, 9, center=true).move(0, 0, 7.5)\n\
         p = p0 + hub\n\
         result = p.edges(min_z=11.5, radius=20).fillet(1)\n"
    ))
}

#[test]
fn wall_hint_with_o_taken_uses_o2() {
    let e = hub_wall("o = 1\n");
    assert!(e.message.contains("sphere"), "the wall error: {e}");
    assert!(!e.hint.contains("`o = ("), "no example named `o`: {e}");
    assert!(
        e.hint.contains("`o2 = (<edges>).fillet(1)`") && e.hint.contains("`o2 + cylinder(...)`"),
        "the example and the text after it use `o2`: {e}"
    );
}

#[test]
fn wall_hint_with_o_free_is_unchanged() {
    let e = hub_wall("");
    assert!(
        e.hint.contains("`o = (<edges>).fillet(1)`") && e.hint.contains("`o + cylinder(...)`"),
        "the base text: {e}"
    );
}

/// T113 cover: a shell after rounds that end at sharp corner edges (`shell_round_ends.rs`).
fn shell_after_rounds(name: &str) -> LangError {
    err(&format!(
        "plan = rect(100, 80).move(-50, -80, 0) & circle(60, at=[0, -20])\n\
         inner = rect(56, 60).move(-28, -60, 0) & circle(40, at=[0, -20])\n\
         b0 = extrude(plan, 60)\n\
         b1 = b0.draft(b0.faces() - b0.faces(\"+Z\") - b0.faces(\"-Z\") - b0.faces(\">Y\"), 12, XY)\n\
         band = b1 & sphere(130).move(0, 0, -95)\n\
         p0 = extrude(inner, 60)\n\
         p1 = p0.draft(p0.faces() - p0.faces(\"+Z\") - p0.faces(\"-Z\") - p0.faces(\">Y\"), 12, XY)\n\
         plateau = p1 & sphere(140).move(0, 0, -95)\n\
         base = band + plateau\n\
         {name} = base.fillet(base.edges(min_z=4, min_length=12, max_y=-1) - base.edges(type=\"other\"), 5)\n\
         part = {name}.shell({name}.faces(\"<Z\") + {name}.faces(\">Y\"), 3)\n"
    ))
}

#[test]
fn shell_hint_after_rounds_named_c_uses_c2() {
    let e = shell_after_rounds("c");
    assert!(
        e.hint.contains("base.fillet(base.edges(type=\"other\"), "),
        "the diagnosis fires: {e}"
    );
    assert!(!e.hint.contains("`c = "), "no example named `c`: {e}");
    assert!(
        e.hint.contains("`c2 = base.fillet(")
            && e.hint.contains("round `c2` instead")
            && e.hint.contains("`- c2.edges(created_by=c2)`"),
        "the example and the text after it use `c2`: {e}"
    );
}

#[test]
fn shell_hint_with_c_free_is_unchanged() {
    let e = shell_after_rounds("r6");
    assert!(
        e.hint.contains("`c = base.fillet(")
            && e.hint.contains("make `r6` round `c` instead")
            && e.hint.contains("`- c.edges(created_by=c)`"),
        "the base text: {e}"
    );
}
