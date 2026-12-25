//! T270 acceptance checks: after a `draft`, the observation names the direction in which the
//! drafted walls open (outer walls get narrower and pockets wider along it) and the volume
//! change of the statement.
//!
//! Provenance of expected values: analytic. A square wall loop drafted by `a` about a neutral
//! plane at one end is a frustum, V = h/3·(A1 + A2 + √(A1·A2)), with the far side changed by
//! 2·h·tan a.
//! - P: `box(100, 100, 50)` minus the pocket `box(40, 20, 40).move(30, 0, 5)` (opening 40 × 40
//!   on y = 0, depth 20). Neutral plane `XZ` (normal −Y) at the opening. Angle 5: the floor
//!   shrinks to 40 − 40·tan 5° = 36.50, pocket 32000 → 29282.01, volume change +2717.99; the
//!   pocket gets wider toward −Y. Angle −5: the floor grows to 43.50, change −2881.28; wider
//!   toward +Y.
//! - O: `box(100, 100, 50)` side walls about `XY` (z = 0), angle 5: the top shrinks to
//!   100 − 100·tan 5°, volume 457531.38, change −42468.62; the part gets narrower toward +Z.
//! - Sloped neutral plane with `pull=Z`, angle 15: the kernel contract (`Kernel::draft`) tilts
//!   every face so that a positive angle removes matter on the pull side, so all four walls
//!   lean in toward +Z.
//! - Outer walls and pocket walls in one set, neutral plane at the top `XY.offset(20)`, angle
//!   5: the outer walls get narrower toward +Z and the pocket gets wider toward +Z (its
//!   opening), so all eight faces open toward +Z.

use cad_kernel::OcctKernel;
use cad_lang::Session;

fn observe(src: &str) -> String {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(src)
        .unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"))
}

/// The `select draft` line of statement `stmt`.
fn draft_line<'a>(obs: &'a str, stmt: &str) -> &'a str {
    let tag = format!("`{stmt}`");
    obs.lines()
        .find(|l| l.starts_with("select draft ") && l.contains(&tag))
        .unwrap_or_else(|| panic!("no draft line for {tag} in:\n{obs}"))
}

/// The direction the line names after "open toward ".
fn opening(line: &str) -> &str {
    let at = line
        .find("open toward ")
        .unwrap_or_else(|| panic!("no `open toward` in:\n{line}"));
    line[at + "open toward ".len()..]
        .split([',', ' '])
        .next()
        .unwrap()
}

/// The signed number after "volume " in the line.
fn volume_change(line: &str) -> f64 {
    let at = line
        .find("volume ")
        .unwrap_or_else(|| panic!("no `volume` in:\n{line}"));
    let text = line[at + "volume ".len()..]
        .split([',', ' '])
        .next()
        .unwrap();
    assert!(
        text.starts_with('+') || text.starts_with('-'),
        "the volume change has no sign: {text:?} in:\n{line}"
    );
    text.parse()
        .unwrap_or_else(|_| panic!("not a number: {text:?} in:\n{line}"))
}

fn pocket(angle: &str) -> String {
    format!(
        "b = box(100, 100, 50)\n\
         t = box(40, 20, 40).move(30, 0, 5)\n\
         p = b - t\n\
         d = p.faces(\"#Y\", created_by=t)\n\
         result = p.draft(d, {angle}, XZ)\n"
    )
}

fn assert_near(got: f64, want: f64, line: &str) {
    assert!(
        (got - want).abs() <= 1.0,
        "volume change {got}, analytic {want} (±1), in:\n{line}"
    );
}

#[test]
fn pocket_drafted_wider_toward_its_opening_opens_toward_minus_y_and_gains_volume() {
    let obs = observe(&pocket("5"));
    let line = draft_line(&obs, "result");
    assert_eq!(opening(line), "-Y", "{line}");
    assert_near(volume_change(line), 2717.99, line);
}

#[test]
fn pocket_drafted_wider_toward_its_floor_opens_toward_plus_y_and_loses_volume() {
    let obs = observe(&pocket("-5"));
    let line = draft_line(&obs, "result");
    assert_eq!(opening(line), "+Y", "{line}");
    assert_near(volume_change(line), -2881.28, line);
}

#[test]
fn outer_walls_drafted_about_their_base_open_toward_plus_z_and_lose_volume() {
    let obs = observe("result = box(100, 100, 50).faces(\"#Z\").draft(5, XY)\n");
    let line = draft_line(&obs, "result");
    assert_eq!(opening(line), "+Z", "{line}");
    assert_near(volume_change(line), -42468.62, line);
}

/// Review check: a reused statement name. The second `draft` tilts only the -X wall of
/// `box(40, 40, 10)`, by -5 about z = 10 with pull +Z, so it opens toward -Z (kernel
/// contract, header). It moves in by 10·tan 5° at z = 0: volume change
/// −½·10·10·tan 5°·40 = −174.98. The +X wall drafted by the first `r` does not count.
#[test]
fn a_reused_statement_name_counts_only_the_faces_of_this_draft() {
    let obs = observe(
        "r = box(40, 40, 10).faces(\"+X\").draft(5, XY)\n\
         r = r.faces(\"-X\").draft(-5, XY.offset(10))\n",
    );
    let line = obs
        .lines()
        .rfind(|l| l.starts_with("select draft `r`"))
        .unwrap_or_else(|| panic!("no draft line in:\n{obs}"));
    assert_eq!(opening(line), "-Z", "{line}");
    assert!(!line.contains("+Z"), "a false direction in:\n{line}");
    assert_near(volume_change(line), -174.98, line);
}

/// Every face of these sets opens toward +Z (header): the line names +Z and no other
/// direction.
#[test]
fn sloped_neutral_plane_and_mixed_wall_sets_name_only_the_true_direction() {
    let sloped = observe(
        "b = box(40, 20, 10)\n\
         result = b.faces(\"#Z\").draft(15, plane(origin=[0, 0, 5], \
         normal=[0, sin(20), cos(20)]), pull=Z)\n",
    );
    let mixed = observe(
        "b = box(60, 40, 20)\n\
         p = b - box(20, 10, 10).move(20, 15, 10)\n\
         result = p.faces(\"#Z\").draft(5, XY.offset(20))\n",
    );
    for obs in [&sloped, &mixed] {
        let line = draft_line(obs, "result");
        assert_eq!(opening(line), "+Z", "{line}");
        assert!(!line.contains("-Z"), "a false direction in:\n{line}");
    }
}
