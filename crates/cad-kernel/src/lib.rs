//! Geometry kernel: the `Kernel` trait and its OCCT implementation.

use std::fmt;

mod ffi;

/// A failed kernel operation. The message is written for an LLM reader.
#[derive(Debug, Clone, PartialEq)]
pub struct KernelError {
    /// The kernel operation that failed, with its arguments.
    pub op: String,
    /// What went wrong and what to try.
    pub message: String,
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} failed: {}", self.op, self.message)
    }
}

impl std::error::Error for KernelError {}

/// Axis-aligned bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// Number of faces per underlying surface type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaceTypeCounts {
    pub plane: usize,
    pub cylinder: usize,
    pub cone: usize,
    pub sphere: usize,
    pub torus: usize,
    /// Bezier and B-spline surfaces.
    pub spline: usize,
    /// Surfaces of revolution and extrusion, offset and other surfaces.
    pub other: usize,
}

/// Measured properties of a shape. Topology counts are of distinct sub-shapes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub valid: bool,
    pub volume: f64,
    pub area: f64,
    pub bbox: BBox,
    pub solids: usize,
    pub faces: usize,
    pub edges: usize,
    pub vertices: usize,
    pub face_types: FaceTypeCounts,
}

/// Operations a geometry kernel provides. Every constructive operation validates its result.
///
/// Placement: a box has one corner at the origin; a cylinder and a cone stand on the plane
/// z = 0 with the Z axis as their axis; a sphere is centered at the origin.
pub trait Kernel {
    type Shape;

    /// Axis-aligned box with one corner at the origin and size `dx × dy × dz`.
    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<Self::Shape, KernelError>;

    /// Cylinder of `radius` from z = 0 to z = `height`.
    fn make_cylinder(&self, radius: f64, height: f64) -> Result<Self::Shape, KernelError>;

    /// Sphere of `radius` centered at the origin.
    fn make_sphere(&self, radius: f64) -> Result<Self::Shape, KernelError>;

    /// Cone (or frustum) with `radius_bottom` at z = 0 and `radius_top` at z = `height`.
    /// One radius may be 0 (pointed cone); equal radii are a cylinder and are rejected.
    fn make_cone(
        &self,
        radius_bottom: f64,
        radius_top: f64,
        height: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Copy of `shape` moved by `offset`.
    fn translate(&self, shape: &Self::Shape, offset: [f64; 3]) -> Result<Self::Shape, KernelError>;

    /// Copy of `shape` rotated by `angle_deg` degrees (right-hand rule) about the axis
    /// through `origin` with direction `axis`.
    fn rotate(
        &self,
        shape: &Self::Shape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// `a ∪ b`.
    fn union(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// `a − b`. An empty result is an error.
    fn difference(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// `a ∩ b`. An empty result is an error.
    fn intersection(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// Volume, area, bounding box, topology counts and validity.
    fn metrics(&self, shape: &Self::Shape) -> Result<Metrics, KernelError>;

    /// Volume of the shape (mass properties).
    fn volume(&self, shape: &Self::Shape) -> Result<f64, KernelError>;

    /// `true` if the shape passes the kernel's topology and geometry check.
    fn is_valid(&self, shape: &Self::Shape) -> Result<bool, KernelError>;
}

/// Kernel backed by OpenCASCADE.
#[derive(Debug, Default, Clone, Copy)]
pub struct OcctKernel;

/// A shape owned by the OCCT kernel. Never null.
pub struct OcctShape(cxx::UniquePtr<ffi::bridge::Shape>);

impl OcctShape {
    fn inner(&self) -> &ffi::bridge::Shape {
        self.0
            .as_ref()
            .expect("OcctShape is constructed only from a non-null pointer")
    }
}

fn occt_err(op: String, e: cxx::Exception, hint: &str) -> KernelError {
    let mut message = format!("OCCT raised {}.", e.what());
    if !hint.is_empty() {
        message.push(' ');
        message.push_str(hint);
    }
    KernelError { op, message }
}

impl OcctKernel {
    /// Wraps a freshly built shape; rejects a null or invalid result.
    fn checked(
        &self,
        op: String,
        ptr: cxx::UniquePtr<ffi::bridge::Shape>,
    ) -> Result<OcctShape, KernelError> {
        if ptr.is_null() {
            return Err(KernelError {
                op,
                message: "OCCT returned no shape".into(),
            });
        }
        let shape = OcctShape(ptr);
        let valid = self.is_valid(&shape).map_err(|e| KernelError {
            op: op.clone(),
            message: format!("validity check of the result failed: {}", e.message),
        })?;
        if !valid {
            return Err(KernelError {
                op,
                message: "the result fails BRepCheck_Analyzer (invalid topology or geometry)"
                    .into(),
            });
        }
        Ok(shape)
    }
}

impl Kernel for OcctKernel {
    type Shape = OcctShape;

    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<OcctShape, KernelError> {
        let op = format!("make_box({dx}, {dy}, {dz})");
        // OCCT accepts negative sizes and builds the box toward -X/-Y/-Z; the contract here is
        // a size, so reject them. Sizes near zero reach OCCT, which raises Standard_DomainError.
        for (name, v) in [("dx", dx), ("dy", dy), ("dz", dz)] {
            if !v.is_finite() || v < 0.0 {
                return Err(KernelError {
                    op,
                    message: format!(
                        "{name} = {v} is not a valid size. Every size must be a positive finite \
                         number; to place a box elsewhere, translate it."
                    ),
                });
            }
        }
        match ffi::bridge::make_box(dx, dy, dz) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(
                op,
                e,
                "Every size must be positive and larger than 1e-7 (Precision::Confusion).",
            )),
        }
    }

    fn make_cylinder(&self, _radius: f64, _height: f64) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn make_sphere(&self, _radius: f64) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn make_cone(
        &self,
        _radius_bottom: f64,
        _radius_top: f64,
        _height: f64,
    ) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn translate(&self, _shape: &OcctShape, _offset: [f64; 3]) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn rotate(
        &self,
        _shape: &OcctShape,
        _origin: [f64; 3],
        _axis: [f64; 3],
        _angle_deg: f64,
    ) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn union(&self, _a: &OcctShape, _b: &OcctShape) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn difference(&self, _a: &OcctShape, _b: &OcctShape) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn intersection(&self, _a: &OcctShape, _b: &OcctShape) -> Result<OcctShape, KernelError> {
        todo!()
    }

    fn metrics(&self, _shape: &OcctShape) -> Result<Metrics, KernelError> {
        todo!()
    }

    fn volume(&self, shape: &OcctShape) -> Result<f64, KernelError> {
        ffi::bridge::volume(shape.inner()).map_err(|e| occt_err("volume".into(), e, ""))
    }

    fn is_valid(&self, shape: &OcctShape) -> Result<bool, KernelError> {
        ffi::bridge::is_valid(shape.inner()).map_err(|e| occt_err("is_valid".into(), e, ""))
    }
}
