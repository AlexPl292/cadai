#include "cad-kernel/cpp/shim.h"
#include "cad-kernel/src/ffi.rs.h"

#include <sstream>
#include <stdexcept>
#include <string>

#include <BRep_Tool.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_BooleanOperation.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Fuse.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_Transform.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepGProp.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakeCone.hxx>
#include <BRepPrimAPI_MakeCylinder.hxx>
#include <BRepPrimAPI_MakeSphere.hxx>
#include <Bnd_Box.hxx>
#include <GProp_GProps.hxx>
#include <Standard_Failure.hxx>
#include <TopExp.hxx>
#include <TopoDS.hxx>
#include <TopTools_IndexedMapOfShape.hxx>
#include <gp_Ax1.hxx>
#include <gp_Dir.hxx>
#include <gp_Pnt.hxx>
#include <gp_Trsf.hxx>
#include <gp_Vec.hxx>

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

template <typename Maker>
std::unique_ptr<Shape> build(Maker &mk, const char *name) {
  mk.Build();
  if (!mk.IsDone()) {
    throw std::runtime_error(std::string(name) + " did not finish");
  }
  return std::make_unique<Shape>(Shape{mk.Shape()});
}

std::unique_ptr<Shape> transformed(const Shape &s, const gp_Trsf &t) {
  // Copy = true: the result never shares geometry with the source shape.
  BRepBuilderAPI_Transform mk(s.shape, t, Standard_True);
  return build(mk, "BRepBuilderAPI_Transform");
}

std::size_t count(const TopoDS_Shape &s, TopAbs_ShapeEnum type) {
  TopTools_IndexedMapOfShape map;
  TopExp::MapShapes(s, type, map);
  return static_cast<std::size_t>(map.Extent());
}

} // namespace

std::unique_ptr<Shape> make_box(double dx, double dy, double dz) {
  return guarded([&] {
    BRepPrimAPI_MakeBox mk(dx, dy, dz);
    return build(mk, "BRepPrimAPI_MakeBox");
  });
}

std::unique_ptr<Shape> make_cylinder(double r, double h) {
  return guarded([&] {
    BRepPrimAPI_MakeCylinder mk(r, h);
    return build(mk, "BRepPrimAPI_MakeCylinder");
  });
}

std::unique_ptr<Shape> make_sphere(double r) {
  return guarded([&] {
    BRepPrimAPI_MakeSphere mk(r);
    return build(mk, "BRepPrimAPI_MakeSphere");
  });
}

std::unique_ptr<Shape> make_cone(double r1, double r2, double h) {
  return guarded([&] {
    BRepPrimAPI_MakeCone mk(r1, r2, h);
    return build(mk, "BRepPrimAPI_MakeCone");
  });
}

std::unique_ptr<Shape> translate(const Shape &s, double dx, double dy,
                                 double dz) {
  return guarded([&] {
    gp_Trsf t;
    t.SetTranslation(gp_Vec(dx, dy, dz));
    return transformed(s, t);
  });
}

std::unique_ptr<Shape> rotate(const Shape &s, double ox, double oy, double oz,
                              double ax, double ay, double az,
                              double angle_rad) {
  return guarded([&] {
    gp_Trsf t;
    t.SetRotation(gp_Ax1(gp_Pnt(ox, oy, oz), gp_Dir(ax, ay, az)), angle_rad);
    return transformed(s, t);
  });
}

std::unique_ptr<Shape> boolean_op(const Shape &a, const Shape &b,
                                  std::uint8_t op) {
  return guarded([&]() -> std::unique_ptr<Shape> {
    std::unique_ptr<BRepAlgoAPI_BooleanOperation> algo;
    switch (op) {
    case 0:
      algo = std::make_unique<BRepAlgoAPI_Fuse>(a.shape, b.shape);
      break;
    case 1:
      algo = std::make_unique<BRepAlgoAPI_Cut>(a.shape, b.shape);
      break;
    case 2:
      algo = std::make_unique<BRepAlgoAPI_Common>(a.shape, b.shape);
      break;
    default:
      throw std::runtime_error("unknown boolean op code");
    }
    if (algo->HasErrors() || !algo->IsDone()) {
      std::ostringstream out;
      algo->DumpErrors(out);
      std::string text = out.str();
      throw std::runtime_error("boolean algorithm failed" +
                               (text.empty() ? std::string() : ": " + text));
    }
    // Merge faces and edges that lie on the same surface/curve, as build123d
    // does after every boolean.
    algo->SimplifyResult();
    return std::make_unique<Shape>(Shape{algo->Shape()});
  });
}

std::size_t solid_count(const Shape &s) {
  return guarded([&] { return count(s.shape, TopAbs_SOLID); });
}

RawMetrics metrics(const Shape &s) {
  return guarded([&] {
    RawMetrics m{};
    BRepCheck_Analyzer analyzer(s.shape);
    m.valid = analyzer.IsValid();

    GProp_GProps vprops;
    BRepGProp::VolumeProperties(s.shape, vprops);
    m.volume = vprops.Mass();
    GProp_GProps sprops;
    BRepGProp::SurfaceProperties(s.shape, sprops);
    m.area = sprops.Mass();

    // Exact geometric box: no triangulation, no tolerance gap.
    Bnd_Box box;
    BRepBndLib::AddOptimal(s.shape, box, Standard_False, Standard_False);
    if (!box.IsVoid()) {
      box.Get(m.bbox_min[0], m.bbox_min[1], m.bbox_min[2], m.bbox_max[0],
              m.bbox_max[1], m.bbox_max[2]);
    }

    m.solids = count(s.shape, TopAbs_SOLID);
    // Degenerated edges (sphere poles, cone apex) have no length and are not
    // real edges for a user; build123d skips them too.
    TopTools_IndexedMapOfShape edges;
    TopExp::MapShapes(s.shape, TopAbs_EDGE, edges);
    for (int i = 1; i <= edges.Extent(); ++i) {
      if (!BRep_Tool::Degenerated(TopoDS::Edge(edges(i)))) {
        ++m.edges;
      }
    }
    m.vertices = count(s.shape, TopAbs_VERTEX);

    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, faces);
    m.faces = static_cast<std::size_t>(faces.Extent());
    for (int i = 1; i <= faces.Extent(); ++i) {
      BRepAdaptor_Surface surf(TopoDS::Face(faces(i)));
      switch (surf.GetType()) {
      case GeomAbs_Plane:
        ++m.plane;
        break;
      case GeomAbs_Cylinder:
        ++m.cylinder;
        break;
      case GeomAbs_Cone:
        ++m.cone;
        break;
      case GeomAbs_Sphere:
        ++m.sphere;
        break;
      case GeomAbs_Torus:
        ++m.torus;
        break;
      case GeomAbs_BezierSurface:
      case GeomAbs_BSplineSurface:
        ++m.spline;
        break;
      default:
        ++m.other;
        break;
      }
    }
    return m;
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
