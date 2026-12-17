//! T056 acceptance checks (language part): `mirror`, `pattern_linear` and `pattern_circular`.
//!
//! Provenance of expected values: analytic.
//! - A mirror about a plane through `o` with unit normal `n` maps p to p − 2((p − o)·n)n. It
//!   keeps the volume. About YZ, x → −x; about x = 10, x → 20 − x; about the plane through the
//!   origin with normal (1, −1, 0)/√2, (x, y) → (y, x).
//! - Linear copies of a 2-cube at i·5 along +X, i = 0..3: 3 disjoint cubes, V = 3·8 = 24,
//!   x ∈ [0, 12].
//! - Circular copies (build123d `PolarLocations`): angle = 360 → step 360/count, so 6 copies at
//!   0°, 60°, ... 300°; a smaller angle → step angle/(count − 1), the last copy on `angle`.
//!   A cylinder r 1, h 2 with its axis at radius 10: V = 2π per copy; the copy at 0° reaches
//!   x = 11, the copy at 180° x = −11, the copies at 60° and 120° reach y = 10·sin 60° + 1.
//! - Bolt plate: box 100 × 100 × 10 minus 6 through holes r 4: V = 100000 − 6·π·16·10.
//! - Error positions: a positional argument is at the argument (as the `draft` angle).

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn metrics(src: &str) -> Metrics {
    OcctKernel.metrics(ok(src).result()).unwrap()
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "got {got}, expected {want}"
    );
}

fn assert_bbox(m: &Metrics, min: [f64; 3], max: [f64; 3]) {
    for i in 0..3 {
        assert!(
            (m.bbox.min[i] - min[i]).abs() <= 1e-5 && (m.bbox.max[i] - max[i]).abs() <= 1e-5,
            "bbox {:?}..{:?}, expected {min:?}..{max:?}",
            m.bbox.min,
            m.bbox.max
        );
    }
}

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

// ---- mirror -------------------------------------------------------------------------------

#[test]
fn mirror_about_yz_flips_x() {
    for line in [
        "result = mirror(b, YZ)",
        "result = b.mirror(YZ)",
        "result = mirrored(b, YZ)",
        "result = b.mirror(plane=YZ)",
    ] {
        let m = metrics(&format!("b = box(10, 20, 30).move(5, 0, 0)\n{line}\n"));
        assert_close(m.volume, 6000.0);
        assert_bbox(&m, [-15.0, 0.0, 0.0], [-5.0, 20.0, 30.0]);
        assert!(m.valid, "{line}");
        assert_eq!(m.solids, 1, "{line}");
    }
}

#[test]
fn mirror_about_an_offset_and_a_diagonal_plane() {
    let m = metrics("b = box(10, 10, 10)\nresult = b.mirror(plane(origin=[10, 0, 0], normal=X))\n");
    assert_close(m.volume, 1000.0);
    assert_bbox(&m, [10.0, 0.0, 0.0], [20.0, 10.0, 10.0]);

    let m = metrics("b = box(10, 20, 30)\nresult = b.mirror(plane(normal=[1, -1, 0]))\n");
    assert_close(m.volume, 6000.0);
    assert_bbox(&m, [0.0, 0.0, 0.0], [20.0, 10.0, 30.0]);
    assert!(m.valid);
}

#[test]
fn mirrored_solid_is_oriented_outward() {
    // A cut on a mirrored solid removes the overlap: 6000 − 5·5·30 (box 5 × 5 × 30 inside).
    let m = metrics(
        "b = box(10, 20, 30).mirror(YZ)\n\
         result = b - box(5, 5, 40).move(-5, 0, -5)\n",
    );
    assert_close(m.volume, 6000.0 - 750.0);
    assert!(m.valid);
    // Mirroring twice gives the original back.
    let m = metrics("result = box(10, 20, 30).move(5, 0, 0).mirror(YZ).mirror(YZ)\n");
    assert_bbox(&m, [5.0, 0.0, 0.0], [15.0, 20.0, 30.0]);
    assert_close(m.volume, 6000.0);
}

#[test]
fn mirror_keep_joins_the_half_and_its_image() {
    for line in [
        "result = half.mirror(YZ, keep=true)",
        "result = mirror(half, YZ, true)",
    ] {
        let m = metrics(&format!("half = box(30, 20, 5)\n{line}\n"));
        assert_close(m.volume, 6000.0);
        assert_bbox(&m, [-30.0, 0.0, 0.0], [30.0, 20.0, 5.0]);
        assert_eq!(m.solids, 1);
        assert!(m.valid);
    }
}

#[test]
fn mirror_keep_of_a_half_away_from_the_plane_is_an_error() {
    let src = "half = box(30, 20, 5).move(5, 0, 0)\nresult = half.mirror(YZ, keep=true)\n";
    let e = err(src);
    assert_eq!((e.line, e.col), (2, 15), "{e}");
    assert_mentions_all(&e, &["mirror", "touch", "`result`"]);
}

#[test]
fn mirror_keeps_tags() {
    let m =
        ok("b = box(10, 20, 30).move(5, 0, 0)\nm = b.mirror(YZ)\nsel = m.faces(created_by=b)\n");
    assert_eq!(m.selection("sel").expect("selection `sel`").items.len(), 6);
}

#[test]
fn mirror_needs_a_plane() {
    let e = err("b = box(10, 20, 30)\nresult = b.mirror(X)\n");
    assert_eq!((e.line, e.col), (2, 19), "{e}");
    assert_mentions_all(&e, &["mirror", "plane"]);
}

// ---- linear pattern -----------------------------------------------------------------------

#[test]
fn linear_pattern_of_disjoint_cubes() {
    for line in [
        "result = pattern_linear(c, X, 3, 5)",
        "result = c.pattern_linear([2, 0, 0], 3, 5)",
        "result = linear_pattern(c, direction=X, count=3, spacing=5)",
    ] {
        let m = metrics(&format!("c = box(2, 2, 2)\n{line}\n"));
        assert_close(m.volume, 24.0);
        assert_eq!(m.solids, 3, "{line}");
        assert_bbox(&m, [0.0, 0.0, 0.0], [12.0, 2.0, 2.0]);
        assert!(m.valid);
    }
}

#[test]
fn linear_pattern_with_negative_spacing_and_one_copy() {
    let m = metrics("c = box(2, 2, 2)\nresult = c.pattern_linear(Y, 2, -5)\n");
    assert_bbox(&m, [0.0, -5.0, 0.0], [2.0, 2.0, 2.0]);
    assert_close(m.volume, 16.0);
    let m = metrics("c = box(2, 2, 2)\nresult = c.pattern_linear(Y, 1, 5)\n");
    assert_bbox(&m, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0]);
    assert_eq!(m.solids, 1);
}

#[test]
fn overlapping_linear_copies_fuse() {
    // Cubes at x = 0, 1, 2: one bar 4 × 2 × 2.
    let m = metrics("c = box(2, 2, 2)\nresult = c.pattern_linear(X, 3, 1)\n");
    assert_close(m.volume, 16.0);
    assert_eq!(m.solids, 1);
}

// ---- circular pattern ---------------------------------------------------------------------

const PEG: &str = "peg = cylinder(1, 2).move(10, 0, 0)\n";

#[test]
fn circular_pattern_spreads_over_the_full_circle() {
    let y = 10.0 * 60f64.to_radians().sin() + 1.0;
    for line in [
        "result = pattern_circular(peg, 6)",
        "result = peg.circular_pattern(6)",
        "result = polar_pattern(peg, count=6, angle=360, axis=Z, origin=[0, 0, 0])",
    ] {
        let m = metrics(&format!("{PEG}{line}\n"));
        assert_eq!(m.solids, 6, "{line}");
        assert_close(m.volume, 6.0 * 2.0 * PI);
        assert_bbox(&m, [-11.0, -y, 0.0], [11.0, y, 2.0]);
        assert!(m.valid);
    }
}

#[test]
fn circular_pattern_with_a_partial_angle_ends_on_the_angle() {
    // Copies at 0°, 45°, 90°: the last one spans x ∈ [−1, 1], y ∈ [9, 11].
    let m = metrics(&format!(
        "{PEG}result = peg.pattern_circular(3, angle=90)\n"
    ));
    assert_eq!(m.solids, 3);
    assert_bbox(&m, [-1.0, -1.0, 0.0], [11.0, 11.0, 2.0]);
    // Negative angle: copies at 0°, −90°.
    let m = metrics(&format!(
        "{PEG}result = peg.pattern_circular(2, angle=-90)\n"
    ));
    assert_bbox(&m, [-1.0, -11.0, 0.0], [11.0, 1.0, 2.0]);
}

#[test]
fn circular_pattern_about_another_axis_and_origin() {
    // Peg axis at x = 10, turned about the Z axis through (5, 0, 0): radius 5, copies at
    // 0° (x = 10) and 180° (x = 0).
    let m = metrics(&format!(
        "{PEG}result = peg.pattern_circular(2, origin=[5, 0, 0])\n"
    ));
    assert_bbox(&m, [-1.0, -1.0, 0.0], [11.0, 1.0, 2.0]);
    // About X: the copy at 180° goes to z ∈ [−2, 0] and y → −y.
    let m = metrics("c = box(2, 2, 2).move(0, 3, 0)\nresult = c.pattern_circular(2, axis=X)\n");
    assert_bbox(&m, [0.0, -5.0, -2.0], [2.0, 5.0, 2.0]);
}

#[test]
fn plate_minus_a_bolt_circle() {
    let m = metrics(
        "plate = box(100, 100, 10, center=true)\n\
         bolt = cylinder(4, 20, center=true).move(35, 0, 0)\n\
         result = plate - pattern_circular(bolt, 6)\n",
    );
    assert_close(m.volume, 100000.0 - 6.0 * PI * 16.0 * 10.0);
    assert_eq!(m.solids, 1);
    assert!(m.valid);
}

#[test]
fn pattern_copies_keep_tags() {
    let m = ok("plate = box(100, 100, 10, center=true)\n\
                bolt = cylinder(4, 20, center=true).move(35, 0, 0)\n\
                drilled = plate - bolt.pattern_circular(6)\n\
                walls = drilled.faces(created_by=bolt)\n");
    let walls = m.selection("walls").expect("selection `walls`");
    assert_eq!(walls.items.len(), 6);
    assert!(walls.items.iter().all(|f| f.kind.name() == "cylinder"));
}

// ---- the one-solid rule with a pattern ----------------------------------------------------

#[test]
fn pattern_added_to_a_part_must_touch_it_with_every_copy() {
    // Plate x ∈ [0, 100]; bosses at x = 20, 80, 140: the last one floats beside the plate.
    let src = "plate = box(100, 30, 10)\n\
               boss = cylinder(3, 5).move(20, 15, 10)\n\
               result = plate + boss.pattern_linear(X, 3, 60)\n";
    let e = err(src);
    assert_eq!((e.line, e.col), (3, 16), "{e}");
    assert_mentions_all(&e, &["`result`", "touch"]);
    // All three on the plate: one solid.
    let m = metrics(
        "plate = box(100, 30, 10)\n\
         boss = cylinder(3, 5).move(20, 15, 10)\n\
         result = plate + boss.pattern_linear(X, 3, 30)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 30000.0 + 3.0 * PI * 9.0 * 5.0);
}

/// Review: a solid that overlaps one copy of a pattern does touch it, so the error must not
/// say it does not touch; it must say that the copies do not all join the solid and how to
/// build the tool instead (pattern the finished single feature).
#[test]
fn solid_added_to_a_pattern_error_names_the_copies() {
    let e = err("bolt = cylinder(4, 20, center=true).move(35, 0, 0)\n\
                 holes = bolt.pattern_circular(6) + cylinder(6, 20, center=true).move(35, 0, 0)\n");
    assert_eq!(e.line, 2, "{e}");
    let message = e.message.to_lowercase();
    assert!(!message.contains("does not touch the part"), "{e}");
    assert_mentions_all(&e, &["copies", "pattern"]);
    assert!(
        e.hint.contains("pattern"),
        "hint must say to pattern the finished feature: {e}"
    );
}

#[test]
fn pattern_cut_that_splits_the_part_is_an_error() {
    // Slabs 10 wide every 20 across a 50-long bar cut it into pieces.
    let e = err("bar = box(50, 10, 10)\n\
                 slab = box(10, 20, 20).move(5, -5, -5)\n\
                 result = bar - slab.pattern_linear(X, 2, 20)\n");
    assert_eq!(e.line, 3, "{e}");
    assert_mentions_all(&e, &["split"]);
}

// ---- argument errors ----------------------------------------------------------------------

/// Error position of `needle` (the argument text) inside line 2.
fn assert_error_at(prefix: &str, line: &str, needle: &str, words: &[&str]) {
    let e = err(&format!("{prefix}{line}\n"));
    let col = line
        .find(needle)
        .unwrap_or_else(|| panic!("{needle} in {line}"))
        + 1;
    assert_eq!((e.line, e.col), (2, col), "{line}: {e}");
    assert_mentions_all(&e, words);
}

#[test]
fn bad_counts_are_errors_at_the_count() {
    let c = "c = box(2, 2, 2)\n";
    for count in ["0", "-1", "2.5", "100000"] {
        assert_error_at(
            c,
            &format!("result = c.pattern_linear(X, {count}, 5)"),
            &format!("{count}, 5"),
            &["pattern_linear", "count"],
        );
        assert_error_at(
            c,
            &format!("result = c.pattern_circular({count})"),
            &format!("{count})"),
            &["pattern_circular", "count"],
        );
    }
}

#[test]
fn zero_direction_is_an_error_at_the_direction() {
    assert_error_at(
        "c = box(2, 2, 2)\n",
        "result = c.pattern_linear([0, 0, 0], 3, 5)",
        "[0, 0, 0]",
        &["pattern_linear", "direction"],
    );
}

#[test]
fn zero_spacing_is_an_error_at_the_spacing() {
    assert_error_at(
        "c = box(2, 2, 2)\n",
        "result = c.pattern_linear(X, 3, 0)",
        "0)",
        &["pattern_linear", "spacing"],
    );
}

#[test]
fn bad_angles_are_errors_at_the_angle() {
    for angle in ["0", "400", "-361"] {
        assert_error_at(
            PEG,
            &format!("result = peg.pattern_circular(3, angle={angle})"),
            "angle=",
            &["pattern_circular", "angle"],
        );
    }
}

#[test]
fn zero_axis_is_an_error_at_the_axis() {
    assert_error_at(
        PEG,
        "result = peg.pattern_circular(3, axis=[0, 0, 0])",
        "axis=",
        &["pattern_circular", "axis"],
    );
}
