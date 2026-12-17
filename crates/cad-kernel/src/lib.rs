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

/// Operations a geometry kernel provides. Every constructive operation validates its result.
pub trait Kernel {
    type Shape;

    /// Axis-aligned box with one corner at the origin and size `dx × dy × dz`.
    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<Self::Shape, KernelError>;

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

    fn volume(&self, shape: &OcctShape) -> Result<f64, KernelError> {
        ffi::bridge::volume(shape.inner()).map_err(|e| occt_err("volume".into(), e, ""))
    }

    fn is_valid(&self, shape: &OcctShape) -> Result<bool, KernelError> {
        ffi::bridge::is_valid(shape.inner()).map_err(|e| occt_err("is_valid".into(), e, ""))
    }
}
