// C++ side of the OCCT binding. Every function catches OCCT exceptions
// (Standard_Failure) and rethrows them as std::runtime_error, which cxx
// turns into Result::Err on the Rust side.
#pragma once

#include <memory>

#include <TopoDS_Shape.hxx>

namespace cadai {

struct Shape {
  TopoDS_Shape shape;
};

std::unique_ptr<Shape> make_box(double dx, double dy, double dz);
double volume(const Shape &s);
bool is_valid(const Shape &s);

} // namespace cadai
