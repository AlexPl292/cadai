//! A kernel wrapper that injects silent wrong results, for tests of the result checks.
//! Not part of the kernel API.
//!
//! [`Faulty`] passes every call to the inner kernel, except the one operation its
//! [`Fault`] names: that one returns a wrong shape and reports success, the way an OCCT
//! boolean or feature sometimes does (a union that drops an operand, a cut that removes
//! nothing, a fillet that returns its input).

use std::path::Path;

use crate::{
    BooleanOp, BooleanRetry, Concavity, DistPart, EdgeEnd, EdgeGap, EdgeJoin, EndLedge, EndWall,
    Kernel, KernelError, Mesh, Metrics, PathSegment, Plane, ProfileOp, RelievedFillet, Segment,
    ShellObstacle, SideWidth, SubShape, TangentContact, TangentJunction,
};

/// The operation that returns a wrong result, and the wrong result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// `union(a, b)` returns a copy of `a`.
    UnionKeepsFirst,
    /// `difference(a, b)` returns a copy of `a`.
    DifferenceKeepsFirst,
    /// `difference(a, b)` returns `a ∪ b`.
    DifferenceAdds,
    /// `difference(a, b)` cuts only the lower half (in z) of `b`'s bounding box: a valid
    /// result that removed too little.
    DifferenceCutsHalf,
    /// `intersection(a, b)` returns a copy of `a`.
    IntersectionKeepsFirst,
    /// `fillet` returns a copy of its input.
    FilletKeepsInput,
    /// `fillet_relieved` with relieved edges returns a copy of its input.
    RelievedFilletKeepsInput,
    /// `fillet` and `fillet_relieved` fail with a kernel error at every radius, as OCCT does
    /// on some inputs on one CPU architecture and not on another (a round over a sliver face).
    FilletFails,
    /// `fillet` and `fillet_relieved` fail with a kernel error at every radius when a
    /// selected convex edge ends against a curved wall ([`Kernel::end_walls`] of that edge
    /// alone), as OCCT does on one CPU architecture and not on another for a pocket rim
    /// that runs into a boss inside the pocket.
    FilletFailsAtCurvedEndWalls,
    /// `chamfer` returns a copy of its input.
    ChamferKeepsInput,
    /// `shell` returns a copy of its input.
    ShellKeepsInput,
    /// `draft` returns a copy of its input.
    DraftKeepsInput,
    /// `offset_profile` returns a copy of its input.
    OffsetProfileKeepsInput,
    /// `extrude` returns a copy of its profile (a face: no solid, zero volume).
    ExtrudeKeepsProfile,
    /// Plain `union(a, b)` returns a copy of `a`; every `boolean_retry` is right.
    PlainUnionKeepsFirst,
    /// Plain `difference(a, b)` fails with a kernel error; every `boolean_retry` is right.
    PlainDifferenceFails,
    /// Plain `intersection(a, b)` returns a copy of `a`; every `boolean_retry` is right.
    PlainIntersectionKeepsFirst,
    /// Every boolean fails with a kernel error, except a `boolean_retry` in glue mode.
    BooleansFailUnlessGlue,
    /// Every boolean fails with a kernel error, except a `boolean_retry` with split seams.
    BooleansFailUnlessSplitSeams,
    /// Plain booleans are right; a `boolean_retry` in glue mode returns a copy of `a`, and
    /// every other `boolean_retry` fails with a kernel error.
    GlueRetryKeepsFirst,
    /// `make_sphere` panics: shows that a statement with a sphere does not reach the kernel.
    SpherePanics,
    /// Every boolean, plain and `boolean_retry`, returns no solid, as OCCT sometimes does for
    /// a union of two valid solids: the kernel error of an empty result.
    BooleansEmpty,
}

/// `inner` with the operation of `fault` returning a wrong shape.
pub struct Faulty<K> {
    pub inner: K,
    pub fault: Fault,
}

impl<K: Kernel> Faulty<K> {
    fn copy(&self, s: &K::Shape) -> Result<K::Shape, KernelError> {
        self.inner.translate(s, [0.0, 0.0, 0.0])
    }

    fn is(&self, fault: Fault) -> bool {
        self.fault == fault
    }

    /// The kernel error of an injected failure of `op`.
    fn failed(op: &str) -> KernelError {
        KernelError {
            op: op.to_string(),
            message: "boolean algorithm failed (injected fault)".to_string(),
        }
    }

    /// The kernel error of an injected fillet failure.
    fn fillet_failed() -> KernelError {
        KernelError {
            op: "fillet".to_string(),
            message: "BRepFilletAPI_MakeFillet failed (injected fault)".to_string(),
        }
    }

    /// Whether the fillet of `edges` fails by the fault: always for `FilletFails`; for
    /// `FilletFailsAtCurvedEndWalls` when one of `edges` is convex and ends against a curved
    /// face that holds its end vertex but not the edge (the end walls of the edge alone).
    fn fillet_fails(&self, shape: &K::Shape, edges: &[usize]) -> Result<bool, KernelError> {
        if self.is(Fault::FilletFails) {
            return Ok(true);
        }
        if !self.is(Fault::FilletFailsAtCurvedEndWalls) {
            return Ok(false);
        }
        let concavity = self.inner.edge_concavity(shape)?;
        let faces = self.inner.faces(shape)?;
        for &i in edges {
            if concavity.get(i) != Some(&Some(Concavity::Convex)) {
                continue;
            }
            let walls = self.inner.end_walls(shape, &[i])?;
            if walls
                .iter()
                .any(|w| faces.get(w.face).is_some_and(|f| f.radius.is_some()))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The lower half (in z) of `b`'s bounding box, cut from `b`.
    fn lower_half(&self, b: &K::Shape) -> Result<K::Shape, KernelError> {
        let m = self.inner.metrics(b)?.bbox;
        let size = |i: usize| m.max[i] - m.min[i];
        let half = self.inner.make_box(size(0), size(1), size(2) / 2.0)?;
        let half = self.inner.translate(&half, m.min)?;
        self.inner.intersection(b, &half)
    }

    /// An injected failure of every boolean, unless the run is the retry the fault allows.
    fn booleans_fail(&self, op: &str, retry: Option<BooleanRetry>) -> Result<(), KernelError> {
        if self.is(Fault::BooleansEmpty) {
            return Err(KernelError::empty_result(op));
        }
        let allowed = match self.fault {
            Fault::BooleansFailUnlessGlue => Some(BooleanRetry::Glue),
            Fault::BooleansFailUnlessSplitSeams => Some(BooleanRetry::SplitSeams),
            _ => return Ok(()),
        };
        if retry == allowed {
            Ok(())
        } else {
            Err(Self::failed(op))
        }
    }
}

impl<K: Kernel> Kernel for Faulty<K> {
    type Shape = K::Shape;

    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<Self::Shape, KernelError> {
        self.inner.make_box(dx, dy, dz)
    }

    fn make_cylinder(&self, radius: f64, height: f64) -> Result<Self::Shape, KernelError> {
        self.inner.make_cylinder(radius, height)
    }

    fn make_sphere(&self, radius: f64) -> Result<Self::Shape, KernelError> {
        assert!(!self.is(Fault::SpherePanics), "make_sphere was called");
        self.inner.make_sphere(radius)
    }

    fn make_cone(
        &self,
        radius_bottom: f64,
        radius_top: f64,
        height: f64,
    ) -> Result<Self::Shape, KernelError> {
        self.inner.make_cone(radius_bottom, radius_top, height)
    }

    fn translate(&self, shape: &Self::Shape, offset: [f64; 3]) -> Result<Self::Shape, KernelError> {
        self.inner.translate(shape, offset)
    }

    fn rotate(
        &self,
        shape: &Self::Shape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<Self::Shape, KernelError> {
        self.inner.rotate(shape, origin, axis, angle_deg)
    }

    fn mirror(
        &self,
        shape: &Self::Shape,
        origin: [f64; 3],
        normal: [f64; 3],
    ) -> Result<Self::Shape, KernelError> {
        self.inner.mirror(shape, origin, normal)
    }

    fn union(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError> {
        self.booleans_fail("union", None)?;
        if self.is(Fault::UnionKeepsFirst) || self.is(Fault::PlainUnionKeepsFirst) {
            return self.copy(a);
        }
        self.inner.union(a, b)
    }

    /// The faults of a plain `union`; a union that keeps its first operand keeps the first
    /// shape.
    fn union_all(&self, shapes: &[&Self::Shape]) -> Result<Self::Shape, KernelError> {
        self.booleans_fail("union", None)?;
        if self.is(Fault::UnionKeepsFirst) || self.is(Fault::PlainUnionKeepsFirst) {
            if let Some(first) = shapes.first() {
                return self.copy(first);
            }
        }
        self.inner.union_all(shapes)
    }

    fn difference(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError> {
        self.booleans_fail("difference", None)?;
        if self.is(Fault::PlainDifferenceFails) {
            return Err(Self::failed("difference"));
        }
        if self.is(Fault::DifferenceKeepsFirst) {
            return self.copy(a);
        }
        if self.is(Fault::DifferenceAdds) {
            return self.inner.union(a, b);
        }
        if self.is(Fault::DifferenceCutsHalf) {
            return self.inner.difference(a, &self.lower_half(b)?);
        }
        self.inner.difference(a, b)
    }

    fn intersection(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError> {
        self.booleans_fail("intersection", None)?;
        if self.is(Fault::IntersectionKeepsFirst) || self.is(Fault::PlainIntersectionKeepsFirst) {
            return self.copy(a);
        }
        self.inner.intersection(a, b)
    }

    /// The inner kernel's measure, unless a fault changes the plain intersection.
    fn common_volume(&self, a: &Self::Shape, b: &Self::Shape) -> Result<f64, KernelError> {
        if self.is(Fault::BooleansEmpty) {
            return Ok(0.0);
        }
        if self.is(Fault::IntersectionKeepsFirst)
            || self.is(Fault::PlainIntersectionKeepsFirst)
            || self.booleans_fail("intersection", None).is_err()
        {
            return self.volume(&self.intersection(a, b)?);
        }
        self.inner.common_volume(a, b)
    }

    /// The faults of the plain call that are not `Plain…` apply to every retry too.
    fn boolean_retry(
        &self,
        op: BooleanOp,
        a: &Self::Shape,
        b: &Self::Shape,
        retry: BooleanRetry,
    ) -> Result<Self::Shape, KernelError> {
        let name = match op {
            BooleanOp::Union => "union",
            BooleanOp::Difference => "difference",
            BooleanOp::Intersection => "intersection",
        };
        self.booleans_fail(name, Some(retry))?;
        if self.is(Fault::GlueRetryKeepsFirst) {
            if retry == BooleanRetry::Glue {
                return self.copy(a);
            }
            return Err(Self::failed(name));
        }
        let keeps_first = match op {
            BooleanOp::Union => self.is(Fault::UnionKeepsFirst),
            BooleanOp::Difference => self.is(Fault::DifferenceKeepsFirst),
            BooleanOp::Intersection => self.is(Fault::IntersectionKeepsFirst),
        };
        if keeps_first {
            return self.copy(a);
        }
        if op == BooleanOp::Difference && self.is(Fault::DifferenceAdds) {
            return self.inner.boolean_retry(BooleanOp::Union, a, b, retry);
        }
        if op == BooleanOp::Difference && self.is(Fault::DifferenceCutsHalf) {
            return self.inner.boolean_retry(op, a, &self.lower_half(b)?, retry);
        }
        self.inner.boolean_retry(op, a, b, retry)
    }

    fn metrics(&self, shape: &Self::Shape) -> Result<Metrics, KernelError> {
        self.inner.metrics(shape)
    }

    fn volume(&self, shape: &Self::Shape) -> Result<f64, KernelError> {
        self.inner.volume(shape)
    }

    fn is_valid(&self, shape: &Self::Shape) -> Result<bool, KernelError> {
        self.inner.is_valid(shape)
    }

    fn max_tolerance(&self, shape: &Self::Shape) -> Result<f64, KernelError> {
        self.inner.max_tolerance(shape)
    }

    fn tagged(&self, shape: &Self::Shape, tag: &str) -> Result<Self::Shape, KernelError> {
        self.inner.tagged(shape, tag)
    }

    fn marked(&self, shape: &Self::Shape, name: &str) -> Result<Self::Shape, KernelError> {
        self.inner.marked(shape, name)
    }

    fn self_check_skipped(&self, shape: &Self::Shape) -> bool {
        self.inner.self_check_skipped(shape)
    }

    fn faces(&self, shape: &Self::Shape) -> Result<Vec<SubShape>, KernelError> {
        self.inner.faces(shape)
    }

    fn edges(&self, shape: &Self::Shape) -> Result<Vec<SubShape>, KernelError> {
        self.inner.edges(shape)
    }

    fn edge_ends(&self, shape: &Self::Shape, edge: usize) -> Result<[EdgeEnd; 2], KernelError> {
        self.inner.edge_ends(shape, edge)
    }

    fn edge_joins(&self, shape: &Self::Shape) -> Result<Vec<EdgeJoin>, KernelError> {
        self.inner.edge_joins(shape)
    }

    fn edge_concavity(&self, shape: &Self::Shape) -> Result<Vec<Option<Concavity>>, KernelError> {
        self.inner.edge_concavity(shape)
    }

    fn edge_bends(&self, shape: &Self::Shape) -> Result<Vec<Option<f64>>, KernelError> {
        self.inner.edge_bends(shape)
    }

    fn tangent_contacts(
        &self,
        shape: &Self::Shape,
        by_normals: bool,
    ) -> Result<Vec<TangentContact>, KernelError> {
        self.inner.tangent_contacts(shape, by_normals)
    }

    fn round_end_edges(
        &self,
        shape: &Self::Shape,
        rounds: &[usize],
        open: &[usize],
    ) -> Result<Vec<usize>, KernelError> {
        self.inner.round_end_edges(shape, rounds, open)
    }

    fn tangent_junctions(&self, shape: &Self::Shape) -> Result<Vec<TangentJunction>, KernelError> {
        self.inner.tangent_junctions(shape)
    }

    fn face_neighbours(&self, shape: &Self::Shape, face: usize) -> Result<Vec<usize>, KernelError> {
        self.inner.face_neighbours(shape, face)
    }

    fn face_edges(&self, shape: &Self::Shape, face: usize) -> Result<Vec<usize>, KernelError> {
        self.inner.face_edges(shape, face)
    }

    fn narrow_gaps(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<EdgeGap>, KernelError> {
        self.inner.narrow_gaps(shape, edges, max)
    }

    fn end_ledges(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<EndLedge>, KernelError> {
        self.inner.end_ledges(shape, edges, max)
    }

    fn end_walls(&self, shape: &Self::Shape, edges: &[usize]) -> Result<Vec<EndWall>, KernelError> {
        self.inner.end_walls(shape, edges)
    }

    fn blocked_corners(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
    ) -> Result<Vec<crate::UnmetCorner>, KernelError> {
        self.inner.blocked_corners(shape, edges)
    }

    fn side_widths(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<SideWidth>, KernelError> {
        self.inner.side_widths(shape, edges, max)
    }

    fn fillet(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        radius: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError> {
        if self.is(Fault::FilletKeepsInput) {
            return self.copy(shape);
        }
        if self.fillet_fails(shape, edges)? {
            return Err(Self::fillet_failed());
        }
        self.inner.fillet(shape, edges, radius, tag)
    }

    fn fillet_relieved(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        radius: f64,
        relieved: &[usize],
        relief: f64,
        tag: &str,
    ) -> Result<RelievedFillet<Self::Shape>, KernelError> {
        if self.is(Fault::FilletKeepsInput)
            || self.is(Fault::RelievedFilletKeepsInput) && !relieved.is_empty()
        {
            return self.copy(shape).map(RelievedFillet::Done);
        }
        if self.fillet_fails(shape, edges)? {
            return Err(Self::fillet_failed());
        }
        self.inner
            .fillet_relieved(shape, edges, radius, relieved, relief, tag)
    }

    fn chamfer(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        distance: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError> {
        if self.is(Fault::ChamferKeepsInput) {
            return self.copy(shape);
        }
        self.inner.chamfer(shape, edges, distance, tag)
    }

    fn make_profile(
        &self,
        plane: &Plane,
        start: [f64; 2],
        segments: &[Segment],
    ) -> Result<Self::Shape, KernelError> {
        self.inner.make_profile(plane, start, segments)
    }

    fn spline_end_direction(&self, from: [f64; 2], seg: &Segment) -> Result<[f64; 2], KernelError> {
        self.inner.spline_end_direction(from, seg)
    }

    fn spline_samples(
        &self,
        from: [f64; 2],
        seg: &Segment,
        n: u32,
    ) -> Result<Vec<[f64; 2]>, KernelError> {
        self.inner.spline_samples(from, seg, n)
    }

    fn rib_body(
        &self,
        plane: &Plane,
        start: [f64; 2],
        path: &[Segment],
        dir: [f64; 2],
        depth: f64,
        thickness: f64,
        draft_deg: f64,
    ) -> Result<Self::Shape, KernelError> {
        self.inner
            .rib_body(plane, start, path, dir, depth, thickness, draft_deg)
    }

    fn solids(&self, shape: &Self::Shape) -> Result<Vec<Self::Shape>, KernelError> {
        self.inner.solids(shape)
    }

    fn make_circle_profile(
        &self,
        plane: &Plane,
        center: [f64; 2],
        radius: f64,
    ) -> Result<Self::Shape, KernelError> {
        self.inner.make_circle_profile(plane, center, radius)
    }

    fn make_ellipse_profile(
        &self,
        plane: &Plane,
        center: [f64; 2],
        rx: f64,
        ry: f64,
        angle_deg: f64,
    ) -> Result<Self::Shape, KernelError> {
        self.inner
            .make_ellipse_profile(plane, center, rx, ry, angle_deg)
    }

    fn face_profile(&self, shape: &Self::Shape, face: usize) -> Result<Self::Shape, KernelError> {
        self.inner.face_profile(shape, face)
    }

    fn offset_profile(
        &self,
        profile: &Self::Shape,
        distance: f64,
        round: bool,
    ) -> Result<Self::Shape, KernelError> {
        if self.is(Fault::OffsetProfileKeepsInput) {
            return self.copy(profile);
        }
        self.inner.offset_profile(profile, distance, round)
    }

    fn profile_boolean(
        &self,
        a: &Self::Shape,
        b: &Self::Shape,
        op: ProfileOp,
    ) -> Result<Self::Shape, KernelError> {
        self.inner.profile_boolean(a, b, op)
    }

    fn profile_corners(&self, profile: &Self::Shape) -> Result<Vec<[f64; 3]>, KernelError> {
        self.inner.profile_corners(profile)
    }

    fn fillet_profile(
        &self,
        profile: &Self::Shape,
        radius: f64,
        corners: &[usize],
    ) -> Result<Self::Shape, KernelError> {
        self.inner.fillet_profile(profile, radius, corners)
    }

    fn extrude(&self, profile: &Self::Shape, vector: [f64; 3]) -> Result<Self::Shape, KernelError> {
        if self.is(Fault::ExtrudeKeepsProfile) {
            return self.copy(profile);
        }
        self.inner.extrude(profile, vector)
    }

    fn revolve(
        &self,
        profile: &Self::Shape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<Self::Shape, KernelError> {
        self.inner.revolve(profile, origin, axis, angle_deg)
    }

    fn farthest_distance(&self, shape: &Self::Shape, point: [f64; 3]) -> Result<f64, KernelError> {
        self.inner.farthest_distance(shape, point)
    }

    fn min_distance(
        &self,
        a: &Self::Shape,
        a_part: DistPart,
        b: &Self::Shape,
        b_part: DistPart,
    ) -> Result<f64, KernelError> {
        self.inner.min_distance(a, a_part, b, b_part)
    }

    fn make_vertex(&self, point: [f64; 3]) -> Result<Self::Shape, KernelError> {
        self.inner.make_vertex(point)
    }

    fn sweep(
        &self,
        profile: &Self::Shape,
        start: [f64; 3],
        path: &[PathSegment],
    ) -> Result<Self::Shape, KernelError> {
        self.inner.sweep(profile, start, path)
    }

    fn profile_holes(&self, profile: &Self::Shape) -> Result<usize, KernelError> {
        self.inner.profile_holes(profile)
    }

    fn extent(
        &self,
        shape: &Self::Shape,
        origin: [f64; 3],
        dir: [f64; 3],
    ) -> Result<[f64; 2], KernelError> {
        self.inner.extent(shape, origin, dir)
    }

    fn loft(&self, profiles: &[&Self::Shape], ruled: bool) -> Result<Self::Shape, KernelError> {
        self.inner.loft(profiles, ruled)
    }

    fn shell(
        &self,
        shape: &Self::Shape,
        faces: &[usize],
        thickness: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError> {
        if self.is(Fault::ShellKeepsInput) {
            return self.copy(shape);
        }
        self.inner.shell(shape, faces, thickness, tag)
    }

    fn shell_obstacle(
        &self,
        shape: &Self::Shape,
        faces: &[usize],
        thickness: f64,
    ) -> Result<Option<ShellObstacle>, KernelError> {
        self.inner.shell_obstacle(shape, faces, thickness)
    }

    fn draft(
        &self,
        shape: &Self::Shape,
        faces: &[usize],
        angle_deg: f64,
        neutral: &Plane,
        pull: [f64; 3],
        tag: &str,
    ) -> Result<Self::Shape, KernelError> {
        if self.is(Fault::DraftKeepsInput) {
            return self.copy(shape);
        }
        self.inner
            .draft(shape, faces, angle_deg, neutral, pull, tag)
    }

    fn export_step(&self, shape: &Self::Shape, path: &Path) -> Result<(), KernelError> {
        self.inner.export_step(shape, path)
    }

    fn import_step(&self, path: &Path) -> Result<Self::Shape, KernelError> {
        self.inner.import_step(path)
    }

    fn mesh_deflected(
        &self,
        shape: &Self::Shape,
        deflection: crate::Deflection,
    ) -> Result<Mesh, KernelError> {
        self.inner.mesh_deflected(shape, deflection)
    }

    fn mesh_solids_deflected(
        &self,
        shape: &Self::Shape,
        deflection: crate::Deflection,
    ) -> Result<Vec<Mesh>, KernelError> {
        self.inner.mesh_solids_deflected(shape, deflection)
    }

    fn face_meshes(&self, shape: &Self::Shape, tolerance: f64) -> Result<Vec<Mesh>, KernelError> {
        self.inner.face_meshes(shape, tolerance)
    }

    fn edge_lines(
        &self,
        shape: &Self::Shape,
        tolerance: f64,
    ) -> Result<Vec<Vec<[f64; 3]>>, KernelError> {
        self.inner.edge_lines(shape, tolerance)
    }

    fn mesh_with_edges_deflected(
        &self,
        shape: &Self::Shape,
        deflection: crate::Deflection,
    ) -> Result<crate::MeshEdges, KernelError> {
        self.inner.mesh_with_edges_deflected(shape, deflection)
    }
}
