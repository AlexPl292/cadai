//! cxx bridge to the C++ shim in `cpp/shim.cpp`.
//!
//! Every function returns `Result`: cxx catches the `std::runtime_error` that the
//! shim throws for any OCCT exception, so no exception crosses into Rust.

#[cxx::bridge(namespace = "cadai")]
pub(crate) mod bridge {
    unsafe extern "C++" {
        include!("cad-kernel/cpp/shim.h");

        type Shape;

        fn make_box(dx: f64, dy: f64, dz: f64) -> Result<UniquePtr<Shape>>;
        fn volume(s: &Shape) -> Result<f64>;
        fn is_valid(s: &Shape) -> Result<bool>;
    }
}
