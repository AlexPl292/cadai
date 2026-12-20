//! T161 acceptance checks: 3MF package written by `write_3mf` from `mesh_solids`.
//!
//! Provenance of expected values: analytic, written next to each value.
//! The readers below follow the published formats, not cadai's writer:
//! - ZIP: PKWARE APPNOTE 6.3.x (end of central directory, central directory headers, local
//!   headers; method 0 stored, 8 deflate), CRC-32 checked with `crc32fast`.
//! - OPC: ECMA-376 part 2 (`[Content_Types].xml`, `_rels/.rels`).
//! - 3MF core spec 1.3: `model` with `unit`, `resources/object/mesh/vertices|triangles`,
//!   `build/item`; §4.1: a `model` object mesh is manifold and oriented.
//!
//! Mesh volume bound: the mesh lies within the deflection `d` of the surface, so
//! |V_mesh − V| ≤ A·d (A = surface area).

use std::collections::HashMap;
use std::f64::consts::PI;
use std::io::Read;
use std::path::{Path, PathBuf};

use cad_kernel::export::write_3mf;
use cad_kernel::{Kernel, Mesh, OcctKernel, OcctShape};

const K: OcctKernel = OcctKernel;
/// Linear deflection for the mesh checks, mm.
const TOL: f64 = 0.01;

const CORE_NS: &str = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02";
const MODEL_REL: &str = "http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel";
const MODEL_CT: &str = "application/vnd.ms-package.3dmanufacturing-3dmodel+xml";

fn out_dir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-t161-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn u16_at(b: &[u8], o: usize) -> usize {
    u16::from_le_bytes([b[o], b[o + 1]]) as usize
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

/// Entries of a ZIP file by name, read through the central directory.
fn unzip(bytes: &[u8]) -> HashMap<String, Vec<u8>> {
    let eocd = (0..=bytes.len() - 22)
        .rev()
        .find(|&i| u32_at(bytes, i) == 0x0605_4b50)
        .expect("end of central directory record");
    let count = u16_at(bytes, eocd + 10);
    let mut at = u32_at(bytes, eocd + 16) as usize;
    let mut out = HashMap::new();
    for _ in 0..count {
        assert_eq!(u32_at(bytes, at), 0x0201_4b50, "central directory header");
        let method = u16_at(bytes, at + 10);
        let crc = u32_at(bytes, at + 16);
        let csize = u32_at(bytes, at + 20) as usize;
        let usize_ = u32_at(bytes, at + 24) as usize;
        let n = u16_at(bytes, at + 28);
        let m = u16_at(bytes, at + 30);
        let k = u16_at(bytes, at + 32);
        let local = u32_at(bytes, at + 42) as usize;
        let name = String::from_utf8(bytes[at + 46..at + 46 + n].to_vec()).unwrap();
        at += 46 + n + m + k;

        assert_eq!(u32_at(bytes, local), 0x0403_4b50, "{name}: local header");
        let ln = u16_at(bytes, local + 26);
        let lm = u16_at(bytes, local + 28);
        let start = local + 30 + ln + lm;
        let raw = &bytes[start..start + csize];
        let data = match method {
            0 => raw.to_vec(),
            8 => {
                let mut v = Vec::new();
                flate2::read::DeflateDecoder::new(raw)
                    .read_to_end(&mut v)
                    .unwrap();
                v
            }
            other => panic!("{name}: compression method {other} is not stored or deflate"),
        };
        assert_eq!(data.len(), usize_, "{name}: uncompressed size");
        assert_eq!(crc32fast::hash(&data), crc, "{name}: CRC-32");
        out.insert(name, data);
    }
    out
}

/// Attribute `key` of the XML start tag `tag` (text from `<name` to `>`).
fn attr(tag: &str, key: &str) -> Option<String> {
    let pat = format!(" {key}=\"");
    let i = tag.find(&pat)? + pat.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].to_string())
}

/// Every start tag `<name ...>` in `xml`.
fn tags<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("<{name}");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        let end = after.find('>').unwrap();
        if after.starts_with([' ', '>', '/', '\n', '\t', '\r']) {
            out.push(&rest[i..i + open.len() + end + 1]);
        }
        rest = &after[end..];
    }
    out
}

/// One `<object>` of a 3MF model.
struct Object {
    id: String,
    kind: Option<String>,
    vertices: Vec<[f64; 3]>,
    triangles: Vec<[usize; 3]>,
}

impl Object {
    /// Divergence theorem: V = Σ v0 · (v1 × v2) / 6.
    fn volume(&self) -> f64 {
        self.triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| self.vertices[i]);
                let x = [
                    b[1] * c[2] - b[2] * c[1],
                    b[2] * c[0] - b[0] * c[2],
                    b[0] * c[1] - b[1] * c[0],
                ];
                (a[0] * x[0] + a[1] * x[1] + a[2] * x[2]) / 6.0
            })
            .sum()
    }

    fn bbox(&self) -> ([f64; 3], [f64; 3]) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for v in &self.vertices {
            for i in 0..3 {
                lo[i] = lo[i].min(v[i]);
                hi[i] = hi[i].max(v[i]);
            }
        }
        (lo, hi)
    }

    /// Every directed edge appears once and its reverse once (3MF core §4.1).
    fn assert_closed_and_oriented(&self, what: &str) {
        let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
        for t in &self.triangles {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                assert_ne!(a, b, "{what}: degenerate triangle {t:?}");
                *seen.entry((a, b)).or_default() += 1;
            }
        }
        for (&(a, b), &n) in &seen {
            assert_eq!(n, 1, "{what}: directed edge {a}->{b} used {n} times");
            assert_eq!(
                seen.get(&(b, a)),
                Some(&1),
                "{what}: edge {a}->{b} has no opposite edge (open mesh)"
            );
        }
    }
}

/// Parsed 3MF package.
struct Package {
    model: String,
    objects: Vec<Object>,
    items: Vec<String>,
}

fn read_3mf(path: &Path) -> Package {
    let files = unzip(&std::fs::read(path).unwrap());
    let text = |name: &str| {
        String::from_utf8(
            files
                .get(name)
                .unwrap_or_else(|| panic!("package part {name} missing; has {:?}", files.keys()))
                .clone(),
        )
        .unwrap()
    };

    let ct = text("[Content_Types].xml");
    let defaults = tags(&ct, "Default");
    assert!(
        defaults
            .iter()
            .any(|d| attr(d, "Extension").as_deref() == Some("model")
                && attr(d, "ContentType").as_deref() == Some(MODEL_CT))
            || tags(&ct, "Override").iter().any(|o| {
                attr(o, "PartName").as_deref() == Some("/3D/3dmodel.model")
                    && attr(o, "ContentType").as_deref() == Some(MODEL_CT)
            }),
        "content type of the model part:\n{ct}"
    );
    assert!(
        defaults
            .iter()
            .any(|d| attr(d, "Extension").as_deref() == Some("rels")),
        "content type of .rels:\n{ct}"
    );

    let rels = text("_rels/.rels");
    let rel = tags(&rels, "Relationship")
        .into_iter()
        .find(|r| attr(r, "Type").as_deref() == Some(MODEL_REL))
        .unwrap_or_else(|| panic!("no 3D model relationship:\n{rels}"));
    let target = attr(rel, "Target").unwrap();
    let model = text(target.trim_start_matches('/'));

    let mut objects = Vec::new();
    let mut rest = model.as_str();
    while let Some(i) = rest.find("<object ") {
        let end = rest[i..].find("</object>").expect("closed object") + i;
        let body = &rest[i..end];
        let head = tags(body, "object")[0];
        let vertices = tags(body, "vertex")
            .iter()
            .map(|v| ["x", "y", "z"].map(|k| attr(v, k).unwrap().parse::<f64>().unwrap()))
            .collect::<Vec<_>>();
        let triangles = tags(body, "triangle")
            .iter()
            .map(|t| ["v1", "v2", "v3"].map(|k| attr(t, k).unwrap().parse::<usize>().unwrap()))
            .collect::<Vec<_>>();
        for t in &triangles {
            assert!(t.iter().all(|&i| i < vertices.len()), "index in range");
        }
        objects.push(Object {
            id: attr(head, "id").unwrap(),
            kind: attr(head, "type"),
            vertices,
            triangles,
        });
        rest = &rest[end..];
    }
    let items = tags(&model, "item")
        .iter()
        .map(|t| attr(t, "objectid").unwrap())
        .collect();
    Package {
        model,
        objects,
        items,
    }
}

fn assert_model_header(p: &Package) {
    let head = tags(&p.model, "model")[0];
    assert_eq!(attr(head, "unit").as_deref(), Some("millimeter"), "{head}");
    assert_eq!(attr(head, "xmlns").as_deref(), Some(CORE_NS), "{head}");
    for o in &p.objects {
        assert!(
            matches!(o.kind.as_deref(), None | Some("model")),
            "object {} type {:?}",
            o.id,
            o.kind
        );
    }
    let mut ids: Vec<&String> = p.objects.iter().map(|o| &o.id).collect();
    let mut items: Vec<&String> = p.items.iter().collect();
    ids.sort();
    items.sort();
    assert_eq!(ids, items, "one build item per object");
}

fn assert_box(what: &str, o: &Object, lo: [f64; 3], hi: [f64; 3], volume: f64, area: f64) {
    o.assert_closed_and_oriented(what);
    let v = o.volume();
    assert!(
        (v - volume).abs() <= area * TOL,
        "{what}: mesh volume {v}, expected {volume} ± {}",
        area * TOL
    );
    let (l, h) = o.bbox();
    for i in 0..3 {
        assert!(
            (l[i] - lo[i]).abs() <= TOL,
            "{what}: bbox min {l:?} vs {lo:?}"
        );
        assert!(
            (h[i] - hi[i]).abs() <= TOL,
            "{what}: bbox max {h:?} vs {hi:?}"
        );
    }
}

/// Box 10³ with a through hole of radius 2 along Z at (5, 5).
fn holed_box() -> OcctShape {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let c = K
        .translate(&K.make_cylinder(2.0, 20.0).unwrap(), [5.0, 5.0, -5.0])
        .unwrap();
    K.difference(&b, &c).unwrap()
}

#[test]
fn one_solid_is_one_closed_object_in_millimetres() {
    let shape = holed_box();
    let meshes = K.mesh_solids(&shape, TOL).expect("mesh_solids");
    assert_eq!(meshes.len(), 1, "one solid, one mesh");
    let path = out_dir("one").join("holed.3mf");
    write_3mf(&meshes, &path).expect("write_3mf");
    let p = read_3mf(&path);
    assert_model_header(&p);
    assert_eq!(p.objects.len(), 1);
    // analytic: V = 10^3 − π·2²·10, A = 600 − 2π·2² + 2π·2·10 = 600 + 32π,
    // bbox [0,0,0]–[10,10,10].
    assert_box(
        "holed box",
        &p.objects[0],
        [0.0; 3],
        [10.0; 3],
        1000.0 - 40.0 * PI,
        600.0 + 32.0 * PI,
    );
}

#[test]
fn two_solids_are_two_objects() {
    let a = K.make_box(10.0, 10.0, 10.0).unwrap();
    let b = K
        .translate(&K.make_box(5.0, 5.0, 5.0).unwrap(), [20.0, 0.0, 0.0])
        .unwrap();
    let shape = K.union(&a, &b).expect("union of two separate boxes");
    let meshes = K.mesh_solids(&shape, TOL).expect("mesh_solids");
    assert_eq!(meshes.len(), 2, "two solids, two meshes");
    let path = out_dir("two").join("two.3mf");
    write_3mf(&meshes, &path).expect("write_3mf");
    let p = read_3mf(&path);
    assert_model_header(&p);
    assert_eq!(p.objects.len(), 2, "one object per solid");
    let mut objs: Vec<&Object> = p.objects.iter().collect();
    objs.sort_by(|x, y| x.volume().total_cmp(&y.volume()));
    // analytic: box 5³ at x 20..25: V 125, A 150; box 10³: V 1000, A 600.
    assert_box(
        "small box",
        objs[0],
        [20.0, 0.0, 0.0],
        [25.0, 5.0, 5.0],
        125.0,
        150.0,
    );
    assert_box("big box", objs[1], [0.0; 3], [10.0; 3], 1000.0, 600.0);
}

#[test]
fn empty_list_is_an_error_and_writes_nothing() {
    let path = out_dir("empty").join("none.3mf");
    let e = write_3mf(&[], &path).expect_err("must be an error");
    let text = e.to_string();
    assert!(text.contains("nothing to write"), "{text}");
    assert!(!path.exists(), "no file on error");
}

#[test]
fn missing_directory_is_a_clear_error() {
    let meshes = K.mesh_solids(&holed_box(), TOL).expect("mesh_solids");
    let path = std::env::temp_dir()
        .join(format!("cadai-t161-missing-{}", std::process::id()))
        .join("no-such-dir")
        .join("a.3mf");
    let e = write_3mf(&meshes, &path).expect_err("must be an error");
    let text = e.to_string();
    let dir = path.parent().unwrap().display().to_string();
    for w in [dir.as_str(), "does not exist", "create"] {
        assert!(text.contains(w), "error must contain {w:?}: {text}");
    }
    assert!(!path.exists());
}

// ---------- review checks ----------

/// An open mesh (a tetrahedron without one face) never ends up as a silent open `model`
/// object: either `write_3mf` fails, or every object it wrote is closed (3MF core §4.1).
#[test]
fn open_mesh_is_never_written_as_an_open_model_object() {
    let open = Mesh {
        positions: vec![
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [0.0, 10.0, 0.0],
            [0.0, 0.0, 10.0],
        ],
        triangles: vec![[0, 2, 1], [0, 1, 3], [0, 3, 2]],
    };
    let path = out_dir("open").join("open.3mf");
    match write_3mf(&[open], &path) {
        Err(_) => assert!(!path.exists(), "no file on error"),
        Ok(()) => {
            for o in read_3mf(&path).objects {
                o.assert_closed_and_oriented(&format!("object {}", o.id));
            }
        }
    }
}
