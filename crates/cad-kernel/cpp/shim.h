// C++ side of the OCCT binding. Every function catches OCCT exceptions
// (Standard_Failure) and rethrows them as std::runtime_error, which cxx
// turns into Result::Err on the Rust side.
#pragma once

#include <array>
#include <memory>
#include <string>
#include <vector>

#include <NCollection_DataMap.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <TopoDS_Shape.hxx>

#include "rust/cxx.h"

#include <cstddef>
#include <cstdint>

namespace cadai {

// Tags of faces and edges: sub-shape (compared with IsSame) -> sorted tag list.
using TagMap = NCollection_DataMap<TopoDS_Shape, std::vector<std::string>,
                                   TopTools_ShapeMapHasher>;

struct Shape {
  TopoDS_Shape shape;
  TagMap tags;
  // The self-intersection check of the op that made this shape did not finish
  // (time budget spent) or did not run (helix sweep).
  bool self_check_skipped = false;
  // The BRepCheck_Analyzer verdict `checked_valid` on `checked`. It holds for
  // `shape` only while both are equal (same TShape, location, orientation).
  mutable TopoDS_Shape checked;
  mutable bool checked_valid = false;
};

struct RawMetrics;
struct RawSub;

std::unique_ptr<Shape> make_box(double dx, double dy, double dz);
std::unique_ptr<Shape> make_cylinder(double r, double h);
std::unique_ptr<Shape> make_sphere(double r);
std::unique_ptr<Shape> make_cone(double r1, double r2, double h);

std::unique_ptr<Shape> translate(const Shape &s, double dx, double dy,
                                 double dz);
std::unique_ptr<Shape> rotate(const Shape &s, double ox, double oy, double oz,
                              double ax, double ay, double az,
                              double angle_rad);
std::unique_ptr<Shape> mirror(const Shape &s, double ox, double oy, double oz,
                              double nx, double ny, double nz);

// op: 0 = union, 1 = difference, 2 = intersection. Every face the boolean made
// or changed must triangulate.
std::unique_ptr<Shape> boolean_op(const Shape &a, const Shape &b,
                                  std::uint8_t op);
// boolean_op run with a fuzzy value (0: off), in glue mode (BOPAlgo_GlueShift),
// or with every closed face of both operands split along its seam first; the
// face check only with `mesh_check`.
std::unique_ptr<Shape> boolean_retry(const Shape &a, const Shape &b,
                                     std::uint8_t op, double fuzzy, bool glue,
                                     bool split_seams, bool mesh_check);
// Volume of the General Fuse common of `a` and `b` (0 if empty), with no check
// and no face merging: the overlap check of a cut compares it with the volume
// the cut removed. It is a check, not a boolean of the model, so it does not
// count in test_boolean_runs.
double common_volume(const Shape &a, const Shape &b);

// Shapes collected for one multi-operand boolean.
struct ShapeList {
  std::vector<Shape> items;
};

std::unique_ptr<ShapeList> shape_list_new();
void shape_list_push(ShapeList &list, const Shape &s);
// Union of every shape of `list` in one General Fuse run: the first shape is
// the argument, the others are the tools.
std::unique_ptr<Shape> union_all(const ShapeList &list);

std::size_t solid_count(const Shape &s);
RawMetrics metrics(const Shape &s);
double volume(const Shape &s);
// Surface area as in metrics, with `face_budget` Gauss-Kronrod rules per face.
double area_with_budget(const Shape &s, std::int64_t face_budget);
bool is_valid(const Shape &s);
// Number of BRepCheck_Analyzer runs in this process.
std::uint64_t analyzer_runs();
// Largest tolerance of an edge or a vertex.
double shape_max_tolerance(const Shape &s);
bool shape_self_check_skipped(const Shape &s);
void set_self_check_budget(double seconds);
void set_self_check_stall(double seconds);
void set_self_check_burn(double seconds);

std::unique_ptr<Shape> tagged(const Shape &s, rust::Str tag);
// Faces (faces = true) or non-degenerated edges, in TopExp::MapShapes order.
rust::Vec<RawSub> sub_shapes(const Shape &s, bool faces);
// Point and unit tangent at both ends of the edge at `index` in the sub_shapes
// edge list, in the curve parameter direction: [x, y, z, tx, ty, tz] twice.
rust::Vec<double> edge_ends(const Shape &s, std::size_t index);
// How the faces meet along each edge of the sub_shapes edge list: 0 sharp,
// 1 seam (closed on one face, no other face), 2 smooth (G1 within 1e-5 rad).
rust::Vec<std::uint8_t> edge_joins(const Shape &s);
// Concavity of each edge of the sub_shapes edge list between its two faces:
// 1 convex, 2 concave, 0 other (seam, smooth, one face, or no answer).
rust::Vec<std::uint8_t> edge_concavity(const Shape &s);
// Angle in degrees between the outward normals of the two faces of each edge of the
// sub_shapes edge list, at the middle of the edge; -1 for an edge without two faces
// or without normals there.
rust::Vec<double> edge_bends(const Shape &s);
// Vertices where two different faces touch with the same outward normal (within
// 1e-3 rad) and no edge at the vertex joins them smoothly (G1): a cylinder whose
// side touches a plane face only at that vertex, or a sharp edge whose angle
// fades to zero there. [x, y, z] per vertex. With `by_normals`, an edge whose
// faces' normals agree within 1e-3 rad along it also counts as smooth (an
// approximated fillet seam).
rust::Vec<double> tangent_contacts(const Shape &s, bool by_normals);

// Sharp edges (indices into the `sub_shapes` edge list) where a round ends: an edge of
// two faces that are neither `rounds` nor `open` faces (indices into the `sub_shapes`
// face list), with a vertex on a round face.
rust::Vec<std::size_t> round_end_edges(const Shape &s,
                                       rust::Slice<const std::size_t> rounds,
                                       rust::Slice<const std::size_t> open);

// Vertices where a convex and a concave edge end along one line (directions within
// 10 degrees): a plate side tangent or nearly tangent to a boss wall, so the plate
// top edge runs on into the plate/boss edge. A fillet cannot change from convex to
// concave. [x, y, z] per vertex.
rust::Vec<double> tangent_junctions(const Shape &s);

// Sorted indices (into the sub_shapes face list) of the faces that share an
// edge with the face at `index`, without that face.
rust::Vec<std::size_t> face_neighbours(const Shape &s, std::size_t index);

// Sorted indices (into the sub_shapes edge list) of the non-degenerated edges
// that bound the face at `index`.
rust::Vec<std::size_t> face_edges(const Shape &s, std::size_t index);

// Pairs of the given edges (indices into the sub_shapes edge list) that bound one
// face, do not touch, are less than `max` apart, and have that face between their
// closest points: [a, b, distance] per pair.
rust::Vec<double> narrow_gaps(const Shape &s,
                              rust::Slice<const std::size_t> edges,
                              double max);

// Faces at the ends of the given edges (indices into the sub_shapes edge list) that
// hold the end vertex but not the edge, and are less than `max` wide there: the
// distance from the vertex to the face edges that do not touch it.
// [edge, face (index into the sub_shapes face list), width] per face and end.
rust::Vec<double> end_ledges(const Shape &s,
                             rust::Slice<const std::size_t> edges, double max);

// Walls at the open ends of the chains of the given edges (indices into the sub_shapes
// edge list): at a vertex that only one given edge touches and where no other edge
// continues it tangentially, the faces that hold the vertex but none of the given
// edges. [face (index into the sub_shapes face list), x, y, z] per face and vertex.
rust::Vec<double> end_walls(const Shape &s, rust::Slice<const std::size_t> edges);

// Corners between two of the given convex edges (indices into the sub_shapes edge
// list) where the fillet that ends rounds at a wall cannot make the two rounds meet:
// [x, y, z, upright] per corner; upright is 1 when the edge below the corner is square
// to both edges (a corner of an extruded sketch), else 0.
rust::Vec<double> blocked_corners(const Shape &s,
                                  rust::Slice<const std::size_t> edges);

// Faces that hold one of the given edges (indices into the sub_shapes edge list) and
// are less than `max` wide across it: the smallest distance from the points at 1/4,
// 1/2 and 3/4 of the edge to the face edges that share no vertex with it.
// [edge, face (index into the sub_shapes face list), width, x, y, z] per edge and
// face; (x, y, z) is the midpoint of that gap.
rust::Vec<double> side_widths(const Shape &s,
                              rust::Slice<const std::size_t> edges,
                              double max);

// Fillet (chamfer = false, size = radius) or symmetric chamfer (size =
// distance) of the edges with the given indices into the sub_shapes edge
// list. The new faces and their edges get `tag` unless it is empty.
std::unique_ptr<Shape> edge_feature(const Shape &s,
                                    rust::Slice<const std::size_t> edges,
                                    double size, bool chamfer, rust::Str tag);

// Fillet of the edges `edges` and their tangent continuations with `radius`,
// but with `relief` on those of them listed in `relieved`; such an edge changes
// to `radius` toward an end where another edge continues it. The result is valid,
// can be triangulated and has no tolerance above 1e-3 (or that of `s`, when
// larger). When OCCT cannot close a corner, or closes it with edges loose by up
// to a quarter of the radius, returns null and fills `corner` with its point
// [x, y, z] and `meeting` with the rounded edges that end there (indices into
// the sub_shapes edge list).
std::unique_ptr<Shape> fillet_relieved(const Shape &s,
                                       rust::Slice<const std::size_t> edges,
                                       double radius,
                                       rust::Slice<const std::size_t> relieved,
                                       double relief, rust::Str tag,
                                       rust::Vec<double> &corner,
                                       rust::Vec<std::size_t> &meeting);

struct RawPlane;
struct RawSegment;

// Planar face bounded by the closed path from `start` through `segments`, in
// plane coordinates. The caller checks finiteness, distinct points,
// non-collinear arcs and closure.
std::unique_ptr<Shape> make_profile(const RawPlane &plane,
                                    std::array<double, 2> start,
                                    rust::Slice<const RawSegment> segments);
// Unit direction [u, v] at the end of the spline segment `seg` from `start`, in
// plane coordinates.
rust::Vec<double> spline_end_direction(std::array<double, 2> start,
                                       const RawSegment &seg);
// Points [u0, v0, u1, v1, ...] of the spline segment `seg` from `start` at the
// parameters i/n of its range, i = 1..n-1, in plane coordinates.
rust::Vec<double> spline_samples(std::array<double, 2> start,
                                 const RawSegment &seg, std::uint32_t n);
// Growth body of a rib along the open path from `start` through `segments`:
// the section across the path is `thickness` wide at the path and
// `thickness + 2 * depth * tan_draft` wide at `depth` along the plane
// direction `dir`, moved along the path without turning. A solid.
std::unique_ptr<Shape> rib_body(const RawPlane &plane,
                                std::array<double, 2> start,
                                rust::Slice<const RawSegment> segments,
                                std::array<double, 2> dir, double depth,
                                double thickness, double tan_draft);
// The solid of `s` at `index` (no tags).
std::unique_ptr<Shape> solid_at(const Shape &s, std::size_t index);
std::unique_ptr<Shape> make_circle_profile(const RawPlane &plane,
                                           std::array<double, 2> center,
                                           double radius);
// Planar elliptic face centred at `center`: semi-axis `rx` along the local x
// axis turned `angle_deg` degrees, `ry` across it. Equal semi-axes give a
// circle. The caller checks both semi-axes are positive.
std::unique_ptr<Shape> make_ellipse_profile(const RawPlane &plane,
                                            std::array<double, 2> center,
                                            double rx, double ry,
                                            double angle_deg);
// Copy of the planar face at `index` in the sub_shapes face list of `s`, with
// the orientation it has in `s`; no tags. Rejects a non-planar face.
std::unique_ptr<Shape> face_profile(const Shape &s, std::size_t index);
// The planar face grown (distance > 0) or shrunk (distance < 0) in its plane,
// round (`round`) or sharp joins; holes move the other way. Rejects an offset
// that leaves no area or several regions. The caller checks the distance is
// finite and non-zero.
std::unique_ptr<Shape> offset_profile(const Shape &profile, double distance,
                                      bool round);
// Union (op 0), difference (1) or common (2) of two profiles on one plane, with
// the normal of `a`: one face, or a compound of one face per separate region.
// Rejects a result with no area.
std::unique_ptr<Shape> profile_boolean(const Shape &a, const Shape &b,
                                       std::uint8_t op);
// Corner points of a planar face, flattened x, y, z: vertices where two edges
// meet with a break in direction, in a fixed order.
rust::Vec<double> profile_corners(const Shape &profile);
// The planar face with the corners at these indices into profile_corners
// rounded with `radius`. Rejects a radius that does not fit.
std::unique_ptr<Shape> fillet_profile(const Shape &profile, double radius,
                                      rust::Slice<const std::size_t> corners);
// Prism of a planar face along (dx, dy, dz).
std::unique_ptr<Shape> extrude(const Shape &profile, double dx, double dy,
                               double dz);
// Solid of revolution of a planar face about the axis through `origin` along
// `axis` (unit length not required). Rejects an axis outside the profile plane
// and a profile that crosses the axis. The caller checks the inputs are finite,
// the axis non-zero and the angle in range.
std::unique_ptr<Shape> revolve(const Shape &profile,
                               std::array<double, 3> origin,
                               std::array<double, 3> axis, double angle_rad);

struct RawPathSegment;

// Largest distance from `point` to the edges of `s`, from 1024 samples per
// edge.
double farthest_distance(const Shape &s, std::array<double, 3> point);

// Minimum distance between a part of `a` and a part of `b`. Kind 0: the whole
// shape; 1: the face, 2: the edge with that index into the sub_shapes list.
double min_distance(const Shape &a, std::uint8_t a_kind, std::size_t a_index,
                    const Shape &b, std::uint8_t b_kind, std::size_t b_index);

// A vertex at `point`.
std::unique_ptr<Shape> make_vertex(std::array<double, 3> point);

// Solid swept by a planar face along the open path from `start` through
// `path` (lines and three-point arcs, global coordinates): corrected Frenet
// frame, holes swept and cut on their own. No tags. The caller checks the
// points, tangent joins and bend radii.
std::unique_ptr<Shape> sweep(const Shape &profile,
                             std::array<double, 3> start,
                             rust::Slice<const RawPathSegment> path);

// Number of inner boundaries (holes) of a planar face.
std::size_t profile_holes(const Shape &profile);

// Smallest and largest (p - origin) . dir over 1024 samples per edge of `s`.
std::array<double, 2> extent(const Shape &s, std::array<double, 3> origin,
                             std::array<double, 3> dir);

// Sections of a loft, collected one by one (outer wires of planar faces).
struct LoftSections {
  bool ruled;
  std::vector<TopoDS_Shape> wires;
};

std::unique_ptr<LoftSections> loft_new(bool ruled);
void loft_push(LoftSections &l, const Shape &profile);
// Solid through the collected sections (BRepOffsetAPI_ThruSections). No tags.
std::unique_ptr<Shape> loft_build(const LoftSections &l);

// Thick solid of `s` with walls `thickness` inward from its faces; the faces
// with the given indices into the sub_shapes face list are removed (open).
// Faces of the result that neither are nor come from (history: modified)
// faces of `s` — the inner walls — and their edges get `tag` unless it is
// empty.
std::unique_ptr<Shape> shell(const Shape &s,
                             rust::Slice<const std::size_t> faces,
                             double thickness, rust::Str tag);

// Per face of the sub_shapes face list: the radius if the face is a convex
// round (a cylinder, the tube of a torus or a sphere with the material
// inside), else 0.
rust::Vec<double> convex_round_radii(const Shape &s);

// `s` with the faces at the given indices into the sub_shapes face list tilted
// by `angle_rad` toward the unit `pull` direction about the neutral plane
// (origin, unit normal). The drafted faces (and the tangent faces OCCT drafts
// with them) and their edges get `tag` unless it is empty.
std::unique_ptr<Shape> draft(const Shape &s,
                             rust::Slice<const std::size_t> faces,
                             double angle_rad, std::array<double, 3> origin,
                             std::array<double, 3> normal,
                             std::array<double, 3> pull, rust::Str tag);

struct RawMesh;

// STEP file of the shape (AP214, mm). The caller checks the directory.
void export_step(const Shape &s, rust::Str path);
// Shape of a STEP file; a compound of only one solid becomes that solid. No tags.
std::unique_ptr<Shape> import_step(rust::Str path);
// Triangulation of a copy of `s` with linear deflection `tolerance` and
// angular deflection `angle` (rad); triangles wind outward. The caller checks
// both.
RawMesh mesh(const Shape &s, double tolerance, double angle);
// As `mesh`, one mesh per solid of `s`; a shape without a solid gives one mesh
// of all its faces.
rust::Vec<RawMesh> mesh_solids(const Shape &s, double tolerance, double angle);
// As `mesh` (angle 0.3 rad), one mesh per face of `s`, in the order of
// `sub_shapes(s, true)`.
rust::Vec<RawMesh> face_meshes(const Shape &s, double tolerance);
struct RawLines;
struct RawPart;
// Edge polylines of the triangulation `mesh` makes: seams and degenerated
// edges left out.
RawLines edge_lines(const Shape &s, double tolerance);
// `mesh` and `edge_lines` from one triangulation.
RawPart mesh_with_edges(const Shape &s, double tolerance, double angle);

// The time window of this thread: long operations stop `seconds` after
// deadline_open. deadline_close ends it and drops its recorded hit.
void deadline_open(double seconds);
void deadline_close();
bool deadline_is_open();
// The message of the first operation stopped in the window ("" if none); the
// next call returns "".
rust::String deadline_take_hit();
// Opens a probe inside the open window: each long operation gets at most
// `call_limit_seconds`, its stop is not the window's hit, and after one stop
// every further long operation fails at once. False (nothing opened) without a
// window or inside another probe.
bool deadline_probe_open(double call_limit_seconds);
// True when a long operation was stopped in the open probe.
bool deadline_probe_stopped();
// Clears the stop of the open probe: its next long operation gets the full call
// limit again.
void deadline_probe_unstop();
// True when the open window has run out.
bool deadline_window_spent();
void deadline_probe_close();
// Opens an overtime trial in a spent window: each long operation gets
// `seconds` from the start of its call, as in a probe. False (nothing changes) without a window, in a
// probe or overtime trial, or while the window has time left.
bool deadline_overtime_open(double seconds);
// Ends the overtime trial; the window is spent again.
void deadline_overtime_close();
// The limit of the open window in seconds; 0 without one.
double deadline_limit();
// Test hook: call number `nth` (1 = the next) of the long operation `op`
// spins inside its guard.
void test_inject_hang(rust::Str op, std::size_t nth);
// Test hook: call number `nth` (1 = the next) of the long operation `op`
// spins inside its guard, and the time window ends as that call starts.
void test_inject_window_end(rust::Str op, std::size_t nth);
// Test hook: as test_inject_window_end, and every later call of `op` spins
// too.
void test_inject_window_end_repeat(rust::Str op, std::size_t nth);
// Test hook: call number `nth` (1 = the next) of the long operation `op`
// spins inside its guard, and the open probe gives it a call limit of 50 ms.
void test_inject_probe_stop(rust::Str op, std::size_t nth);
// Test hook: the next call of the long operation `op` holds its thread at a
// place outside the catch scope of its deadline guard until a stop attempt of
// the watchdog reaches it there: before the scope (`enter`) or after it. The
// call spins inside the guard, or throws an OCCT exception (`failure`).
void test_inject_stop_at(rust::Str op, bool enter, bool failure);
// Test hook: watchdog threads of the deadline guards that have not ended, in
// this process.
std::uint64_t test_live_watchdogs();
// Test hook: calls of the long operation `op` whose body started on this
// thread, inside a window or not; a call refused by a spent window does not
// count.
std::uint64_t test_long_calls(rust::Str op);
// Test hook: attempts to stop a long operation, on every thread, that were
// refused because the thread was in system code that can hold a lock.
std::uint64_t test_refused_stops();
// Test hook: General Fuse runs of the solid union, difference and intersection
// on this thread; the booleans inside other operations (shell, rounds) do not
// count.
std::uint64_t test_boolean_runs();
// Test hook: Gauss-Kronrod rules of the area and volume integrals on this
// thread, one per 15-point rule on one interval.
std::uint64_t test_integration_rules();
// Test hook: surface points and face classifications of the tight bounding
// box on this thread.
std::uint64_t test_bbox_evaluations();
// Test hook: draft builds that started on this thread; one `draft` may take
// several.
std::uint64_t test_draft_builds();
// Test hook: two different faces or edges of `s` cross or touch away from their
// shared boundaries. No time budget. A report of one face against itself does
// not count: OCCT gives it also for a three-sided corner patch that is flat to
// 12 degrees (crates/cad-lang/tests/oracle/crossing_faces.py).
bool test_self_intersects(const Shape &s);
// Test hook: triangulation runs of the face check of fillet and chamfer results
// on this thread, and the faces in them.
std::uint64_t test_mesh_check_runs();
std::uint64_t test_mesh_check_faces();
// Test hook: the face check of the next `results` fillet or chamfer results on
// this thread reports a face the feature made.
void test_inject_unmeshable(std::size_t results);
// Test hooks: the same for the face check of union, difference and intersection
// results (the faces the boolean made or changed).
std::uint64_t test_boolean_mesh_check_runs();
std::uint64_t test_boolean_mesh_check_faces();
// Test hook: BRepMesh runs of the face checks of features and booleans on this
// thread, one per deflection tried.
std::uint64_t test_check_meshings();
void test_inject_unmeshable_boolean(std::size_t results);
// Test hook: the next `runs` triangulation runs on this thread that test
// whether each face's triangles cover it see them with twice their area.
void test_inject_mesh_area_miss(std::size_t runs);
// Test hook: the next `faces` invalid faces of profile booleans on this thread
// whose boundary touches itself are not split into simple wires.
void test_inject_unsplit_profile(std::size_t faces);
// Test hook: the next call of the long operation `op` enters and leaves OCCT
// error-handler scopes (OCC_CATCH_SIGNALS) in an endless loop.
void test_inject_scope_loop(rust::Str op);
// Test hook: the next call of the long operation `op` throws and catches an
// OCCT exception in an endless loop.
void test_inject_throw_loop(rust::Str op);
// Test hook: the next call of the long operation `op` waits inside a function
// that the allocator calls, until 3 stop attempts were refused, and then spins.
void test_inject_allocator_wait(rust::Str op);
// Test hook: true when the last stop of this thread jumped out of that wait.
// Clears the flag.
bool test_stopped_in_allocator();
// Test hook: calls `from` to `to` (1 = the next, `to` excluded) of the long
// operation `op` sleep `seconds` inside their guard.
void test_inject_stall(rust::Str op, std::size_t from, std::size_t to,
                       double seconds);
// Test hook: the next shell fallback (in any thread) that builds a fillet
// waits before it until test_release_shell_fillet.
void test_hold_shell_fillet();
// Test hook: true while a shell fallback waits at that hold.
bool test_shell_fillet_held();
// Test hook: ends the wait of the held shell fallback.
void test_release_shell_fillet();
// Test hook: true when a thread holds the lock of the fillet, chamfer and
// shell builds.
bool test_edge_feature_locked();
// Test hook: the next `results` profile booleans on this thread see every
// merged result, and every repair of it, as one with another area.
void test_inject_profile_area_change(std::size_t results);
// True when the time limits that no caller set never run out: the env var
// CADAI_LIFT_TIME_LIMITS=1, or this thread's override (set_limits_lifted).
bool limits_lifted();
// This thread's override of limits_lifted: -1 none, 0 off, 1 on.
void set_limits_lifted(std::int8_t mode);

// Test hook: calls a virtual method through a null handle inside guarded().
void test_null_handle_deref();
// True when OSD::SetSignal installed OCCT's signal handlers in this process.
bool signal_handlers_installed();

// Linked OCCT: complete version, "1"/"0" for the cadai patch marker, TKernel library path.
rust::Vec<rust::String> occt_info();

} // namespace cadai
