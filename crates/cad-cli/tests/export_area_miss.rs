//! T296 acceptance check: `cad export` to STL, 3MF or PNG of a solid whose mesh fails the
//! area test of the face checks (a face whose triangles do not cover it) is an error that
//! names the face, not a silent wrong file. The test hook `inject_mesh_area_miss` makes every
//! face of the next mesh fail that test.
//!
//! Provenance: the hook doubles the triangle area of every face, so every face fails; the box
//! faces lie inside 0..20 × 0..20 × 0..10 (analytic).

use std::path::{Path, PathBuf};

use cad_cli::export_to;
use cad_kernel::preview::{Layout, View};
use cad_kernel::testing::inject_mesh_area_miss;
use cad_kernel::OcctKernel;
use cad_lang::eval;

const K: OcctKernel = OcctKernel;

const BOX: &str = "result = box(20, 20, 10)\n";

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("export_area_miss")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The point after `face at (` in `text`.
fn face_point(text: &str) -> [f64; 3] {
    let (_, rest) = text
        .split_once("face at (")
        .unwrap_or_else(|| panic!("no face position in: {text}"));
    let (inner, _) = rest.split_once(')').unwrap();
    let v: Vec<f64> = inner.split(", ").map(|n| n.parse().unwrap()).collect();
    [v[0], v[1], v[2]]
}

#[test]
fn a_mesh_whose_face_misses_is_an_export_error_that_names_the_face() {
    let m = eval(&K, BOX).unwrap();
    let d = dir("miss");
    for name in ["part.stl", "part.3mf", "part.png"] {
        let path = d.join(name);
        inject_mesh_area_miss(1);
        let r = export_to(&K, m.result(), &path, Layout::Single(View::Iso), true);
        inject_mesh_area_miss(0);
        let Err(text) = r else {
            panic!("{name}: the export succeeded");
        };
        assert!(text.contains("does not cover"), "{name}: {text}");
        assert!(text.contains("its triangles have area"), "{name}: {text}");
        let p = face_point(&text);
        assert!(
            (0.0..=20.0).contains(&p[0])
                && (0.0..=20.0).contains(&p[1])
                && (0.0..=10.0).contains(&p[2]),
            "{name}: {p:?}: {text}"
        );
        assert!(!path.exists(), "{name}: a file was written");
    }
}

/// Without the hook the same exports work.
#[test]
fn a_good_mesh_exports() {
    let m = eval(&K, BOX).unwrap();
    let d = dir("good");
    for name in ["part.stl", "part.3mf", "part.png"] {
        let path = d.join(name);
        export_to(&K, m.result(), &path, Layout::Single(View::Iso), true)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(path.exists(), "{name}");
    }
}
