// C++ side of the OCCT binding. Every function catches OCCT exceptions
// (Standard_Failure) and rethrows them as std::runtime_error, which cxx
// turns into Result::Err on the Rust side.
#pragma once

#include <memory>

#include <TopoDS_Shape.hxx>

#include <cstddef>
#include <cstdint>

namespace cadai {

struct Shape {
  TopoDS_Shape shape;
};

struct RawMetrics;

std::unique_ptr<Shape> make_box(double dx, double dy, double dz);
std::unique_ptr<Shape> make_cylinder(double r, double h);
std::unique_ptr<Shape> make_sphere(double r);
std::unique_ptr<Shape> make_cone(double r1, double r2, double h);

std::unique_ptr<Shape> translate(const Shape &s, double dx, double dy,
                                 double dz);
std::unique_ptr<Shape> rotate(const Shape &s, double ox, double oy, double oz,
                              double ax, double ay, double az,
                              double angle_rad);

// op: 0 = union, 1 = difference, 2 = intersection.
std::unique_ptr<Shape> boolean_op(const Shape &a, const Shape &b,
                                  std::uint8_t op);

std::size_t solid_count(const Shape &s);
RawMetrics metrics(const Shape &s);
double volume(const Shape &s);
bool is_valid(const Shape &s);

} // namespace cadai
