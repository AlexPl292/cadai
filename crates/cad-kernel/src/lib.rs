//! Geometry kernel: the `Kernel` trait and its OCCT implementation.

use std::fmt;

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

/// A shape owned by the OCCT kernel.
pub struct OcctShape(());

impl Kernel for OcctKernel {
    type Shape = OcctShape;

    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<OcctShape, KernelError> {
        Err(KernelError {
            op: format!("make_box({dx}, {dy}, {dz})"),
            message: "not implemented".into(),
        })
    }

    fn volume(&self, _shape: &OcctShape) -> Result<f64, KernelError> {
        Err(KernelError {
            op: "volume".into(),
            message: "not implemented".into(),
        })
    }

    fn is_valid(&self, _shape: &OcctShape) -> Result<bool, KernelError> {
        Err(KernelError {
            op: "is_valid".into(),
            message: "not implemented".into(),
        })
    }
}
