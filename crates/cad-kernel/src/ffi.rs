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

        /// `op`: 0 = union, 1 = difference, 2 = intersection.
        fn boolean_op(a: &Shape, b: &Shape, op: u8) -> Result<UniquePtr<Shape>>;

        fn solid_count(s: &Shape) -> Result<usize>;
        fn metrics(s: &Shape) -> Result<RawMetrics>;
        fn volume(s: &Shape) -> Result<f64>;
        fn is_valid(s: &Shape) -> Result<bool>;
    }
}
