#include "cad-kernel/cpp/shim.h"

#include <stdexcept>
#include <string>

#include <BRepCheck_Analyzer.hxx>
#include <BRepGProp.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <GProp_GProps.hxx>
#include <Standard_Failure.hxx>

namespace cadai {
namespace {

// Runs `f` and converts any C++ or OCCT exception into std::runtime_error
// with the text "<OCCT exception type>: <message>".
template <typename F> auto guarded(F f) -> decltype(f()) {
  try {
    return f();
  } catch (const Standard_Failure &e) {
    std::string text = e.DynamicType()->Name();
    const char *msg = e.GetMessageString();
    if (msg != nullptr && msg[0] != '\0') {
      text += ": ";
      text += msg;
    }
    throw std::runtime_error(text);
  } catch (const std::exception &e) {
    throw std::runtime_error(std::string("C++ exception: ") + e.what());
  } catch (...) {
    throw std::runtime_error("unknown C++ exception");
  }
}

} // namespace

std::unique_ptr<Shape> make_box(double dx, double dy, double dz) {
  return guarded([&] {
    BRepPrimAPI_MakeBox mk(dx, dy, dz);
    mk.Build();
    if (!mk.IsDone()) {
      throw std::runtime_error("BRepPrimAPI_MakeBox did not finish");
    }
    return std::make_unique<Shape>(Shape{mk.Shape()});
  });
}

double volume(const Shape &s) {
  return guarded([&] {
    GProp_GProps props;
    BRepGProp::VolumeProperties(s.shape, props);
    return props.Mass();
  });
}

bool is_valid(const Shape &s) {
  return guarded([&] {
    if (s.shape.IsNull()) {
      return false;
    }
    BRepCheck_Analyzer analyzer(s.shape);
    return static_cast<bool>(analyzer.IsValid());
  });
}

} // namespace cadai
