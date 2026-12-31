//! cxx bridge to the C++ shim in `cpp/shim.cpp`.
//!
//! Every function returns `Result`: cxx catches the `std::runtime_error` that the
//! shim throws for any OCCT exception, so no exception crosses into Rust.

#[cxx::bridge(namespace = "cadai")]
pub(crate) mod bridge {
    /// Flat metrics record filled by the shim.
    struct RawMetrics {
        valid: bool,
        volume: f64,
        area: f64,
        bbox_min: [f64; 3],
        bbox_max: [f64; 3],
        solids: usize,
        faces: usize,
        edges: usize,
        vertices: usize,
        plane: usize,
        cylinder: usize,
        cone: usize,
        sphere: usize,
        torus: usize,
        spline: usize,
        other: usize,
    }

    /// Descriptor of one face or edge. `kind` indexes `KINDS` in `ffi.rs`; `radius` is NaN
    /// when the geometry has none.
    struct RawSub {
        kind: u8,
        tags: Vec<String>,
        center: [f64; 3],
        size: f64,
        radius: f64,
        normal: [f64; 3],
        has_normal: bool,
        direction: [f64; 3],
        has_direction: bool,
        axis: [f64; 3],
        has_axis: bool,
        origin: [f64; 3],
        has_origin: bool,
        bbox_min: [f64; 3],
        bbox_max: [f64; 3],
    }

    /// Sketch plane; local y = normal × x_dir. Both directions are unit and perpendicular.
    struct RawPlane {
        origin: [f64; 3],
        x_dir: [f64; 3],
        normal: [f64; 3],
    }

    /// Piece of a profile path to `to`. `kind`: 0 line, 1 three-point arc (`through` holds
    /// the middle point), 2 interpolating spline (`through` holds the inner points,
    /// flattened [u, v, u, v, ...]; `tangents` the start and end directions
    /// [u0, v0, u1, v1] when `has_tangents`).
    struct RawSegment {
        kind: u8,
        through: Vec<f64>,
        to: [f64; 2],
        tangents: [f64; 4],
        has_tangents: bool,
    }

    /// Piece of a 3D sweep path to `to`. `kind`: 0 line, 1 three-point arc through
    /// `through` (unused for a line), 2 helix about the +Z axis through `through` with
    /// `helix` = [pitch, height, radius, 1 right-hand or -1 left-hand].
    struct RawPathSegment {
        kind: u8,
        through: [f64; 3],
        to: [f64; 3],
        helix: [f64; 4],
    }

    /// Flat mesh: `positions` holds x, y, z per point; `triangles` three point indices per
    /// triangle, wound outward.
    struct RawMesh {
        positions: Vec<f64>,
        triangles: Vec<u32>,
    }

    /// Polylines: `points` holds x, y, z per point; `counts` the point count of each
    /// polyline, in order.
    struct RawLines {
        points: Vec<f64>,
        counts: Vec<u32>,
    }

    /// A mesh and its edge polylines from one triangulation.
    struct RawPart {
        mesh: RawMesh,
        lines: RawLines,
    }

    unsafe extern "C++" {
        include!("cad-kernel/cpp/shim.h");

        type Shape;

        fn make_box(dx: f64, dy: f64, dz: f64) -> Result<UniquePtr<Shape>>;
        fn make_cylinder(r: f64, h: f64) -> Result<UniquePtr<Shape>>;
        fn make_sphere(r: f64) -> Result<UniquePtr<Shape>>;
        fn make_cone(r1: f64, r2: f64, h: f64) -> Result<UniquePtr<Shape>>;

        fn translate(s: &Shape, dx: f64, dy: f64, dz: f64) -> Result<UniquePtr<Shape>>;
        #[allow(clippy::too_many_arguments)]
        fn rotate(
            s: &Shape,
            ox: f64,
            oy: f64,
            oz: f64,
            ax: f64,
            ay: f64,
            az: f64,
            angle_rad: f64,
        ) -> Result<UniquePtr<Shape>>;
        /// Mirror about the plane through (ox, oy, oz) with normal (nx, ny, nz).
        #[allow(clippy::too_many_arguments)]
        fn mirror(
            s: &Shape,
            ox: f64,
            oy: f64,
            oz: f64,
            nx: f64,
            ny: f64,
            nz: f64,
        ) -> Result<UniquePtr<Shape>>;

        /// `op`: 0 = union, 1 = difference, 2 = intersection.
        fn boolean_op(a: &Shape, b: &Shape, op: u8) -> Result<UniquePtr<Shape>>;

        /// `boolean_op` with a fuzzy value (0: off), in glue mode, or with every closed
        /// face of both operands split along its seam first. `mesh_check`: the faces the
        /// boolean made or changed must triangulate (`boolean_op` always checks them).
        fn boolean_retry(
            a: &Shape,
            b: &Shape,
            op: u8,
            fuzzy: f64,
            glue: bool,
            split_seams: bool,
            mesh_check: bool,
        ) -> Result<UniquePtr<Shape>>;

        /// Volume of the intersection of `a` and `b` (0 if empty), with no check of it.
        fn common_volume(a: &Shape, b: &Shape) -> Result<f64>;

        /// Shapes collected for `union_all`.
        type ShapeList;
        fn shape_list_new() -> UniquePtr<ShapeList>;
        fn shape_list_push(list: Pin<&mut ShapeList>, s: &Shape);
        /// Union of every shape of `list` in one boolean run.
        fn union_all(list: &ShapeList) -> Result<UniquePtr<Shape>>;

        fn solid_count(s: &Shape) -> Result<usize>;
        fn metrics(s: &Shape) -> Result<RawMetrics>;
        fn volume(s: &Shape) -> Result<f64>;
        fn area_with_budget(s: &Shape, face_budget: i64) -> Result<f64>;
        fn is_valid(s: &Shape) -> Result<bool>;
        /// Number of `BRepCheck_Analyzer` runs in this process.
        fn analyzer_runs() -> u64;
        /// Largest tolerance of an edge or a vertex.
        fn shape_max_tolerance(s: &Shape) -> Result<f64>;
        /// The self-intersection check of the op that made `s` did not finish or not run.
        fn shape_self_check_skipped(s: &Shape) -> bool;
        /// Budget in seconds of this thread's self-intersection checks; negative: default.
        fn set_self_check_budget(seconds: f64);
        /// Seconds this thread's self-intersection checks sleep at their first progress
        /// poll; 0: none.
        fn set_self_check_stall(seconds: f64);
        /// Seconds of CPU time this thread's self-intersection checks spin at their first
        /// progress poll; 0: none.
        fn set_self_check_burn(seconds: f64);

        fn tagged(s: &Shape, tag: &str) -> Result<UniquePtr<Shape>>;
        /// Faces (`faces = true`) or non-degenerated edges.
        fn sub_shapes(s: &Shape, faces: bool) -> Result<Vec<RawSub>>;
        /// Point and unit tangent at the first and the last parameter of the edge at this
        /// index into the `sub_shapes` edge list: [x, y, z, tx, ty, tz] twice.
        fn edge_ends(s: &Shape, index: usize) -> Result<Vec<f64>>;
        /// Per edge of the `sub_shapes` edge list: 0 sharp, 1 seam, 2 smooth (G1).
        fn edge_joins(s: &Shape) -> Result<Vec<u8>>;
        /// Per edge of the `sub_shapes` edge list: 1 convex, 2 concave, 0 other (seam,
        /// smooth, free or unknown).
        fn edge_concavity(s: &Shape) -> Result<Vec<u8>>;
        /// Per edge of the `sub_shapes` edge list: the angle in degrees between the
        /// outward normals of its two faces at the middle of the edge; −1 for an edge
        /// without two faces or without normals there.
        fn edge_bends(s: &Shape) -> Result<Vec<f64>>;
        /// Vertices where two faces touch with the same normal without a smooth edge
        /// between them there: [x, y, z, nx, ny, nz, kind_a, radius_a, kind_b, radius_b,
        /// face_a, face_b] per vertex. n = the shared outward normal; kind 0 other, 1 plane,
        /// 2 convex cylinder, 3 concave cylinder (radius set only for a cylinder); face = index
        /// into the `sub_shapes` face list.
        /// With `by_normals`, an edge whose faces' normals agree within 1e-3 rad along it
        /// also joins them smoothly (an approximated fillet seam).
        fn tangent_contacts(s: &Shape, by_normals: bool) -> Result<Vec<f64>>;
        /// Sharp edges (indices into the `sub_shapes` edge list) with a vertex on one of
        /// the `rounds` faces, not on a round or an `open` face (face indices into the
        /// `sub_shapes` face list).
        fn round_end_edges(s: &Shape, rounds: &[usize], open: &[usize]) -> Result<Vec<usize>>;
        /// Vertices where a convex edge continues a concave edge (directions within 10°):
        /// [x, y, z, flush] per vertex; flush is 1 when two faces at the junction are
        /// planes on one plane with opposite normals (a cut flush with an outer face), else 0.
        fn tangent_junctions(s: &Shape) -> Result<Vec<f64>>;
        /// Sorted indices into the `sub_shapes` face list of the faces that share an edge
        /// with the face at `index`, without that face.
        fn face_neighbours(s: &Shape, index: usize) -> Result<Vec<usize>>;
        /// Sorted indices into the `sub_shapes` edge list of the edges that bound the face
        /// at `index` (degenerated edges left out).
        fn face_edges(s: &Shape, index: usize) -> Result<Vec<usize>>;
        /// Pairs of the edges `edges` (indices into the `sub_shapes` edge list) that bound
        /// one face, do not touch, are less than `max` apart and have that face between
        /// their closest points: [a, b, distance] per pair.
        fn narrow_gaps(s: &Shape, edges: &[usize], max: f64) -> Result<Vec<f64>>;
        /// Faces at the ends of the edges `edges` (indices into the `sub_shapes` edge list)
        /// that hold the end vertex but not the edge and are less than `max` wide there
        /// (distance from the vertex to the face edges that do not touch it):
        /// [edge, face, width] per face and end.
        fn end_ledges(s: &Shape, edges: &[usize], max: f64) -> Result<Vec<f64>>;
        /// Walls at the open ends of the chains of the edges `edges` (indices into the
        /// `sub_shapes` edge list): faces at a vertex that only one of the edges touches,
        /// with no edge continuing it tangentially, that hold none of the edges:
        /// [face, x, y, z] per face and vertex.
        fn end_walls(s: &Shape, edges: &[usize]) -> Result<Vec<f64>>;
        /// Corners between two of the convex edges `edges` (indices into the `sub_shapes`
        /// edge list) where the fillet that ends rounds at a wall cannot make the two
        /// rounds meet: [x, y, z, upright (0 or 1)] per corner.
        fn blocked_corners(s: &Shape, edges: &[usize]) -> Result<Vec<f64>>;
        /// Faces that hold one of the edges `edges` (indices into the `sub_shapes` edge
        /// list) and are less than `max` wide across it (smallest distance from the points
        /// at 1/4, 1/2 and 3/4 of the edge to the face edges that share no vertex with it):
        /// [edge, face, width, x, y, z] per edge and face, (x, y, z) = midpoint of that gap.
        fn side_widths(s: &Shape, edges: &[usize], max: f64) -> Result<Vec<f64>>;

        /// Fillet (`chamfer = false`, `size` = radius) or symmetric chamfer (`size` =
        /// distance) of the edges with these indices into the `sub_shapes` edge list.
        fn edge_feature(
            s: &Shape,
            edges: &[usize],
            size: f64,
            chamfer: bool,
            tag: &str,
        ) -> Result<UniquePtr<Shape>>;
        /// Fillet with `radius`, and with `relief` on the edges `relieved`. Null when OCCT
        /// cannot close a corner: `corner` is then its point and `meeting` the rounded edges
        /// that end there.
        #[allow(clippy::too_many_arguments)]
        fn fillet_relieved(
            s: &Shape,
            edges: &[usize],
            radius: f64,
            relieved: &[usize],
            relief: f64,
            tag: &str,
            corner: &mut Vec<f64>,
            meeting: &mut Vec<usize>,
        ) -> Result<UniquePtr<Shape>>;

        /// Planar face bounded by the closed path; errors on self-intersection or zero area.
        fn make_profile(
            plane: &RawPlane,
            start: [f64; 2],
            segments: &[RawSegment],
        ) -> Result<UniquePtr<Shape>>;
        /// Unit end direction [u, v] of the spline segment `seg` (kind 2) from `start`.
        fn spline_end_direction(start: [f64; 2], seg: &RawSegment) -> Result<Vec<f64>>;
        /// Points [u0, v0, u1, v1, ...] of the spline segment `seg` (kind 2) from `start` at
        /// the parameters i/n, i = 1..n-1.
        fn spline_samples(start: [f64; 2], seg: &RawSegment, n: u32) -> Result<Vec<f64>>;
        /// Rib growth body along an open path (see `Kernel::rib_body`).
        fn rib_body(
            plane: &RawPlane,
            start: [f64; 2],
            segments: &[RawSegment],
            dir: [f64; 2],
            depth: f64,
            thickness: f64,
            tan_draft: f64,
        ) -> Result<UniquePtr<Shape>>;
        /// The solid at this index (no tags).
        fn solid_at(s: &Shape, index: usize) -> Result<UniquePtr<Shape>>;
        fn make_circle_profile(
            plane: &RawPlane,
            center: [f64; 2],
            radius: f64,
        ) -> Result<UniquePtr<Shape>>;
        fn make_ellipse_profile(
            plane: &RawPlane,
            center: [f64; 2],
            rx: f64,
            ry: f64,
            angle_deg: f64,
        ) -> Result<UniquePtr<Shape>>;
        /// Copy of the planar face at this index into the `sub_shapes` face list.
        fn face_profile(s: &Shape, index: usize) -> Result<UniquePtr<Shape>>;
        /// Planar face grown or shrunk in its plane; errors when no area or several
        /// regions remain.
        fn offset_profile(profile: &Shape, distance: f64, round: bool) -> Result<UniquePtr<Shape>>;
        /// Boolean of two profiles on one plane (op 0 union, 1 difference, 2 common): one
        /// face, or a compound of one face per separate region; errors when no area remains.
        fn profile_boolean(a: &Shape, b: &Shape, op: u8) -> Result<UniquePtr<Shape>>;
        /// Corner points of a planar face, flattened [x, y, z, x, y, z, ...].
        fn profile_corners(profile: &Shape) -> Result<Vec<f64>>;
        /// Planar face with the corners at these indices into `profile_corners` rounded.
        fn fillet_profile(
            profile: &Shape,
            radius: f64,
            corners: &[usize],
        ) -> Result<UniquePtr<Shape>>;
        /// Prism of a planar face along the vector.
        fn extrude(profile: &Shape, dx: f64, dy: f64, dz: f64) -> Result<UniquePtr<Shape>>;
        /// Solid of revolution of a planar face; errors when the axis is off the profile
        /// plane or the profile crosses it.
        fn revolve(
            profile: &Shape,
            origin: [f64; 3],
            axis: [f64; 3],
            angle_rad: f64,
        ) -> Result<UniquePtr<Shape>>;
        /// Largest distance from `point` to the edges of `s` (sampled).
        fn farthest_distance(s: &Shape, point: [f64; 3]) -> Result<f64>;
        /// Minimum distance between parts of two shapes (kind 0 whole, 1 face, 2 edge).
        fn min_distance(
            a: &Shape,
            a_kind: u8,
            a_index: usize,
            b: &Shape,
            b_kind: u8,
            b_index: usize,
        ) -> Result<f64>;
        /// A vertex at `point`.
        fn make_vertex(point: [f64; 3]) -> Result<UniquePtr<Shape>>;
        /// Solid swept by a planar face along the path from `start`; holes stay holes.
        fn sweep(
            profile: &Shape,
            start: [f64; 3],
            path: &[RawPathSegment],
        ) -> Result<UniquePtr<Shape>>;
        /// Number of holes of a planar face.
        fn profile_holes(profile: &Shape) -> Result<usize>;
        /// Smallest and largest `(p − origin) · dir` over the sampled edges of `s`.
        fn extent(s: &Shape, origin: [f64; 3], dir: [f64; 3]) -> Result<[f64; 2]>;

        type LoftSections;
        /// Empty list of loft sections.
        fn loft_new(ruled: bool) -> UniquePtr<LoftSections>;
        /// Appends the outer wire of a planar face.
        fn loft_push(l: Pin<&mut LoftSections>, profile: &Shape) -> Result<()>;
        /// Solid through the sections, in order.
        fn loft_build(l: &LoftSections) -> Result<UniquePtr<Shape>>;
        /// Inward thick solid of `s` with the faces at these indices into the `sub_shapes`
        /// face list removed; new faces and their edges get `tag` unless it is empty.
        fn shell(s: &Shape, faces: &[usize], thickness: f64, tag: &str)
            -> Result<UniquePtr<Shape>>;
        /// Per face of the `sub_shapes` face list: the radius if the face is a convex round
        /// (a cylinder, the tube of a torus or a sphere with the material inside), else 0.
        fn convex_round_radii(s: &Shape) -> Result<Vec<f64>>;
        /// Draft of the faces at these indices into the `sub_shapes` face list about the
        /// neutral plane (origin, unit normal) toward the unit pull direction; drafted faces
        /// and their edges get `tag` unless it is empty.
        fn draft(
            s: &Shape,
            faces: &[usize],
            angle_rad: f64,
            origin: [f64; 3],
            normal: [f64; 3],
            pull: [f64; 3],
            tag: &str,
        ) -> Result<UniquePtr<Shape>>;

        fn export_step(s: &Shape, path: &str) -> Result<()>;
        fn import_step(path: &str) -> Result<UniquePtr<Shape>>;
        fn mesh(s: &Shape, tolerance: f64, angle: f64) -> Result<RawMesh>;
        fn mesh_solids(s: &Shape, tolerance: f64, angle: f64) -> Result<Vec<RawMesh>>;
        fn face_meshes(s: &Shape, tolerance: f64) -> Result<Vec<RawMesh>>;
        fn edge_lines(s: &Shape, tolerance: f64) -> Result<RawLines>;
        fn mesh_with_edges(s: &Shape, tolerance: f64, angle: f64) -> Result<RawPart>;

        fn deadline_open(seconds: f64);
        fn deadline_close();
        fn deadline_is_open() -> bool;
        fn deadline_take_hit() -> String;
        fn deadline_probe_open(call_limit_seconds: f64) -> bool;
        fn deadline_probe_stopped() -> bool;
        fn deadline_probe_unstop();
        fn deadline_window_spent() -> bool;
        fn deadline_probe_close();
        fn deadline_overtime_open(seconds: f64) -> bool;
        fn deadline_overtime_close();
        fn deadline_limit() -> f64;
        fn test_inject_hang(op: &str, nth: usize);
        fn test_inject_window_end(op: &str, nth: usize);
        fn test_inject_window_end_repeat(op: &str, nth: usize);
        fn test_inject_probe_stop(op: &str, nth: usize);
        fn test_inject_stop_at(op: &str, enter: bool, failure: bool);
        fn test_live_watchdogs() -> u64;
        fn test_long_calls(op: &str) -> u64;
        fn test_refused_stops() -> u64;
        fn test_boolean_runs() -> u64;
        fn test_integration_rules() -> u64;
        fn test_bbox_evaluations() -> u64;
        fn test_draft_builds() -> u64;
        fn test_self_intersects(s: &Shape) -> Result<bool>;
        fn test_mesh_check_runs() -> u64;
        fn test_mesh_check_faces() -> u64;
        fn test_inject_unmeshable(results: usize);
        fn test_boolean_mesh_check_runs() -> u64;
        fn test_boolean_mesh_check_faces() -> u64;
        fn test_check_meshings() -> u64;
        fn test_inject_unmeshable_boolean(results: usize);
        fn test_inject_mesh_area_miss(runs: usize);
        fn test_inject_unsplit_profile(faces: usize);
        fn test_inject_scope_loop(op: &str);
        fn test_inject_throw_loop(op: &str);
        fn test_inject_allocator_wait(op: &str);
        fn test_stopped_in_allocator() -> bool;
        fn test_inject_stall(op: &str, from: usize, to: usize, seconds: f64);
        fn test_hold_shell_fillet();
        fn test_shell_fillet_held() -> bool;
        fn test_release_shell_fillet();
        fn test_edge_feature_locked() -> bool;
        fn test_inject_profile_area_change(results: usize);
        fn limits_lifted() -> bool;
        fn set_limits_lifted(mode: i8);

        fn test_null_handle_deref() -> Result<()>;
        fn signal_handlers_installed() -> bool;

        /// Linked OCCT: [complete version, "1" if patched else "0", TKernel library path].
        fn occt_info() -> Vec<String>;
    }
}

/// `RawSub::kind` code → kind; the shim uses the same order.
pub(crate) const KINDS: [crate::GeomKind; 10] = [
    crate::GeomKind::Plane,
    crate::GeomKind::Cylinder,
    crate::GeomKind::Cone,
    crate::GeomKind::Sphere,
    crate::GeomKind::Torus,
    crate::GeomKind::Line,
    crate::GeomKind::Circle,
    crate::GeomKind::Ellipse,
    crate::GeomKind::Spline,
    crate::GeomKind::Other,
];
