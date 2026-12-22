//! T141 acceptance checks: `helix(...)` sweep paths and ISO metric threads
//! (`threaded_rod(...)`, `part.thread(...)`), modeled and cosmetic.
//!
//! Provenance of expected values: analytic.
//! - ISO 68-1 basic profile, pitch P, major radius R = d/2: H = √3/2·P, minor radius
//!   r1 = R − 5H/8 (root flat P/4), crest flat P/8 at R, tooth width
//!   w(r) = 3P/4 − 2·tan30·(r − r1); pitch radius r2 = R − 3H/8. Source: ISO 68-1; the same
//!   derivation as `evals/tests/hose_reference.rs` (T155).
//! - A thread is screw-invariant: per unit length the tooth fills w(r)/P of each circle of
//!   radius r, so V(L) = π r1² L + L/P · 2π ∫ r·w(r) dr over r1..R, with
//!   ∫ r·w(r) dr = F(r) = (3P/8 + k·r1)·r² − 2k·r³/3, k = tan30. The same density integrated
//!   over a rotationally symmetric envelope gives a chamfered thread: a c × 45° chamfer at the
//!   end z = L (R − c > r1) leaves V(L − c) + c·π r1² + 2π/P · ∫ (F(u) − F(r1)) du over
//!   u = R − c..R.
//! - ISO 261 pitches: M6 coarse 1, fine 0.75; M8x1; M10x1.25; M24x2.
//! - Hexagon 10 across flats: area √3/2 · 10².
//! - Tube swept along a helix (circle of radius a perpendicular to the path, centre on it):
//!   V = π a² · length, length = turns · √((2π r)² + P²).
//! - Positions follow the parser convention (a call at its name, a positional argument at
//!   its first token, a named argument at its name); columns counted with
//!   `awk '{print index($0, "...")}'`.

use std::f64::consts::PI;

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn metrics(src: &str) -> Metrics {
    let m = ok(src);
    let r = OcctKernel.metrics(m.result()).unwrap();
    assert!(r.valid, "invalid result for {src:?}");
    assert_eq!(r.solids, 1, "{src:?}");
    r
}

fn fails(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(m) => panic!(
            "expected an error for {src:?}, got volume {}",
            OcctKernel.volume(m.result()).unwrap()
        ),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_at(e: &LangError, line: usize, col: usize) {
    assert_eq!((e.line, e.col), (line, col), "wrong position: {e}");
}

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string();
    for w in words {
        assert!(text.contains(w), "{text:?} does not mention {w:?}");
    }
}

fn assert_rel(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        ((got - want) / want).abs() < tol,
        "{what}: got {got}, want {want} (rel {:e})",
        (got - want) / want
    );
}

/// ISO basic profile of diameter `d` and pitch `p`.
struct Iso {
    p: f64,
    r: f64,
    r1: f64,
    r2: f64,
}

fn iso(d: f64, p: f64) -> Iso {
    let h = 3f64.sqrt() / 2.0 * p;
    let r = d / 2.0;
    Iso {
        p,
        r,
        r1: r - 5.0 * h / 8.0,
        r2: r - 3.0 * h / 8.0,
    }
}

impl Iso {
    /// ∫ r·w(r) dr.
    fn f(&self, r: f64) -> f64 {
        let k = (30f64).to_radians().tan();
        (3.0 * self.p / 8.0 + k * self.r1) * r * r - 2.0 * k * r.powi(3) / 3.0
    }

    /// Volume of the thread of length `len`.
    fn volume(&self, len: f64) -> f64 {
        PI * self.r1 * self.r1 * len + len / self.p * 2.0 * PI * (self.f(self.r) - self.f(self.r1))
    }

    /// Volume of the thread of length `len` with a c × 45° chamfer at one end.
    fn chamfered(&self, len: f64, c: f64) -> f64 {
        assert!(self.r - c > self.r1);
        let k = (30f64).to_radians().tan();
        let a = 3.0 * self.p / 8.0 + k * self.r1;
        // ∫ F(u) du = a·u³/3 − 2k·u⁴/12.
        let g = |u: f64| a * u.powi(3) / 3.0 - k * u.powi(4) / 6.0;
        let tooth = 2.0 * PI / self.p * (g(self.r) - g(self.r - c) - c * self.f(self.r1));
        self.volume(len - c) + c * PI * self.r1 * self.r1 + tooth
    }
}

const HEX: &str = "n = extrude(regular_polygon(10, 6, across_flats=true), 5)\n";

fn hex_volume(h: f64) -> f64 {
    3f64.sqrt() / 2.0 * 100.0 * h
}

// --- helix ---

#[test]
fn tube_along_a_helix_has_area_times_length() {
    // Pitch 5, height 10, radius 10: 2 turns; circle r 0.5 perpendicular to the start tangent
    // (0, 2π·10, 5).
    let m = metrics(
        "p = plane(origin=[10, 0, 0], normal=[0, 2 * pi * 10, 5])\n\
         result = sweep(circle(0.5, plane=p), helix(5, 10, 10))",
    );
    let len = 2.0 * ((2.0 * PI * 10.0f64).powi(2) + 25.0).sqrt();
    assert_rel(m.volume, PI * 0.25 * len, 1e-5, "tube volume");
    assert!((m.bbox.min[2] + 0.5).abs() < 0.05 && (m.bbox.max[2] - 10.5).abs() < 0.05);
}

#[test]
fn helix_turns_right_or_left_handed() {
    // A quarter turn (height = pitch / 4) from (10, 0, 0): right-hand ends at (0, 10, 1)
    // (counter-clockwise seen from +Z), left-hand at (0, −10, 1).
    let tube = |lh: &str, ty: &str| {
        metrics(&format!(
            "p = plane(origin=[10, 0, 0], normal=[0, {ty} * 2 * pi * 10, 4])\n\
             result = sweep(circle(0.5, plane=p), helix(4, 1, 10{lh}))"
        ))
    };
    let right = tube("", "1");
    assert!(
        right.bbox.max[1] > 9.0 && right.bbox.min[1] > -1.0,
        "{:?}",
        right.bbox
    );
    let left = tube(", lefthand=true", "-1");
    assert!(
        left.bbox.min[1] < -9.0 && left.bbox.max[1] < 1.0,
        "{:?}",
        left.bbox
    );
    let len = 0.25 * ((2.0 * PI * 10.0f64).powi(2) + 16.0).sqrt();
    assert_rel(left.volume, PI * 0.25 * len, 1e-5, "left tube volume");
}

#[test]
fn helix_sizes_must_be_positive() {
    let e = fails("result = sweep(circle(0.5), helix(0, 10, 10))");
    assert_at(&e, 1, 35);
    assert_mentions(&e, &["pitch", "positive"]);
    let e = fails("result = sweep(circle(0.5), helix(5, 10, -1))");
    assert_at(&e, 1, 42);
    assert_mentions(&e, &["radius", "positive"]);
}

// --- modeled threads ---

#[test]
fn m6_rod_follows_the_iso_profile_formula() {
    let m = metrics("result = threaded_rod(\"M6\", 10)");
    assert_rel(m.volume, iso(6.0, 1.0).volume(10.0), 1e-5, "M6 x 10 rod");
    for i in 0..2 {
        assert!((m.bbox.min[i] + 3.0).abs() < 1e-3, "{:?}", m.bbox);
        assert!((m.bbox.max[i] - 3.0).abs() < 1e-3, "{:?}", m.bbox);
    }
    assert!(m.bbox.min[2].abs() < 1e-4 && (m.bbox.max[2] - 10.0).abs() < 1e-4);
    // Helical flanks (B-spline), not stacked rings (cones).
    assert!(m.face_types.spline >= 2, "{:?}", m.face_types);
    assert_eq!(m.face_types.cone, 0, "{:?}", m.face_types);
}

#[test]
fn thread_with_the_spec_first_is_a_rod() {
    let m = metrics("result = thread(\"M6\", 10)");
    assert_rel(
        m.volume,
        iso(6.0, 1.0).volume(10.0),
        1e-5,
        "thread(\"M6\", 10)",
    );
    let m = metrics("result = thread(spec=\"M6\", length=10)");
    assert_rel(m.volume, iso(6.0, 1.0).volume(10.0), 1e-5, "keyword spec");
}

#[test]
fn coarse_and_fine_pitches() {
    for (spec, d, p, len) in [
        ("M6x1", 6.0, 1.0, 10.0),
        ("M6x0.75", 6.0, 0.75, 6.0),
        ("M8x1", 8.0, 1.0, 7.0),
        ("m10X1.25", 10.0, 1.25, 7.3),
        ("M24 x 2", 24.0, 2.0, 12.0),
        ("M2", 2.0, 0.4, 3.0),
    ] {
        let m = metrics(&format!("result = threaded_rod(\"{spec}\", {len})"));
        assert_rel(m.volume, iso(d, p).volume(len), 1e-5, spec);
    }
}

#[test]
fn left_hand_thread_has_the_same_volume() {
    let m = metrics("result = threaded_rod(\"M6\", 10, lefthand=true)");
    assert_rel(m.volume, iso(6.0, 1.0).volume(10.0), 1e-5, "left-hand M6");
}

#[test]
fn thread_axis_and_start_point() {
    let m = metrics("result = threaded_rod(\"M6\", 10, at=[5, 0, 2], axis=X)");
    assert_rel(m.volume, iso(6.0, 1.0).volume(10.0), 1e-5, "M6 along X");
    let want = ([5.0, -3.0, -1.0], [15.0, 3.0, 5.0]);
    for i in 0..3 {
        assert!((m.bbox.min[i] - want.0[i]).abs() < 1e-3, "{:?}", m.bbox);
        assert!((m.bbox.max[i] - want.1[i]).abs() < 1e-3, "{:?}", m.bbox);
    }
}

#[test]
fn external_thread_on_a_shaft() {
    let m = metrics("s = cylinder(3, 10)\nresult = s.thread(\"M6\", 10)");
    assert_rel(m.volume, iso(6.0, 1.0).volume(10.0), 1e-5, "threaded shaft");
}

/// T233: on x86_64 the plain trim of the M6 thread of length 14 (the golden part `m6_bolt`)
/// reaches 3.0000062, 6.2e-6 past the major radius, within its edges' tolerance (7.6e-5); the
/// trim check took that for material left outside and the thread needed a fuzzy retry, with a
/// warning. Lengths 12, 13 and 15 do not. No retry and no warning on any architecture; the
/// volume is the analytic one.
#[test]
fn an_m6_thread_of_length_14_needs_no_retry() {
    let src = "shank = cylinder(3, 20).thread(\"M6\", 14)\n";
    let m = ok(src);
    assert!(m.warnings.is_empty(), "{:?}", m.warnings);
    let v = OcctKernel.metrics(m.result()).unwrap().volume;
    let want = PI * 9.0 * 6.0 + iso(6.0, 1.0).volume(14.0);
    assert_rel(v, want, 1e-5, "M6 x 14 on a 20 long shank");
}

#[test]
fn thread_on_a_shaft_with_a_chamfered_end() {
    let m = metrics(
        "s = cylinder(3, 10)\n\
         s = s.edges(\">Z\").chamfer(0.5)\n\
         result = s.thread(\"M6\", 10)",
    );
    assert_rel(
        m.volume,
        iso(6.0, 1.0).chamfered(10.0, 0.5),
        1e-5,
        "chamfered threaded shaft",
    );
    assert_eq!(
        m.face_types.cone, 1,
        "the chamfer stays: {:?}",
        m.face_types
    );
}

#[test]
fn internal_thread_in_a_nut() {
    let want = hex_volume(5.0) - iso(6.0, 1.0).volume(5.0);
    let m = metrics(&format!(
        "{HEX}result = n.thread(\"M6\", 5, external=false)"
    ));
    assert_rel(m.volume, want, 1e-5, "M6 nut");
    // A pre-drilled hole at the minor diameter changes nothing.
    let m = metrics(&format!(
        "{HEX}n = n - cylinder(3 - 5 * sqrt(3) / 16, 5)\n\
         result = n.thread(\"M6\", 5, internal=true)"
    ));
    assert_rel(m.volume, want, 1e-5, "M6 nut with a minor-diameter hole");
}

#[test]
fn thread_faces_carry_the_statement_tag() {
    for modeled in ["true", "false"] {
        ok(&format!(
            "s = cylinder(3, 10)\n\
             t = s.thread(\"M6\", 10, modeled={modeled})\n\
             sel = t.faces(created_by=t)\n\
             result = t"
        ));
    }
}

// --- cosmetic threads ---

#[test]
fn cosmetic_threads_are_cylinders_at_the_pitch_diameter() {
    let m6 = iso(6.0, 1.0);
    let rod = metrics("result = threaded_rod(\"M6\", 10, modeled=false)");
    assert_rel(rod.volume, PI * m6.r2 * m6.r2 * 10.0, 1e-9, "cosmetic rod");
    assert_eq!(rod.faces, 3);
    let shaft = metrics("s = cylinder(3, 10)\nresult = s.thread(\"M6\", 10, modeled=false)");
    assert_rel(
        shaft.volume,
        PI * m6.r2 * m6.r2 * 10.0,
        1e-9,
        "cosmetic shaft",
    );
    let nut = metrics(&format!(
        "{HEX}result = n.thread(\"M6\", 5, external=false, modeled=false)"
    ));
    assert_rel(
        nut.volume,
        hex_volume(5.0) - PI * m6.r2 * m6.r2 * 5.0,
        1e-9,
        "cosmetic nut",
    );
}

// --- errors ---

#[test]
fn unknown_specs_are_errors_at_the_spec() {
    let e = fails("result = threaded_rod(\"M7x3\", 10)");
    assert_at(&e, 1, 23);
    assert_mentions(&e, &["M7x3", "M6", "M24"]);
    let e = fails("s = cylinder(15, 10)\nresult = s.thread(\"M30\", 10)");
    assert_at(&e, 2, 19);
    assert_mentions(&e, &["M30", "M24"]);
    let e = fails("result = threaded_rod(\"1/4-20 UNC\", 10)");
    assert_at(&e, 1, 23);
    assert_mentions(&e, &["1/4-20 UNC", "ISO metric"]);
    let e = fails("result = threaded_rod(\"M6x0.5\", 10)");
    assert_at(&e, 1, 23);
    assert_mentions(&e, &["0.5", "coarse pitch 1", "0.75"]);
}

#[test]
fn bad_thread_arguments_are_errors() {
    let e = fails("result = threaded_rod(\"M6\", 0)");
    assert_at(&e, 1, 29);
    assert_mentions(&e, &["length", "positive"]);
    let e = fails("result = threaded_rod(\"M6\", 10, axis=[0, 0, 0])");
    assert_at(&e, 1, 33);
    assert_mentions(&e, &["axis"]);
    let e = fails("result = threaded_rod(\"M6\", 10, external=false)");
    assert_at(&e, 1, 33);
    assert_mentions(&e, &["external=false", ".thread("]);
    let e =
        fails("s = cylinder(3, 10)\nresult = s.thread(\"M6\", 10, external=true, internal=true)");
    assert_at(&e, 2, 44);
    assert_mentions(&e, &["external", "internal"]);
}

#[test]
fn thread_away_from_the_part_is_an_error() {
    let e = fails("b = box(10, 10, 10)\nresult = b.thread(\"M6\", 10, at=[50, 50, 0])");
    assert_at(&e, 2, 12);
    assert_mentions(&e, &["removes nothing"]);
}

// --- the core or the tooth is never lost silently (T137) ---

fn faulty(fault: Fault, src: &str) -> Result<f64, LangError> {
    let k = Faulty {
        inner: OcctKernel,
        fault,
    };
    eval(&k, src).map(|m| k.volume(m.result()).unwrap())
}

#[test]
fn a_kernel_that_drops_the_tooth_or_the_core_gives_an_error() {
    for (fault, src) in [
        (Fault::UnionKeepsFirst, "result = threaded_rod(\"M6\", 10)"),
        (
            Fault::IntersectionKeepsFirst,
            "result = threaded_rod(\"M6\", 10)",
        ),
        (
            Fault::DifferenceKeepsFirst,
            "s = cylinder(3, 10)\nresult = s.thread(\"M6\", 10)",
        ),
        (
            Fault::IntersectionKeepsFirst,
            &format!("{HEX}result = n.thread(\"M6\", 5, external=false)"),
        ),
    ] {
        match faulty(fault, src) {
            Ok(v) => panic!("{fault:?} on {src:?}: no error, volume {v}"),
            Err(e) => {
                assert!(!e.hint.trim().is_empty(), "{e}");
                assert_mentions(&e, &["wrong solid"]);
            }
        }
    }
}

#[test]
fn a_plain_boolean_fault_is_recovered_by_a_retry() {
    for fault in [
        Fault::PlainUnionKeepsFirst,
        Fault::PlainIntersectionKeepsFirst,
    ] {
        match faulty(fault, "result = threaded_rod(\"M6\", 10)") {
            Ok(v) => assert_rel(v, iso(6.0, 1.0).volume(10.0), 1e-5, &format!("{fault:?}")),
            Err(e) => panic!("{fault:?}: {e}"),
        }
    }
}

// --- review checks: a part that does not fit the thread is an error, not a wrong solid ---

#[test]
fn external_thread_on_a_shaft_of_the_wrong_size_or_place_is_an_error() {
    // Each was a valid solid with a wrong thread (slot, truncated, eccentric, ring groove).
    for src in [
        "s = cylinder(6, 20)\nresult = s.thread(\"M6\", 10)",
        "s = cylinder(2.7, 10)\nresult = s.thread(\"M6\", 10)",
        "s = cylinder(3, 10)\nresult = s.thread(\"M6\", 10, at=[0.5, 0, 0])",
        "s = cylinder(3, 10) + cylinder(6, 5).move(0, 0, 10)\nresult = s.thread(\"M6\", 12)",
        "s = cylinder(5, 10)\nresult = s.thread(\"M6\", 10)",
    ] {
        let e = fails(src);
        assert_at(&e, 2, 12);
        assert_mentions(&e, &["major radius 3"]);
    }
}

#[test]
fn internal_thread_in_a_hole_larger_than_the_minor_diameter_is_an_error() {
    let e = fails(&format!(
        "{HEX}n = n - cylinder(2.8, 5)\nresult = n.thread(\"M6\", 5, external=false)"
    ));
    assert_at(&e, 3, 12);
    assert_mentions(&e, &["minor radius"]);
}

#[test]
fn thread_takes_the_part_as_a_keyword() {
    let m = metrics("s = cylinder(3, 10)\nresult = thread(part=s, spec=\"M6\", length=10)");
    assert_rel(
        m.volume,
        iso(6.0, 1.0).volume(10.0),
        1e-5,
        "thread(part=s, ...)",
    );
}
