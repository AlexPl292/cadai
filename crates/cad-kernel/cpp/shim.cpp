#include "cad-kernel/cpp/shim.h"
#include "cad-kernel/src/ffi.rs.h"

#include <algorithm>
#include <atomic>
#include <chrono>
#include <condition_variable>
#include <csignal>
#include <pthread.h>
#include <signal.h>
#include <sys/ucontext.h>
#include <time.h>
#if defined(__APPLE__)
#include <malloc/malloc.h>
#endif

#include <cstdint>
#include <cstring>
#include <memory>
#include <thread>
#include <utility>
#include <cmath>
#include <iomanip>
#include <limits>
#include <map>
#include <optional>
#include <sstream>
#include <type_traits>
#include <stdexcept>
#include <string>

#include <BOPAlgo_ArgumentAnalyzer.hxx>
#include <BOPAlgo_BuilderFace.hxx>
#include <Message_ProgressIndicator.hxx>
#include <Message_ProgressScope.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepAlgoAPI_Defeaturing.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRep_Builder.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Iterator.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <IFSelect_ReturnStatus.hxx>
#include <Message.hxx>
#include <Message_Messenger.hxx>
#include <Poly_Polygon3D.hxx>
#include <Poly_PolygonOnTriangulation.hxx>
#include <Poly_Triangulation.hxx>
#include <STEPControl_Reader.hxx>
#include <STEPControl_Writer.hxx>
#include <TopExp_Explorer.hxx>
#include <TopLoc_Location.hxx>
#include <BRepGProp_Face.hxx>
#include <BRepLib.hxx>
#include <GCE2d_MakeSegment.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_SphericalSurface.hxx>
#include <gp_Lin2d.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_TVertex.hxx>
#include <GeomProjLib.hxx>
#include <GeomLib.hxx>
#include <Geom_Curve.hxx>
#include <Geom2d_Curve.hxx>
#include <Precision.hxx>
#include <gp_Vec2d.hxx>
#include <BRep_Tool.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_BooleanOperation.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepAlgoAPI_Fuse.hxx>
#include <BRepBndLib.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <BndLib_Add3dCurve.hxx>
#include <BRepBuilderAPI_Transform.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepCheck_Wire.hxx>
#include <BRepPrimAPI_MakePrism.hxx>
#include <BRepPrimAPI_MakeRevol.hxx>
#include <ElSLib.hxx>
#include <GC_MakeArcOfCircle.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <Geom_BSplineCurve.hxx>
#include <TColStd_HArray1OfBoolean.hxx>
#include <TColgp_Array1OfVec.hxx>
#include <TColgp_HArray1OfPnt.hxx>
#include <gp_Ax2.hxx>
#include <gp_Ax3.hxx>
#include <gp_Pln.hxx>
#include <BRepFilletAPI_MakeChamfer.hxx>
#include <BRepFilletAPI_MakeFillet.hxx>
#include <ChFi3d.hxx>
#include <BRepFilletAPI_MakeFillet2d.hxx>
#include <BRepClass_FaceClassifier.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <ShapeAnalysis_Surface.hxx>
#include <Geom2dAPI_InterCurveCurve.hxx>
#include <Geom2d_Circle.hxx>
#include <Geom2d_Line.hxx>
#include <gp_Ax2d.hxx>
#include <gp_Circ2d.hxx>
#include <exception>
#include <optional>
#include <Standard_VersionInfo.hxx>
#include <dlfcn.h>
#include <BRepTools_History.hxx>
#include <ShapeBuild_ReShape.hxx>
#include <ShapeExtend_Status.hxx>
#include <ShapeFix_Edge.hxx>
#include <ShapeFix_FixSmallFace.hxx>
#include <GeomAPI_ProjectPointOnSurf.hxx>
#include <ShapeUpgrade_ShapeDivideClosed.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <BRepTools.hxx>
#include <BRepTools_CopyModification.hxx>
#include <Geom_Plane.hxx>
#include <BRepTools_Modifier.hxx>
#include <BRepTools_ReShape.hxx>
#include <BOPAlgo_BuilderFace.hxx>
#include <Geom_Line.hxx>
#include <ElCLib.hxx>
#include <gp.hxx>
#include <gp_Hypr.hxx>
#include <gp_Parab.hxx>
#include <Geom_ConicalSurface.hxx>
#include <Geom_ElementarySurface.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <BRepOffsetAPI_DraftAngle.hxx>
#include <BRepOffsetAPI_MakeOffset.hxx>
#include <BRepOffsetAPI_MakePipeShell.hxx>
#include <BRepOffsetAPI_ThruSections.hxx>
#include <BRepBuilderAPI_MakeSolid.hxx>
#include <BRepBuilderAPI_MakePolygon.hxx>
#include <BRepBuilderAPI_Sewing.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <BRepOffsetAPI_MakeOffsetShape.hxx>
#include <BRepOffsetAPI_MakeThickSolid.hxx>
#include <BRepGProp.hxx>
#include <BRepAdaptor_Curve2d.hxx>
#include <TColStd_Array1OfReal.hxx>
#include <functional>
#include <mutex>
#include <set>
#include <vector>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakeCone.hxx>
#include <BRepPrimAPI_MakeCylinder.hxx>
#include <BRepPrimAPI_MakeSphere.hxx>
#include <BndLib_Add2dCurve.hxx>
#include <Bnd_Box.hxx>
#include <Bnd_Box2d.hxx>
#include <GProp_GProps.hxx>
#include <OSD.hxx>
#include <Standard_ErrorHandler.hxx>
#include <Standard_Failure.hxx>
#include <Standard_ProgramError.hxx>
#include <Standard_Version.hxx>
#include <TopExp.hxx>
#include <TopoDS.hxx>
#include <BRepLProp_SLProps.hxx>
#include <gp_Pnt2d.hxx>
#include <TopTools_IndexedDataMapOfShapeListOfShape.hxx>
#include <TopTools_MapOfShape.hxx>
#include <TopTools_IndexedMapOfShape.hxx>
#include <TopTools_ListOfShape.hxx>
#include <gp_Circ.hxx>
#include <gp_Elips.hxx>
#include <gp_Cone.hxx>
#include <gp_Cylinder.hxx>
#include <gp_Lin.hxx>
#include <gp_Sphere.hxx>
#include <gp_Ax1.hxx>
#include <gp_Dir.hxx>
#include <gp_Pnt.hxx>
#include <gp_Trsf.hxx>
#include <gp_Vec.hxx>

namespace cadai {
namespace {

std::atomic<std::uint64_t> analyzer_run_count{0};
// Stop attempts refused in lock-holding code (testing::refused_stops).
std::atomic<std::uint64_t> refused_stop_count{0};
// Work counts of this thread (testing::boolean_runs, testing::integration_rules).
thread_local std::uint64_t boolean_run_count = 0;
thread_local std::uint64_t integration_rule_count = 0;
// Surface points and face classifications of the tight box on this thread
// (testing::bbox_evaluations).
thread_local std::uint64_t bbox_eval_count = 0;
// Draft builds that started on this thread (testing::draft_builds).
thread_local std::uint64_t draft_build_count = 0;
// Profile booleans that still see their merged result as one with another area
// (testing::inject_profile_area_change).
thread_local std::size_t injected_profile_area_change = 0;
// Triangulation runs of `refuse_unmeshable` on this thread and the faces in them
// (testing::fillet_triangulations).
thread_local std::uint64_t mesh_check_run_count = 0;
thread_local std::uint64_t mesh_check_face_count = 0;
// Results for which `refuse_unmeshable` still reports a face of the feature
// (testing::inject_unmeshable).
thread_local std::size_t injected_unmeshable = 0;
// The same for the face check of union, difference and intersection results
// (testing::boolean_triangulations, testing::inject_unmeshable_boolean).
thread_local std::uint64_t boolean_mesh_run_count = 0;
thread_local std::uint64_t boolean_mesh_face_count = 0;
thread_local std::size_t injected_unmeshable_boolean = 0;
// BRepMesh runs of the face checks of features and booleans on this thread, one
// per deflection tried (testing::check_meshings).
thread_local std::uint64_t check_mesh_count = 0;
// Triangulation runs (face checks of features and booleans, export meshes) on
// this thread that still see every face's triangles with twice their area
// (testing::inject_mesh_area_miss).
thread_local std::size_t injected_mesh_area_miss = 0;
// Faces that `split_self_touching` still leaves as they are
// (testing::inject_unsplit_profile).
thread_local std::size_t injected_unsplit_profile = 0;

// BRepCheck_Analyzer on `shape`. Every check of the shim goes through here,
// so `analyzer_runs` counts them.
bool analyzed_valid(const TopoDS_Shape &shape) {
  analyzer_run_count.fetch_add(1, std::memory_order_relaxed);
  return BRepCheck_Analyzer(shape).IsValid();
}

// Records `valid` as the analyzer verdict on the current `s.shape`.
void remember_validity(const Shape &s, bool valid) {
  s.checked = s.shape;
  s.checked_valid = valid;
}

// The analyzer verdict on `s.shape`, computed once per shape.
bool shape_valid(const Shape &s) {
  if (s.shape.IsNull()) {
    return false;
  }
  if (!s.checked.IsNull() && s.checked.IsEqual(s.shape)) {
    return s.checked_valid;
  }
  const bool valid = analyzed_valid(s.shape);
  remember_validity(s, valid);
  return valid;
}

// A failure caused by the input, with a message for the user. guarded()
// passes it on with the prefix USER_ERROR, which the Rust side strips.
struct UserError : std::runtime_error {
  using std::runtime_error::runtime_error;
};

// Installs OCCT's handlers for the fault signals SIGSEGV, SIGBUS, SIGILL and
// SIGFPE once per process. OSD::SetSignal also takes SIGINT, SIGHUP and more,
// which would make Ctrl-C a no-op; those get their previous handlers back.
// Floating-point traps stay off: NaN and inf propagate as usual.
void install_signal_handlers() {
  static const bool done = [] {
    auto fault = [](int sig) {
      return sig == SIGSEGV || sig == SIGBUS || sig == SIGILL || sig == SIGFPE;
    };
    std::vector<std::pair<int, struct sigaction>> kept;
    for (int sig = 1; sig < NSIG; ++sig) {
      struct sigaction old {};
      if (!fault(sig) && sigaction(sig, nullptr, &old) == 0) {
        kept.emplace_back(sig, old);
      }
    }
    OSD::SetSignal(OSD_SignalMode_Set, Standard_False);
    for (const auto &[sig, old] : kept) {
      sigaction(sig, &old, nullptr);
    }
    return true;
  }();
  (void)done;
}

// Runs `f` and converts any C++ or OCCT exception into std::runtime_error
// with the text "<OCCT exception type>: <message>" (a UserError keeps its
// message, prefixed with USER_ERROR). A hardware signal inside `f` jumps back
// to OCC_CATCH_SIGNALS of this thread and arrives as OSD_SIGSEGV etc.; C++
// destructors between the fault and this point do not run.
template <typename F> auto guarded(F f) -> decltype(f()) {
  install_signal_handlers();
  try {
    OCC_CATCH_SIGNALS
    return f();
  } catch (const UserError &e) {
    throw std::runtime_error(std::string("USER_ERROR: ") + e.what());
  } catch (const Standard_Failure &e) {
#if OCC_VERSION_HEX >= 0x080000
    // OCCT 8: exceptions derive from std::exception, not Standard_Transient.
    std::string text = e.ExceptionType();
    const char *msg = e.what();
#else
    std::string text = e.DynamicType()->Name();
    const char *msg = e.GetMessageString();
#endif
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

// The catch scope of the deadline guard on this thread, while a stop may jump
// to it: from the start of the build until the build is left.
thread_local Standard_ErrorHandler *volatile deadline_scope = nullptr;
// Stop attempts that arrived on this thread outside that scope.
thread_local volatile sig_atomic_t declined_stops = 0;
// The failure a stop jumps with.
#if OCC_VERSION_HEX >= 0x080000
// OCCT 8 jumps only with the signal exception types of
// Standard_ErrorHandler::SignalException; with_deadline tells its own jump
// by `fired`, not by the type.
using DeadlineFailure = Standard_ProgramError;
#else
using DeadlineFailure = Standard_Failure;
#endif
thread_local DeadlineFailure *deadline_failure = nullptr;

// One stop attempt, shared by the watchdog and the stopped thread. The signal
// handler parks the thread and publishes the interrupted program counter; the
// watchdog decides whether the thread may jump from there.
struct Park {
  static constexpr int WAIT = 0;
  static constexpr int JUMP = 1;
  static constexpr int RESUME = 2;
  // Set by the watchdog before it sends the signal, taken by the handler: a
  // signal of an attempt that is over does nothing.
  std::atomic<bool> asked{false};
  // The attempt arrived outside the catch scope; the thread did not park.
  std::atomic<bool> declined{false};
  std::atomic<bool> parked{false};
  std::atomic<int> verdict{WAIT};
  // The interrupted program counter and the return address of its function
  // (the link register; 0 where the platform does not give it).
  std::atomic<std::uintptr_t> pc{0};
  std::atomic<std::uintptr_t> caller{0};
  // The interrupted stack and frame pointers (0 where the platform does not
  // give them), and the address of the deadline scope: the frames of the build
  // lie between the stack pointer and it.
  std::atomic<std::uintptr_t> sp{0};
  std::atomic<std::uintptr_t> fp{0};
  std::atomic<std::uintptr_t> scope{0};
};
thread_local Park *volatile deadline_park = nullptr;

// Stores the program counter, the link register, the stack and frame pointers
// of the interrupted code and the address of the deadline scope; 0 for a value
// the platform does not give.
void store_interrupted(void *context, Park &park) {
  auto *uc = static_cast<ucontext_t *>(context);
  std::uintptr_t pc = 0;
  std::uintptr_t lr = 0;
  std::uintptr_t sp = 0;
  std::uintptr_t fp = 0;
#if defined(__APPLE__) && defined(__aarch64__)
  pc = static_cast<std::uintptr_t>(
      __darwin_arm_thread_state64_get_pc(uc->uc_mcontext->__ss));
  lr = static_cast<std::uintptr_t>(
      __darwin_arm_thread_state64_get_lr(uc->uc_mcontext->__ss));
  sp = static_cast<std::uintptr_t>(
      __darwin_arm_thread_state64_get_sp(uc->uc_mcontext->__ss));
  fp = static_cast<std::uintptr_t>(
      __darwin_arm_thread_state64_get_fp(uc->uc_mcontext->__ss));
#elif defined(__APPLE__) && defined(__x86_64__)
  pc = static_cast<std::uintptr_t>(uc->uc_mcontext->__ss.__rip);
  sp = static_cast<std::uintptr_t>(uc->uc_mcontext->__ss.__rsp);
  fp = static_cast<std::uintptr_t>(uc->uc_mcontext->__ss.__rbp);
#elif defined(__linux__) && defined(__x86_64__)
  pc = static_cast<std::uintptr_t>(uc->uc_mcontext.gregs[REG_RIP]);
  sp = static_cast<std::uintptr_t>(uc->uc_mcontext.gregs[REG_RSP]);
  fp = static_cast<std::uintptr_t>(uc->uc_mcontext.gregs[REG_RBP]);
#elif defined(__linux__) && defined(__aarch64__)
  pc = static_cast<std::uintptr_t>(uc->uc_mcontext.pc);
  lr = static_cast<std::uintptr_t>(uc->uc_mcontext.regs[30]);
  sp = static_cast<std::uintptr_t>(uc->uc_mcontext.sp);
  fp = static_cast<std::uintptr_t>(uc->uc_mcontext.regs[29]);
#else
  (void)uc;
#endif
  park.pc.store(pc, std::memory_order_relaxed);
  park.caller.store(lr, std::memory_order_relaxed);
  park.sp.store(sp, std::memory_order_relaxed);
  park.fp.store(fp, std::memory_order_relaxed);
  park.scope.store(reinterpret_cast<std::uintptr_t>(deadline_scope),
                   std::memory_order_relaxed);
}

// True when a jump now ends in the deadline guard's scope or in a scope inside
// it. OCCT stores the error in the target scope before it jumps, so a scope
// with an error is already used up: the next jump would go to an outer one.
bool scope_takes_jump() {
  const Standard_ErrorHandler *scope = deadline_scope;
  if (scope == nullptr) {
    return false;
  }
#if OCC_VERSION_HEX >= 0x080000
  return std::holds_alternative<std::monostate>(scope->Error());
#else
  return scope->Error().IsNull();
#endif
}

void on_deadline(int, siginfo_t *, void *context) {
  Park *const asking = deadline_park;
  if (asking == nullptr || !asking->asked.exchange(false)) {
    return;
  }
  Park &park = *asking;
  if (!scope_takes_jump()) {
    declined_stops = declined_stops + 1;
    park.declined.store(true, std::memory_order_release);
    return;
  }
  store_interrupted(context, park);
  park.parked.store(true, std::memory_order_release);
  int verdict = Park::WAIT;
  while ((verdict = park.verdict.load(std::memory_order_acquire)) ==
         Park::WAIT) {
    struct timespec pause = {0, 100000};
    nanosleep(&pause, nullptr);
  }
  park.parked.store(false, std::memory_order_release);
  if (verdict == Park::JUMP) {
#if OCC_VERSION_HEX >= 0x080000
    Standard_ErrorHandler::Abort(*deadline_failure);
#else
    deadline_failure->Jump();
#endif
  }
}

bool starts_with(const char *s, const char *prefix) {
  return std::strncmp(s, prefix, std::strlen(prefix)) == 0;
}

// True when `addr` lies in system code that can hold a lock: the allocator,
// the thread library, the C and C++ runtimes, the unwinder, or a lock wait.
// A jump from there can leave that lock held. Signals arrive mostly at the
// end of a system call, so plain system-call stubs (sigprocmask of setjmp)
// are not refused. The dynamic loader is not refused: a loop that throws
// spends most of its time in the loader's unwind-section lookup, and 500
// stops there left no lock held (crates/cad-kernel/tests/deadline_lock.rs).
// 0 (not known) is not refused.
bool lock_holding_code(std::uintptr_t addr) {
  if (addr == 0) {
    return false;
  }
  Dl_info info{};
  if (dladdr(reinterpret_cast<void *>(addr), &info) == 0 ||
      info.dli_fname == nullptr) {
    return true;
  }
  const char *slash = std::strrchr(info.dli_fname, '/');
  const char *image = slash != nullptr ? slash + 1 : info.dli_fname;
  for (const char *lib :
       {"libsystem_malloc", "libsystem_pthread", "libsystem_c.", "libc++",
        "libstdc++", "libunwind", "libgcc_s", "libc.so", "libpthread"}) {
    if (starts_with(image, lib)) {
      return true;
    }
  }
  const char *sym = info.dli_sname != nullptr ? info.dli_sname : "";
  for (const char *wait : {"__psynch", "__ulock", "_pthread", "pthread_",
                           "os_unfair_lock", "_os_unfair_lock"}) {
    if (starts_with(sym, wait)) {
      return true;
    }
  }
  return false;
}

// True when `addr` lies in the allocator: libsystem_malloc on macOS, the C
// library (glibc's malloc) on Linux. An address that dladdr does not know is
// not in it.
bool allocator_code(std::uintptr_t addr) {
#if defined(__APPLE__) && defined(__aarch64__)
  // Strip a pointer-authentication signature (arm64e system code signs the
  // return addresses it saves); macOS user addresses have 47 bits.
  addr &= (std::uintptr_t{1} << 47) - 1;
#endif
  Dl_info info{};
  if (addr == 0 || dladdr(reinterpret_cast<void *>(addr), &info) == 0 ||
      info.dli_fname == nullptr) {
    return false;
  }
  const char *slash = std::strrchr(info.dli_fname, '/');
  const char *image = slash != nullptr ? slash + 1 : info.dli_fname;
  return starts_with(image, "libsystem_malloc") || starts_with(image, "libc.so");
}

// True when a function of the allocator is on the stack of the parked build:
// the allocator holds its lock while it calls the system, so a jump from any
// depth below it leaves the lock held, and the next allocation of the thread
// traps (macOS: a recursive os_unfair_lock, SIGILL on x86_64). Walks the frame
// pointer chain from the interrupted frame up to the deadline scope. On x86_64
// the word at the stack pointer is also checked: it is the return address of
// an interrupted function that has no frame yet (a system-call stub).
bool allocator_on_stack(const Park &park) {
  const std::uintptr_t sp = park.sp.load(std::memory_order_relaxed);
  const std::uintptr_t top = park.scope.load(std::memory_order_relaxed);
  constexpr std::uintptr_t word = sizeof(std::uintptr_t);
  if (sp == 0 || top <= sp) {
    return false;
  }
#if defined(__x86_64__)
  if (sp % word == 0 && allocator_code(*reinterpret_cast<std::uintptr_t *>(sp))) {
    return true;
  }
#endif
  std::uintptr_t fp = park.fp.load(std::memory_order_relaxed);
  // A frame record is {previous frame pointer, return address}; the chain
  // rises toward the scope.
  for (int depth = 0; depth < 4096; ++depth) {
    if (fp < sp || fp % word != 0 || fp + 2 * word > top) {
      return false;
    }
    const auto *record = reinterpret_cast<const std::uintptr_t *>(fp);
    if (allocator_code(record[1])) {
      return true;
    }
    if (record[0] <= fp) {
      return false;
    }
    fp = record[0];
  }
  return false;
}

// True when `addr` lies in the C library's setjmp or longjmp. An OCCT
// error-handler scope is the target of the next jump as soon as its
// constructor ran, and its label is filled only by the setjmp after it: macOS
// x86_64 setjmp stores the stack pointer and return address before MXCSR and
// the x87 control word. A jump while setjmp stores them restores a partly
// stored label: MXCSR 0 unmasks every floating-point trap, and the next
// inexact conversion raises SIGFPE. A jump from inside longjmp leaves the
// registers half restored. An address that dladdr does not know is not in it.
bool jump_buffer_code(std::uintptr_t addr) {
  Dl_info info{};
  if (addr == 0 || dladdr(reinterpret_cast<void *>(addr), &info) == 0 ||
      info.dli_sname == nullptr) {
    return false;
  }
  const char *sym = info.dli_sname;
  while (*sym == '_') {
    ++sym;
  }
  for (const char *jump : {"setjmp", "sigsetjmp", "longjmp", "siglongjmp"}) {
    if (std::strcmp(sym, jump) == 0) {
      return true;
    }
  }
  return false;
}

// True when the program counter of the parked build is in setjmp or longjmp.
// The system calls that setjmp makes before it stores anything (sigprocmask,
// sigaltstack) are not refused: a loop of scopes spends most of its time
// there, refusing them takes more than one attempt per stop
// (crates/cad-kernel/tests/deadline_lock.rs), and a jump from there finds a
// label that its constructor zeroed, not a partly stored one.
bool in_jump_buffer_code(const Park &park) {
  return jump_buffer_code(park.pc.load(std::memory_order_relaxed));
}

// Every OCCT error-handler scope takes one process-wide lock (a static of
// TKernel, not exported). With the stopped thread parked, a probe thread asks
// OCCT whether it is in a try block, which takes and releases that lock. If
// the probe ends within `wait`, the parked thread does not hold the lock. The
// probe thread is returned so the caller joins it after the verdict: a probe
// that waits for the lock ends once the resumed thread releases it.
bool error_lock_free(std::chrono::milliseconds wait, std::thread &probe) {
  auto ended = std::make_shared<std::atomic<bool>>(false);
  probe = std::thread([ended] {
    (void)Standard_ErrorHandler::IsInTryBlock();
    ended->store(true, std::memory_order_release);
  });
  const auto until = std::chrono::steady_clock::now() + wait;
  while (!ended->load(std::memory_order_acquire)) {
    if (std::chrono::steady_clock::now() > until) {
      return false;
    }
    std::this_thread::sleep_for(std::chrono::microseconds(200));
  }
  return true;
}

// One stop attempt of the watchdog on `worker`: SIGUSR2 parks it in
// on_deadline; it jumps only from a safe point (neither its program counter
// nor its return address in lock-holding system code, no allocator frame on
// its stack, its program counter not in setjmp or longjmp, OCCT's
// error-handler lock free),
// else it resumes. Returns true when the thread jumped or the build returned
// (`done`), false when it resumed or was outside the catch scope of its guard.
// Known gaps: x86_64 gives no return address, so only the allocator is found
// deeper than the program counter there; on Linux every glibc frame counts as
// the allocator, so a stop under a libc callback (dl_iterate_phdr of the
// unwinder) is refused too; dladdr here waits for the loader lock if the
// parked thread holds it.
bool try_stop(pthread_t worker, Park &park, const std::atomic<bool> &done) {
  park.verdict.store(Park::WAIT, std::memory_order_release);
  park.asked.store(true, std::memory_order_release);
  pthread_kill(worker, SIGUSR2);
  while (!park.parked.load(std::memory_order_acquire)) {
    if (done.load(std::memory_order_acquire)) {
      return true;
    }
    if (park.declined.exchange(false)) {
      return false;
    }
    std::this_thread::sleep_for(std::chrono::microseconds(200));
  }
  std::thread probe;
  const bool in_lock_code =
      lock_holding_code(park.pc.load(std::memory_order_relaxed)) ||
      lock_holding_code(park.caller.load(std::memory_order_relaxed)) ||
      allocator_on_stack(park) || in_jump_buffer_code(park);
  if (in_lock_code) {
    refused_stop_count.fetch_add(1, std::memory_order_relaxed);
  }
  const bool safe =
      !in_lock_code && error_lock_free(std::chrono::milliseconds(20), probe);
  park.verdict.store(safe ? Park::JUMP : Park::RESUME,
                     std::memory_order_release);
  while (park.parked.load(std::memory_order_acquire)) {
    std::this_thread::sleep_for(std::chrono::microseconds(100));
  }
  if (probe.joinable()) {
    probe.join();
  }
  return safe;
}

// Thrown by with_deadline when `f` did not return in time.
struct DeadlineHit {};

// Watchdog threads of with_deadline that have not ended, in this process
// (testing::live_watchdogs).
std::atomic<std::uint64_t> live_watchdog_count{0};

// A place in with_deadline outside its catch scope while the watchdog runs.
enum class StopWindow { None, Enter, Leave };
// Where the next with_deadline of this thread waits for a stop attempt
// (testing::inject_stop_at).
thread_local StopWindow injected_stop_window = StopWindow::None;

// If `here` is the injected window, holds this thread until a stop attempt has
// arrived and was declined. The loop calls nothing, so the watchdog never
// refuses an attempt for the code it interrupts.
void hold_for_stop(StopWindow here) {
  if (injected_stop_window != here) {
    return;
  }
  injected_stop_window = StopWindow::None;
  const sig_atomic_t before = declined_stops;
  while (declined_stops == before) {
  }
}

// Runs `f` on this thread. If it has not returned after `seconds`, a watchdog
// thread makes a stop attempt (try_stop) every 50 ms until it returns; from a
// safe point the handler jumps out of `f` to the catch scope below (OCCT's own
// catch blocks inside `f` may swallow a jump, hence the repeats). An attempt
// that arrives outside that scope is declined: its jump would go to an outer
// scope and leave the watchdog running with a dead stack frame. Then
// DeadlineHit is thrown. The jump skips destructors inside `f` and leaks their
// memory; it only happens to a build that would not return otherwise.
template <typename F> void with_deadline(double seconds, F f) {
  static const bool installed = [] {
    struct sigaction act {};
    act.sa_sigaction = on_deadline;
    sigemptyset(&act.sa_mask);
    // A resumed thread continues an interrupted system call.
    // SIGUSR2 is blocked only inside its handler, so an attempt always sees the
    // program counter of the build. No other code may block it: on macOS
    // longjmp sets the saved mask on every thread of the process, so a scope
    // set up with the signal blocked would hide the stops of other threads.
    act.sa_flags = SA_SIGINFO | SA_RESTART;
    sigaction(SIGUSR2, &act, nullptr);
    return true;
  }();
  (void)installed;
#if OCC_VERSION_HEX >= 0x080000
  // The handler copies it (a reference count, no allocation in the handler).
  DeadlineFailure failure("the build did not finish in time");
  deadline_failure = &failure;
#else
  Handle(Standard_Failure) failure =
      new Standard_Failure("the build did not finish in time");
  deadline_failure = failure.get();
#endif
  const pthread_t worker = pthread_self();
  std::mutex m;
  std::condition_variable cv;
  std::atomic<bool> done{false};
  std::atomic<bool> fired{false};
  Park park;
  deadline_park = &park;
  std::thread dog([&] {
    struct Live {
      Live() { ++live_watchdog_count; }
      ~Live() { --live_watchdog_count; }
    } live;
    std::unique_lock<std::mutex> lock(m);
    const auto limit = std::chrono::duration<double>(seconds);
    if (cv.wait_for(lock, limit, [&] { return done.load(); })) {
      return;
    }
    fired = true;
    while (!done) {
      // Unlocked: the worker takes `m` to set `done` while an attempt waits.
      lock.unlock();
      const bool jumped = try_stop(worker, park, done);
      lock.lock();
      // A jump that OCCT swallowed is repeated after 50 ms; a refused attempt
      // after 1 ms, so a loop that is mostly inside system code still meets
      // a safe point soon.
      const auto pause = jumped ? std::chrono::milliseconds(50)
                                : std::chrono::milliseconds(1);
      cv.wait_for(lock, pause, [&] { return done.load(); });
    }
  });
  // A stop may jump to `scope` while an Armed lives.
  struct Armed {
    explicit Armed(Standard_ErrorHandler &scope) { deadline_scope = &scope; }
    ~Armed() { deadline_scope = nullptr; }
  };
  // Stops the watchdog. A signal it sent before it ended does nothing: there
  // is no Park any more, or a later one that did not ask.
  auto stop = [&] {
    deadline_park = nullptr;
    {
      std::lock_guard<std::mutex> lock(m);
      done = true;
    }
    cv.notify_all();
    dog.join();
    deadline_failure = nullptr;
  };
  hold_for_stop(StopWindow::Enter);
  try {
    // OCC_CATCH_SIGNALS, but a landed jump first closes the scope for further
    // stops. Until that line runs, the error stored in the scope declines them
    // (scope_takes_jump).
    Standard_ErrorHandler scope;
    if (setjmp(scope.Label())) {
      deadline_scope = nullptr;
      // On glibc a jump out of the handler keeps the handler's mask.
      sigset_t usr2;
      sigemptyset(&usr2);
      sigaddset(&usr2, SIGUSR2);
      pthread_sigmask(SIG_UNBLOCK, &usr2, nullptr);
#if OCC_VERSION_HEX >= 0x080000
      scope.Raise();
#else
      scope.Catches(STANDARD_TYPE(Standard_Failure));
      scope.Error()->Reraise();
#endif
    }
    // Declared after the scope, so it ends first, also when `f` throws.
    const Armed armed(scope);
    f();
  } catch (...) {
    hold_for_stop(StopWindow::Leave);
    stop();
    if (fired) {
      throw DeadlineHit{};
    }
    throw;
  }
  stop();
  if (fired) {
    throw DeadlineHit{};
  }
}

using Clock = std::chrono::steady_clock;

// The time window of this thread (deadline::Scope on the Rust side). While it is
// open, every long operation runs under a watchdog that stops it at the end of
// the window.
struct Window {
  bool open = false;
  Clock::time_point start;
  Clock::time_point end;
  double limit_s = 0.0;
  // The message of the first operation stopped in this window, until taken.
  std::string hit;
};
thread_local Window window;
// A probe inside the window (deadline::Probe on the Rust side): each long
// operation gets at most `call_limit_s`, a stop is not recorded in the
// window's hit, and after the first stop every further long operation of the
// probe fails at once.
struct Probe {
  bool open = false;
  double call_limit_s = 0.0;
  bool stopped = false;
};
thread_local Probe probe;
// An overtime trial (deadline_overtime_open) runs past the end of a spent
// window, as a probe with its own end; this holds the window's end until the
// trial closes.
thread_local std::optional<Clock::time_point> overtime_end;
// Depth of timed() calls on this thread: a nested long operation runs under
// the watchdog of the outer one.
thread_local int timed_depth = 0;
// The operation whose call number `injected_skip + 1` from now spins inside its
// guard (testing::inject_hang_at).
thread_local std::string injected_hang;
thread_local std::size_t injected_skip = 0;
// Every call of `injected_hang` after the injected one spins too
// (testing::inject_window_end_then_hangs).
thread_local bool injected_hang_repeat = false;
// The injected hang loops through error-handler scopes
// (testing::inject_scope_loop) or throws and catches an OCCT exception
// (testing::inject_throw_loop) instead of a bare spin.
thread_local bool injected_scope_loop = false;
thread_local bool injected_throw_loop = false;
// The injected hang first waits inside a function the allocator calls
// (testing::inject_allocator_wait).
thread_local bool injected_allocator_wait = false;
// True from the start of that wait until the allocator returned
// (testing::stopped_in_allocator).
thread_local volatile bool in_allocator_wait = false;
// The injected hang throws one OCCT exception and ends (testing::inject_stop_at).
thread_local bool injected_failure = false;
// The window ends as the injected hang starts (testing::inject_window_end_at).
thread_local bool injected_window_end = false;
// The open probe gives the injected hang a call limit of 50 ms
// (testing::inject_probe_stop_at).
thread_local bool injected_probe_stop = false;
// Calls of each long operation whose body started on this thread
// (testing::long_calls).
thread_local std::map<std::string, std::uint64_t> long_call_count;
// Calls `injected_stall_from` to `injected_stall_to` (1-based, end excluded) of
// the operation `injected_stall` sleep `injected_stall_s` inside their guard
// (testing::inject_stall); `injected_stall_calls` counts the calls so far.
thread_local std::string injected_stall;
thread_local std::size_t injected_stall_from = 0;
thread_local std::size_t injected_stall_to = 0;
thread_local std::size_t injected_stall_calls = 0;
thread_local double injected_stall_s = 0.0;

// Seconds this call of `op` sleeps (testing::inject_stall); 0: none.
double take_injected_stall(const std::string &op) {
  if (injected_stall.empty() || injected_stall != op) {
    return 0.0;
  }
  const std::size_t n = ++injected_stall_calls;
  return n >= injected_stall_from && n < injected_stall_to ? injected_stall_s
                                                           : 0.0;
}

// Sleeps `seconds`, as a thread that waits for a CPU on a loaded machine.
void stall_for(double seconds) {
  if (seconds > 0) {
    std::this_thread::sleep_for(std::chrono::duration<double>(seconds));
  }
}

// Marks a deadline error for the Rust side (KernelError::is_deadline).
constexpr const char *DEADLINE_MARK = "the kernel did not finish `";

double seconds_between(Clock::time_point a, Clock::time_point b) {
  return std::chrono::duration<double>(b - a).count();
}

std::string seconds_text(double s) {
  char buf[32];
  std::snprintf(buf, sizeof buf, "%.3g", s);
  return buf;
}

// What to try when `op` runs too long.
const char *way_out(const std::string &op) {
  if (op == "union" || op == "difference" || op == "intersection") {
    return "operands that touch along a face, an edge or a round seam often "
           "cause this; move or resize one operand by a small amount (e.g. "
           "0.01) so that they overlap clearly or stay clearly apart.";
  }
  if (op == "fillet" || op == "chamfer") {
    return "a smaller size, fewer edges per call (round the long chains "
           "first), or round before the booleans that make complex edges.";
  }
  if (op == "shell") {
    return "a thinner wall, shell before fillets, or open another face.";
  }
  if (op == "offset2d" || op == "fillet2d" || op == "profile boolean") {
    return "a simpler profile (fewer, longer segments) or a smaller distance "
           "or radius.";
  }
  if (op == "sweep") {
    return "a gentler path (larger bend radii, fewer pieces) or a smaller "
           "profile.";
  }
  if (op == "loft") {
    return "fewer sections, each a planar profile with the same number of "
           "edges.";
  }
  if (op == "mesh") {
    return "a coarser tolerance or a simpler part.";
  }
  if (op == "STEP export" || op == "STEP import") {
    return "a simpler part (fewer faces, no splines with many poles).";
  }
  return "a simpler profile (fewer segments, no tiny arcs or splines).";
}

// The error of `op` stopped at the end of the window; the first one of the
// window is kept for deadline_take_hit.
UserError window_error(const std::string &op, double op_s, const char *way) {
  const double total = seconds_between(window.start, Clock::now());
  std::string msg = std::string(DEADLINE_MARK) + op +
                    "` within the time limit of " +
                    seconds_text(window.limit_s) +
                    " s of this run (stopped after " +
                    seconds_text(total) + " s; `" + op + "` ran " +
                    seconds_text(op_s) + " s). Way out: " + way +
                    " To allow more time: `--timeout <seconds>` on the `cad` "
                    "command, or the MCP `eval` argument `timeout`.";
  if (probe.open) {
    probe.stopped = true;
  } else if (window.hit.empty()) {
    window.hit = msg;
  }
  return UserError(msg);
}

// True when this call of `op` is the injected hang (testing::inject_hang_at).
bool take_injected_hang(const std::string &op) {
  if (injected_hang.empty() || injected_hang != op) {
    return false;
  }
  if (injected_skip > 0) {
    --injected_skip;
    return false;
  }
  if (!injected_hang_repeat) {
    injected_hang.clear();
  }
  return true;
}

// Spins until 3 more stop attempts were refused. Not inlined: its caller's
// frame stays between it and the allocator.
__attribute__((noinline)) void wait_for_refused_stops() {
  const std::uint64_t until =
      refused_stop_count.load(std::memory_order_relaxed) + 3;
  while (refused_stop_count.load(std::memory_order_relaxed) < until) {
  }
}

#if defined(__APPLE__)
// The `malloc` of the test zone: waits, then allocates from the default zone.
void *allocator_wait_malloc(malloc_zone_t *, std::size_t size) {
  in_allocator_wait = true;
  wait_for_refused_stops();
  return std::malloc(size);
}

// Allocates through a copy of the default zone whose `malloc` waits, so
// libsystem_malloc's malloc_zone_malloc is on the stack during the wait.
void allocate_with_wait() {
  malloc_zone_t zone = *malloc_default_zone();
  zone.malloc = allocator_wait_malloc;
  void *p = malloc_zone_malloc(&zone, 16);
  in_allocator_wait = false;
  std::free(p);
}
#else
void allocate_with_wait() {}
#endif

[[noreturn]] void spin_forever() {
  if (injected_allocator_wait) {
    injected_allocator_wait = false;
    allocate_with_wait();
  }
  if (injected_failure) {
    injected_failure = false;
    throw Standard_Failure("injected");
  }
  if (injected_scope_loop) {
    injected_scope_loop = false;
    for (;;) {
      OCC_CATCH_SIGNALS
    }
  }
  if (injected_throw_loop) {
    injected_throw_loop = false;
    for (;;) {
      try {
        throw Standard_Failure("injected");
      } catch (const Standard_Failure &) {
      }
    }
  }
  volatile unsigned long n = 0;
  for (;;) {
    n = n + 1;
  }
}

// Runs the long operation `op` (`f`) under the watchdog of the window: past the
// end of the window it is stopped and a UserError names `op`, the limit, the
// elapsed time and a way out. A window already spent stops `op` before it
// starts. Without a window, or inside another timed(), `f` just runs.
template <typename F> auto timed(const std::string &op, F f) -> decltype(f()) {
  using R = decltype(f());
  if (!window.open) {
    ++long_call_count[op];
    return f();
  }
  const bool spin = take_injected_hang(op);
  const double stall = take_injected_stall(op);
  if (timed_depth > 0) {
    ++long_call_count[op];
    if (spin) {
      spin_forever();
    }
    stall_for(stall);
    return f();
  }
  const Clock::time_point start = Clock::now();
  if (spin && injected_window_end) {
    injected_window_end = false;
    // Not `start` itself: the watchdog must stop a call that runs.
    window.end = std::min(window.end, start + std::chrono::milliseconds(50));
  }
  double remaining = seconds_between(start, window.end);
  if (probe.open) {
    if (probe.stopped) {
      remaining = 0.0;
    } else {
      remaining = std::min(remaining, probe.call_limit_s);
      if (spin && injected_probe_stop) {
        // Not 0: the watchdog must stop a call that runs.
        remaining = std::min(remaining, 0.05);
      }
    }
  }
  if (spin) {
    injected_probe_stop = false;
  }
  if (remaining <= 0.0) {
    throw window_error(op, 0.0, way_out(op));
  }
  ++long_call_count[op];
  struct Depth {
    Depth() { ++timed_depth; }
    ~Depth() { --timed_depth; }
  } depth;
  try {
    if constexpr (std::is_void_v<R>) {
      with_deadline(remaining, [&] {
        if (spin) {
          spin_forever();
        }
        stall_for(stall);
        f();
      });
      return;
    } else {
      std::optional<R> out;
      with_deadline(remaining, [&] {
        if (spin) {
          spin_forever();
        }
        stall_for(stall);
        out.emplace(f());
      });
      return std::move(*out);
    }
  } catch (const DeadlineHit &) {
    throw window_error(op, seconds_between(start, Clock::now()), way_out(op));
  }
}

// guarded() of the long operation `op`, under the watchdog of the window. The
// watchdog's catch scope is the innermost one around `f`, so a stop lands
// there, and no further stop jumps from the cleanup. A lock that `f` needs is
// taken before this call, so a jump out of `f` never leaves it held.
template <typename F>
auto guarded_op(const std::string &op, F f) -> decltype(f()) {
  return guarded([&] { return timed(op, f); });
}

const char *boolean_name(std::uint8_t op) {
  switch (op) {
  case 0:
    return "union";
  case 1:
    return "difference";
  default:
    return "intersection";
  }
}

// Seconds a draft build may take before it counts as a kernel loop; none
// while limits_lifted().
constexpr double DRAFT_DEADLINE_S = 8.0;
// A limit that never runs out in practice (deadline::LIFTED on the Rust side).
constexpr double LIFTED_S = 1e7;

template <typename Maker>
std::unique_ptr<Shape> build(Maker &mk, const char *name) {
  mk.Build();
  if (!mk.IsDone()) {
    throw std::runtime_error(std::string(name) + " did not finish");
  }
  return std::make_unique<Shape>(Shape{mk.Shape(), TagMap()});
}

// Adds `tags` to the tag list of `sub`, keeping the list sorted and unique.
void add_tags(TagMap &map, const TopoDS_Shape &sub,
              const std::vector<std::string> &tags) {
  std::vector<std::string> *list = map.ChangeSeek(sub);
  if (list == nullptr) {
    list = map.Bound(sub, std::vector<std::string>());
  }
  for (const std::string &t : tags) {
    auto at = std::lower_bound(list->begin(), list->end(), t);
    if (at == list->end() || *at != t) {
      list->insert(at, t);
    }
  }
}

// Tags of `result` from the tags of the operands `sources`, through the
// history of `algo`: a tagged sub-shape passes its tags to its modified
// images (or to itself if it is kept unchanged); a tagged face also passes
// them to the edges it generated (section edges of a boolean). Only faces
// and edges of `result` keep tags.
template <typename Algo>
TagMap moved_tags(Algo &algo, const std::vector<const Shape *> &sources,
                  const TopoDS_Shape &result) {
  TagMap moved;
  for (const Shape *src : sources) {
    for (TagMap::Iterator it(src->tags); it.More(); it.Next()) {
      const TopoDS_Shape &sub = it.Key();
      const std::vector<std::string> &tags = it.Value();
      const TopTools_ListOfShape &modified = algo.Modified(sub);
      if (!modified.IsEmpty()) {
        for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
          add_tags(moved, m.Value(), tags);
        }
      } else if (!algo.IsDeleted(sub)) {
        add_tags(moved, sub, tags);
      }
      if (sub.ShapeType() == TopAbs_FACE) {
        const TopTools_ListOfShape &generated = algo.Generated(sub);
        for (TopTools_ListOfShape::Iterator g(generated); g.More(); g.Next()) {
          if (g.Value().ShapeType() == TopAbs_EDGE) {
            add_tags(moved, g.Value(), tags);
          }
        }
      }
    }
  }
  TopTools_IndexedMapOfShape present;
  TopExp::MapShapes(result, TopAbs_FACE, present);
  TopExp::MapShapes(result, TopAbs_EDGE, present);
  TagMap kept;
  for (TagMap::Iterator it(moved); it.More(); it.Next()) {
    if (present.Contains(it.Key())) {
      kept.Bind(it.Key(), it.Value());
    }
  }
  return kept;
}

// Gives each edge of `result` also the tags of the faces it bounds. History
// alone misses this when a tool face is flush with a target face: the result
// keeps the tool's edge unchanged and the target face generates nothing.
void tag_edges_by_faces(TagMap &kept, const TopoDS_Shape &result) {
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndAncestors(result, TopAbs_EDGE, TopAbs_FACE,
                                faces_of_edge);
  for (int i = 1; i <= faces_of_edge.Extent(); ++i) {
    for (TopTools_ListOfShape::Iterator f(faces_of_edge(i)); f.More();
         f.Next()) {
      if (const std::vector<std::string> *tags = kept.Seek(f.Value())) {
        const std::vector<std::string> copy = *tags;
        add_tags(kept, faces_of_edge.FindKey(i), copy);
      }
    }
  }
}

// moved_tags(), then each edge also gets the tags of its faces.
template <typename Algo>
TagMap propagate(Algo &algo, const std::vector<const Shape *> &sources,
                 const TopoDS_Shape &result) {
  TagMap kept = moved_tags(algo, sources, result);
  tag_edges_by_faces(kept, result);
  return kept;
}

std::unique_ptr<Shape> transformed(const Shape &s, const gp_Trsf &t) {
  // Copy = true: the result never shares geometry with the source shape.
  BRepBuilderAPI_Transform mk(s.shape, t, Standard_True);
  std::unique_ptr<Shape> out = build(mk, "BRepBuilderAPI_Transform");
  out->tags = propagate(mk, {&s}, out->shape);
  return out;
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

std::unique_ptr<Shape> mirror(const Shape &s, double ox, double oy, double oz,
                              double nx, double ny, double nz) {
  return guarded([&] {
    gp_Trsf t;
    // gp_Ax2 overload: symmetry about the plane through the location, normal to
    // the main direction. BRepBuilderAPI_Transform reverses the shells of a
    // negative-determinant transform, so faces stay outward.
    t.SetMirror(gp_Ax2(gp_Pnt(ox, oy, oz), gp_Dir(nx, ny, nz)));
    return transformed(s, t);
  });
}

namespace {

// Marks with `bit` every face of the boolean result that comes from a face of
// `operand` (its splits, or the face itself when unchanged).
void mark_faces_from(BRepAlgoAPI_BooleanOperation &algo,
                     const TopoDS_Shape &operand, int bit,
                     NCollection_DataMap<TopoDS_Shape, int,
                                         TopTools_ShapeMapHasher> &origin) {
  TopTools_IndexedMapOfShape faces;
  TopExp::MapShapes(operand, TopAbs_FACE, faces);
  auto mark = [&](const TopoDS_Shape &f) {
    if (int *bits = origin.ChangeSeek(f)) {
      *bits |= bit;
    } else {
      origin.Bind(f, bit);
    }
  };
  for (int i = 1; i <= faces.Extent(); ++i) {
    const TopTools_ListOfShape &modified = algo.Modified(faces(i));
    if (!modified.IsEmpty()) {
      for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
        mark(m.Value());
      }
    } else if (!algo.IsDeleted(faces(i))) {
      mark(faces(i));
    }
  }
}

// Edges of the boolean result between two non-planar faces. With
// `only_shared`, only those next to a face that lies on an argument and on a
// tool (a coincident face).
TopTools_MapOfShape curved_face_edges(BRepAlgoAPI_BooleanOperation &algo,
                                      const TopTools_ListOfShape &a,
                                      const TopTools_ListOfShape &b,
                                      bool only_shared) {
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> origin;
  if (only_shared) {
    for (TopTools_ListOfShape::Iterator s(a); s.More(); s.Next()) {
      mark_faces_from(algo, s.Value(), 1, origin);
    }
    for (TopTools_ListOfShape::Iterator s(b); s.More(); s.Next()) {
      mark_faces_from(algo, s.Value(), 2, origin);
    }
  }
  auto curved = [](const TopoDS_Shape &f) {
    return BRepAdaptor_Surface(TopoDS::Face(f), Standard_False).GetType() !=
           GeomAbs_Plane;
  };
  // A full revolution (a face with its own seam, e.g. stacked coaxial
  // cylinders) merges safely; only a partial shared face is a problem.
  auto has_seam = [](const TopoDS_Shape &f) {
    const TopoDS_Face face = TopoDS::Face(f);
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
      if (BRep_Tool::IsClosed(TopoDS::Edge(e.Current()), face)) {
        return true;
      }
    }
    return false;
  };
  auto shared = [&](const TopoDS_Shape &f) {
    const int *bits = origin.Seek(f);
    return bits != nullptr && *bits == 3 && !has_seam(f);
  };
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndAncestors(algo.Shape(), TopAbs_EDGE, TopAbs_FACE,
                                faces_of_edge);
  TopTools_MapOfShape keep;
  for (int i = 1; i <= faces_of_edge.Extent(); ++i) {
    const TopTools_ListOfShape &faces = faces_of_edge(i);
    bool any_shared = false;
    bool all_curved = true;
    for (TopTools_ListOfShape::Iterator f(faces); f.More(); f.Next()) {
      any_shared = any_shared || shared(f.Value());
      all_curved = all_curved && curved(f.Value());
    }
    if ((any_shared || !only_shared) && all_curved && faces.Extent() > 1) {
      keep.Add(faces_of_edge.FindKey(i));
    }
  }
  return keep;
}

} // namespace

namespace {

// How a boolean runs: the plain run has fuzzy 0, no glue, no forced seam split.
struct BooleanOptions {
  // Faces, edges and vertices closer than this count as coincident (0: off).
  double fuzzy = 0.0;
  // BOPAlgo_GlueShift: for operands that share faces.
  bool glue = false;
  // Every closed face of both operands is split along its seam first.
  bool split_seams = false;
  // The faces the boolean made or changed must triangulate
  // and cover their faces (boolean_unmeshable). On for the results that Rust
  // receives.
  bool mesh_check = false;
};

// A triangulation that does not cover its face (e.g. a cylinder face that
// UnifySameDomain merged from pieces with opposite axes: OCCT 7.9 meshes it as
// a twisted surface): the area of its triangles and the face's.
struct AreaMiss {
  double mesh = 0.0;
  double face = 0.0;
};

// A face of a feature or boolean result that fails the triangulation check:
// no triangles, or triangles that do not cover it (`miss`).
struct Unmeshable {
  const TopoDS_Face *face = nullptr;
  std::optional<AreaMiss> miss;
};

// The first of `faces` (faces of `out`) that fails the triangulation check;
// defined with `refuse_unmeshable`.
Unmeshable boolean_unmeshable(const TopoDS_Shape &out,
                              const std::vector<TopoDS_Face> &faces,
                              bool &injected);

[[noreturn]] void throw_unmeshable(const Unmeshable &bad);

// The operands of one boolean: `op` of the arguments and the tools.
struct Operands {
  std::vector<const Shape *> arguments;
  std::vector<const Shape *> tools;
};

TopTools_ListOfShape shape_list(const std::vector<const Shape *> &shapes) {
  TopTools_ListOfShape list;
  for (const Shape *s : shapes) {
    list.Append(s->shape);
  }
  return list;
}

std::unique_ptr<BRepAlgoAPI_BooleanOperation>
run_boolean(const TopTools_ListOfShape &arguments,
            const TopTools_ListOfShape &tools, std::uint8_t op,
            const BooleanOptions &options = BooleanOptions()) {
  std::unique_ptr<BRepAlgoAPI_BooleanOperation> algo;
  switch (op) {
  case 0:
    algo = std::make_unique<BRepAlgoAPI_Fuse>();
    break;
  case 1:
    algo = std::make_unique<BRepAlgoAPI_Cut>();
    break;
  case 2:
    algo = std::make_unique<BRepAlgoAPI_Common>();
    break;
  default:
    throw std::runtime_error("unknown boolean op code");
  }
  algo->SetArguments(arguments);
  algo->SetTools(tools);
  if (options.fuzzy > 0.0) {
    algo->SetFuzzyValue(options.fuzzy);
  }
  if (options.glue) {
    algo->SetGlue(BOPAlgo_GlueShift);
  }
  ++boolean_run_count;
  algo->Build();
  if (algo->HasErrors() || !algo->IsDone()) {
    std::ostringstream out;
    algo->DumpErrors(out);
    std::string text = out.str();
    throw std::runtime_error("boolean algorithm failed" +
                             (text.empty() ? std::string() : ": " + text));
  }
  return algo;
}

// History of a ShapeBuild_ReShape, in the form `propagate` reads.
struct ReShapeHistory {
  Handle(BRepTools_History) history;
  const TopTools_ListOfShape &Modified(const TopoDS_Shape &s) {
    return history->Modified(s);
  }
  const TopTools_ListOfShape &Generated(const TopoDS_Shape &s) {
    return history->Generated(s);
  }
  bool IsDeleted(const TopoDS_Shape &s) { return history->IsRemoved(s); }
};

// Faces of `result` that are images of faces of `shapes` in the history of
// `algo` (or such a face itself, kept unchanged).
template <typename Algo>
TopTools_MapOfShape face_images(Algo &algo,
                                const std::vector<const Shape *> &shapes,
                                const TopoDS_Shape &result) {
  TopTools_IndexedMapOfShape present;
  TopExp::MapShapes(result, TopAbs_FACE, present);
  TopTools_MapOfShape images;
  for (const Shape *s : shapes) {
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s->shape, TopAbs_FACE, faces);
    for (int i = 1; i <= faces.Extent(); ++i) {
      const TopTools_ListOfShape &modified = algo.Modified(faces(i));
      if (!modified.IsEmpty()) {
        for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
          if (present.Contains(m.Value())) {
            images.Add(m.Value());
          }
        }
      } else if (!algo.IsDeleted(faces(i)) && present.Contains(faces(i))) {
        images.Add(faces(i));
      }
    }
  }
  return images;
}

// Tags of the General Fuse result `gf` of `op` on `in`. In a difference, a
// face that is an image of a face of an argument and of a tool lies where a
// tool face only touches the argument from outside (the faces coincide with
// opposite normals): it bounds no removed material, so it gets no tool tag.
// Nor does an edge that bounds no other image of a tool face.
template <typename Algo>
TagMap boolean_tags(Algo &algo, const Operands &in, std::uint8_t op,
                    const TopoDS_Shape &gf) {
  TagMap tags = moved_tags(algo, in.arguments, gf);
  TagMap tool_tags = moved_tags(algo, in.tools, gf);
  if (op == 1) {
    const TopTools_MapOfShape from_arguments =
        face_images(algo, in.arguments, gf);
    TopTools_MapOfShape cutting = face_images(algo, in.tools, gf);
    cutting.Subtract(from_arguments);
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndAncestors(gf, TopAbs_EDGE, TopAbs_FACE, faces_of_edge);
    auto cuts = [&](const TopoDS_Shape &sub) {
      if (sub.ShapeType() == TopAbs_FACE) {
        return cutting.Contains(sub);
      }
      const TopTools_ListOfShape *faces = faces_of_edge.Seek(sub);
      if (faces == nullptr) {
        return false;
      }
      for (TopTools_ListOfShape::Iterator f(*faces); f.More(); f.Next()) {
        if (cutting.Contains(f.Value())) {
          return true;
        }
      }
      return false;
    };
    TagMap kept;
    for (TagMap::Iterator it(tool_tags); it.More(); it.Next()) {
      if (cuts(it.Key())) {
        kept.Bind(it.Key(), it.Value());
      }
    }
    tool_tags = kept;
  }
  for (TagMap::Iterator it(tool_tags); it.More(); it.Next()) {
    add_tags(tags, it.Key(), it.Value());
  }
  tag_edges_by_faces(tags, gf);
  return tags;
}

// `s` with every closed face (a full cylinder, cone, sphere, torus) split in
// two along its seam and the opposite line, tags kept.
Shape split_closed_faces(const Shape &s) {
  ShapeUpgrade_ShapeDivideClosed divide(s.shape);
  divide.Perform();
  Shape out{divide.Result(), TagMap()};
  ReShapeHistory history{divide.GetContext()->History()};
  out.tags = propagate(history, {&s}, out.shape);
  return out;
}

} // namespace

namespace {

// Gauss-Kronrod volume with the default work budget (defined with the
// integrator below).
double precise_volume_default(const TopoDS_Shape &shape);

// `op` of all arguments and all tools in one General Fuse run.
std::unique_ptr<Shape> boolean_shapes(const Operands &in, std::uint8_t op,
                                      const BooleanOptions &options = {}) {
  {
    // General Fuse gives an invalid result when a seam lies on a face that
    // coincides with a face of the other operand (a boss on an outline that
    // follows the boss circle). Without seams the same boolean is valid. With
    // `split_seams` the operands are split before the first run.
    std::vector<Shape> split_shapes;
    Operands used = in;
    auto split = [&] {
      split_shapes.clear();
      split_shapes.reserve(in.arguments.size() + in.tools.size());
      used = Operands();
      for (const Shape *s : in.arguments) {
        split_shapes.push_back(split_closed_faces(*s));
        used.arguments.push_back(&split_shapes.back());
      }
      for (const Shape *s : in.tools) {
        split_shapes.push_back(split_closed_faces(*s));
        used.tools.push_back(&split_shapes.back());
      }
    };
    if (options.split_seams) {
      split();
    }
    TopTools_ListOfShape arguments = shape_list(used.arguments);
    TopTools_ListOfShape tools = shape_list(used.tools);
    std::unique_ptr<BRepAlgoAPI_BooleanOperation> algo =
        run_boolean(arguments, tools, op, options);
    // True when the analyzer found the General Fuse result `algo` valid.
    bool gf_valid = false;
    if (!options.split_seams) {
      gf_valid = analyzed_valid(algo->Shape());
      if (!gf_valid) {
        split();
        arguments = shape_list(used.arguments);
        tools = shape_list(used.tools);
        algo = run_boolean(arguments, tools, op, options);
      }
    }
    // Merge faces and edges that lie on the same surface/curve, as build123d
    // does after every boolean (BRepAlgoAPI_BuilderAlgo::SimplifyResult).
    // Merging faces on one cylinder can give an open wire when a seam lies on
    // the merged face, and merging a face shared by both operands with its
    // neighbours can make UnifySameDomain loop forever (OCCT 7.9). So the
    // edges next to shared curved faces are always kept; if the result is
    // still invalid, no curved faces are merged; if that is invalid too, the
    // result stays unmerged (the General Fuse result is valid on its own).
    // UnifySameDomain changes its input in place even in safe input mode, so
    // each try works on a copy of the General Fuse result.
    struct Merged {
      std::unique_ptr<ShapeUpgrade_UnifySameDomain> unify;
      Handle(BRepTools_History) copy_history;
      // The copy of the General Fuse result that `unify` worked on.
      TopoDS_Shape input;
      // Each face of the General Fuse result to its face in `input`. Unlike
      // `copy_history`, the tags step below does not merge into it.
      TopTools_DataMapOfShapeShape face_copies;
    };
    auto merged = [&](bool only_shared) -> Merged {
      const TopoDS_Shape &gf = algo->Shape();
      BRepBuilderAPI_Copy copy(gf, Standard_True, Standard_False);
      Handle(BRepTools_History) copy_history = new BRepTools_History;
      TopTools_IndexedMapOfShape subs;
      TopExp::MapShapes(gf, TopAbs_FACE, subs);
      TopExp::MapShapes(gf, TopAbs_EDGE, subs);
      TopTools_DataMapOfShapeShape face_copies;
      for (int i = 1; i <= subs.Extent(); ++i) {
        copy_history->AddModified(subs(i), copy.ModifiedShape(subs(i)));
        if (subs(i).ShapeType() == TopAbs_FACE) {
          face_copies.Bind(subs(i), copy.ModifiedShape(subs(i)));
        }
      }
      TopTools_MapOfShape keep;
      const TopTools_MapOfShape edges =
          curved_face_edges(*algo, arguments, tools, only_shared);
      for (TopTools_MapOfShape::Iterator e(edges); e.More(); e.Next()) {
        keep.Add(copy.ModifiedShape(e.Value()));
      }
      // The options of SimplifyResult.
      auto unify = std::make_unique<ShapeUpgrade_UnifySameDomain>(
          copy.Shape(), Standard_True, Standard_True, Standard_True);
      unify->SetLinearTolerance(algo->FuzzyValue());
      unify->SetAngularTolerance(Precision::Angular());
      unify->AllowInternalEdges(Standard_False);
      unify->KeepShapes(keep);
      unify->Build();
      return Merged{std::move(unify), copy_history, copy.Shape(), face_copies};
    };
    // A try counts only if it is valid and keeps the volume: on such faces
    // UnifySameDomain can also return a valid solid with a face missing (a
    // change of percents). The bound is 1e-5. The fixed-order integration is
    // fast and usually within ~1e-7 between split and merged faces of one
    // surface, but on many split sphere pieces it is off by ~1e-3 (each way);
    // so a try it rejects is measured again with the Gauss-Kronrod volume.
    auto volume = [](const TopoDS_Shape &s) {
      GProp_GProps props;
      BRepGProp::VolumeProperties(s, props);
      return props.Mass();
    };
    std::optional<double> gf_volume;
    double gf_precise = -1.0;
    auto keeps_volume = [&](const TopoDS_Shape &s) {
      auto close = [](double v, double ref) {
        return std::abs(v - ref) <= 1e-5 * std::max(1.0, std::abs(ref));
      };
      if (!gf_volume) {
        gf_volume = volume(algo->Shape());
      }
      if (close(volume(s), *gf_volume)) {
        return true;
      }
      // A throw of the integrator rejects the try; the unmerged result stays.
      try {
        if (gf_precise < 0.0) {
          gf_precise = precise_volume_default(algo->Shape());
        }
        return close(precise_volume_default(s), gf_precise);
      } catch (...) {
        return false;
      }
    };
    // UnifySameDomain can also throw (e.g. "Courbes non jointives" when it
    // merges faces of a cone that two operands share): then the try fails.
    auto merged_or_none = [&](bool only_shared) -> Merged {
      try {
        return merged(only_shared);
      } catch (...) {
        return Merged{};
      }
    };
    // A try that merged no face returns its input, the copy of the General
    // Fuse result. UnifySameDomain can still have changed the edges of that
    // copy in place and made it invalid (a plate arc on a cylinder seam), so
    // such a try gives the General Fuse result itself, which the analyzer
    // found valid.
    auto merged_nothing = [&](const Merged &m) {
      return gf_valid && m.unify && m.unify->Shape().IsEqual(m.input);
    };
    auto valid = [&](const Merged &m) {
      if (!m.unify) {
        return false;
      }
      if (merged_nothing(m)) {
        return true;
      }
      return analyzed_valid(m.unify->Shape()) &&
             keeps_volume(m.unify->Shape());
    };
    Merged chosen = merged_or_none(true);
    if (!valid(chosen)) {
      chosen = merged_or_none(false);
      if (!valid(chosen)) {
        chosen.unify.reset();
      }
    }
    if (merged_nothing(chosen)) {
      chosen.unify.reset();
    }
    const Shape fused{algo->Shape(),
                      boolean_tags(*algo, used, op, algo->Shape())};
    auto out = std::make_unique<Shape>(fused);
    if (chosen.unify) {
      // Tags follow the merged faces and edges too.
      Handle(BRepTools_History) history = chosen.copy_history;
      history->Merge(chosen.unify->History());
      ReShapeHistory merge{history};
      out->shape = chosen.unify->Shape();
      out->tags = propagate(merge, {&fused}, out->shape);
    }
    // A chosen merge passed `valid`; the unmerged result is known only when
    // the analyzer ran on it (no seam split after it).
    if (chosen.unify || gf_valid) {
      remember_validity(*out, true);
    }
    if (options.mesh_check) {
      TopTools_IndexedMapOfShape operand_faces;
      for (const Shape *s : in.arguments) {
        TopExp::MapShapes(s->shape, TopAbs_FACE, operand_faces);
      }
      for (const Shape *s : in.tools) {
        TopExp::MapShapes(s->shape, TopAbs_FACE, operand_faces);
      }
      TopTools_IndexedMapOfShape gf_faces;
      TopExp::MapShapes(algo->Shape(), TopAbs_FACE, gf_faces);
      // The faces of `shape` (the merge `m` of the General Fuse result, or that
      // result itself when `m` is null) that the boolean made or changed, and
      // in `made` those that the merge made. General Fuse keeps an untouched
      // operand face itself; the merge works on a copy, so there the copy of a
      // face counts as untouched when the merge neither changed nor removed it.
      const auto changed_faces = [&](const Merged *m, const TopoDS_Shape &shape,
                                     TopTools_MapOfShape &made) {
        TopTools_MapOfShape kept;
        TopTools_MapOfShape untouched;
        for (int i = 1; i <= gf_faces.Extent(); ++i) {
          const TopoDS_Shape &face = gf_faces(i);
          const bool operand = operand_faces.Contains(face);
          if (m == nullptr) {
            if (operand) {
              kept.Add(face);
            }
            continue;
          }
          const TopoDS_Shape *found = m->face_copies.Seek(face);
          if (found == nullptr) {
            continue;
          }
          const TopoDS_Shape &copy = *found;
          const Handle(BRepTools_History) &merge = m->unify->History();
          if (!merge->IsRemoved(copy) && merge->Modified(copy).IsEmpty()) {
            untouched.Add(copy);
            if (operand) {
              kept.Add(copy);
            }
          }
        }
        TopTools_IndexedMapOfShape all;
        TopExp::MapShapes(shape, TopAbs_FACE, all);
        std::vector<TopoDS_Face> changed;
        for (int i = 1; i <= all.Extent(); ++i) {
          if (!kept.Contains(all(i))) {
            changed.push_back(TopoDS::Face(all(i)));
          }
          if (m != nullptr && !untouched.Contains(all(i))) {
            made.Add(all(i));
          }
        }
        return changed;
      };
      TopTools_MapOfShape made;
      const std::vector<TopoDS_Face> changed =
          changed_faces(chosen.unify ? &chosen : nullptr, out->shape, made);
      bool injected = false;
      const Unmeshable bad = boolean_unmeshable(out->shape, changed, injected);
      if (bad.face == nullptr) {
        return out;
      }
      // A face that the merge made can fail where its pieces do not (a
      // cylinder merged from pieces with opposite axes, triangulated as a
      // twisted surface): then the unmerged result is the result, when the
      // analyzer finds it valid.
      if (injected || !made.Contains(*bad.face) ||
          !(gf_valid || analyzed_valid(algo->Shape()))) {
        throw_unmeshable(bad);
      }
      auto plain = std::make_unique<Shape>(fused);
      remember_validity(*plain, true);
      TopTools_MapOfShape none;
      const std::vector<TopoDS_Face> plain_changed =
          changed_faces(nullptr, plain->shape, none);
      const Unmeshable again =
          boolean_unmeshable(plain->shape, plain_changed, injected);
      if (again.face != nullptr) {
        throw_unmeshable(again);
      }
      return plain;
    }
    return out;
  }
}

// `op` of `a` and `b`.
std::unique_ptr<Shape> boolean_shapes(const Shape &a, const Shape &b,
                                      std::uint8_t op,
                                      const BooleanOptions &options = {}) {
  return boolean_shapes(Operands{{&a}, {&b}}, op, options);
}

} // namespace

std::unique_ptr<Shape> boolean_op(const Shape &a, const Shape &b,
                                  std::uint8_t op) {
  BooleanOptions options;
  options.mesh_check = true;
  return guarded_op(boolean_name(op),
                    [&] { return boolean_shapes(a, b, op, options); });
}

std::unique_ptr<ShapeList> shape_list_new() {
  return std::make_unique<ShapeList>();
}

void shape_list_push(ShapeList &list, const Shape &s) {
  list.items.push_back(s);
}

std::unique_ptr<Shape> union_all(const ShapeList &list) {
  return guarded_op("union", [&] {
    if (list.items.empty()) {
      throw std::runtime_error("union of no shapes");
    }
    Operands in;
    in.arguments.push_back(&list.items.front());
    for (std::size_t i = 1; i < list.items.size(); ++i) {
      in.tools.push_back(&list.items[i]);
    }
    if (in.tools.empty()) {
      return std::make_unique<Shape>(
          Shape{list.items.front().shape, list.items.front().tags});
    }
    BooleanOptions options;
    options.mesh_check = true;
    return boolean_shapes(in, 0, options);
  });
}

std::unique_ptr<Shape> boolean_retry(const Shape &a, const Shape &b,
                                     std::uint8_t op, double fuzzy, bool glue,
                                     bool split_seams, bool mesh_check) {
  BooleanOptions options;
  options.fuzzy = fuzzy;
  options.glue = glue;
  options.split_seams = split_seams;
  options.mesh_check = mesh_check;
  return guarded_op(boolean_name(op),
                    [&] { return boolean_shapes(a, b, op, options); });
}

double common_volume(const Shape &a, const Shape &b) {
  return guarded_op("intersection", [&] {
    TopTools_ListOfShape arguments;
    TopTools_ListOfShape tools;
    arguments.Append(a.shape);
    tools.Append(b.shape);
    BRepAlgoAPI_Common algo;
    algo.SetArguments(arguments);
    algo.SetTools(tools);
    algo.Build();
    if (algo.HasErrors() || !algo.IsDone()) {
      throw std::runtime_error("boolean algorithm failed");
    }
    return precise_volume_default(algo.Shape());
  });
}

std::size_t solid_count(const Shape &s) {
  return guarded([&] { return count(s.shape, TopAbs_SOLID); });
}

namespace {

// Gauss-Kronrod 7-15 nodes and weights (the same rule as oracle/measure.py).
constexpr double kXgk[7] = {
    0.991455371120812639206854697526329, 0.949107912342758524526189684047851,
    0.864864423359769072789712788640926, 0.741531185599394439863864773280788,
    0.586087235467691130294144845693013, 0.405845151377397166906606412076961,
    0.207784955007898467600689403773245};
constexpr double kWgk[7] = {
    0.022935322010529224963732008058970, 0.063092092629978553290700663189204,
    0.104790010322250183839876322541518, 0.140653259715525918745189590510238,
    0.169004726639267902826583426598550, 0.190350578064785409913256402421014,
    0.204432940075298892414161999234649};
constexpr double kWgkCenter = 0.209482141084727828012999174891714;
constexpr double kWg[3] = {0.129484966168869693270611432679082,
                           0.279705391489276667901467771423780,
                           0.381830050505118944950369775488975};
constexpr double kWgCenter = 0.417959183673469387755102040816327;
// Each piece of an integral stops splitting when |Kronrod − Gauss| is at most
// the relative target times ∫|f| on that piece. The inner integral F(u, v) is
// computed to 1e-12, so the outer integrand carries noise near 1e-12; the
// outer target stays above that noise, or it would split without end.
constexpr double kInnerRel = 1e-12;
constexpr double kOuterRel = 1e-10;
constexpr int kMaxDepth = 30;
// Work bound per face: every Gauss-Kronrod rule (inner and outer) costs one
// unit. Once the budget is spent, no piece splits again and each takes its
// current estimate, so the area is still the best estimate so far. Bound per
// face: kFaceBudget rules, plus the outer rules still due (one per remaining
// edge piece, plus at most one pending sibling per recursion level), each with
// 15 inner integrals of one rule per piece of the surface's u range.
constexpr long kFaceBudget = 200000;

using Fn = std::function<double(double)>;

struct Gk15 {
  double kronrod, gauss, abs_kronrod;
};

Gk15 gk15(const Fn &f, double a, double b) {
  const double c = 0.5 * (a + b), h = 0.5 * (b - a);
  const double fc = f(c);
  double k = kWgkCenter * fc, g = kWgCenter * fc, ka = kWgkCenter * std::abs(fc);
  for (int j = 0; j < 7; ++j) {
    const double f1 = f(c - h * kXgk[j]), f2 = f(c + h * kXgk[j]);
    k += kWgk[j] * (f1 + f2);
    ka += kWgk[j] * (std::abs(f1) + std::abs(f2));
    if (j % 2 == 1) {
      g += kWg[j / 2] * (f1 + f2);
    }
  }
  return {k * h, g * h, ka * std::abs(h)};
}

// One rule on [a, b], charged to the face's work budget.
Gk15 charged_gk15(const Fn &f, double a, double b, long &budget) {
  --budget;
  ++integration_rule_count;
  return gk15(f, a, b);
}

// `budget`: the rules the face may still use; shared by all its integrals.
// `floor`: the absolute error allowed per unit of the parameter. A piece
// stops at the relative target or at its share of the floor, whichever is
// larger: an integrand that is only noise (an edge along which v does not
// change) has no relative accuracy to reach.
double adaptive(const Fn &f, double a, double b, const Gk15 &est, double rel,
                double floor, int depth, long &budget) {
  const double target =
      std::max(rel * est.abs_kronrod, floor * std::abs(b - a));
  if (std::abs(est.kronrod - est.gauss) <= target || depth >= kMaxDepth ||
      budget <= 0) {
    return est.kronrod;
  }
  const double m = 0.5 * (a + b);
  const Gk15 left = charged_gk15(f, a, m, budget);
  const Gk15 right = charged_gk15(f, m, b, budget);
  return adaptive(f, a, m, left, rel, floor, depth + 1, budget) +
         adaptive(f, m, b, right, rel, floor, depth + 1, budget);
}

// ∫f from a to b, split at the `breaks` inside the range, each piece adaptive.
double integrate(const Fn &f, double a, double b,
                 const std::vector<double> &breaks, double rel, long &budget,
                 double floor = 0.0) {
  const double lo = std::min(a, b), hi = std::max(a, b);
  std::vector<double> points{lo};
  for (double x : breaks) {
    if (x > lo && x < hi) {
      points.push_back(x);
    }
  }
  points.push_back(hi);
  double total = 0.0;
  for (std::size_t i = 0; i + 1 < points.size(); ++i) {
    const double p = points[i], q = points[i + 1];
    if (q > p) {
      const Gk15 est = charged_gk15(f, p, q, budget);
      total += adaptive(f, p, q, est, rel, floor, 0, budget);
    }
  }
  return b >= a ? total : -total;
}

// An edge whose pcurve spans at most this fraction of the face's v range
// adds at most about that fraction of the area: Green's integral ∮ F dv is
// skipped there. The inner integral F is noisy on such edges (they lie on the
// face boundary, often where the surface collapses), and the noise would
// spend the face's budget on a term that is zero.
constexpr double kFlatEdge = 1e-10;

// v extent of the pcurve's bounding box (for splines, of its poles).
double v_extent(const BRepAdaptor_Curve2d &curve) {
  Bnd_Box2d box;
  BndLib_Add2dCurve::Add(curve, 0.0, box);
  if (box.IsVoid()) {
    return std::numeric_limits<double>::infinity();
  }
  double x0, y0, x1, y1;
  box.Get(x0, y0, x1, y1);
  return y1 - y0;
}

template <typename Adaptor, typename Count, typename Fill>
std::vector<double> c2_breaks(const Adaptor &adaptor, Count count, Fill fill) {
  const int n = (adaptor.*count)(GeomAbs_C2);
  TColStd_Array1OfReal arr(1, n + 1);
  (adaptor.*fill)(arr, GeomAbs_C2);
  return std::vector<double>(arr.begin(), arr.end());
}

// Mean of |S_u × S_v| on a 5 × 5 grid of the face's UV box.
double mean_jacobian(const BRepAdaptor_Surface &surf, double umin, double umax,
                     double vmin, double vmax) {
  double sum = 0.0;
  for (int i = 0; i < 5; ++i) {
    for (int j = 0; j < 5; ++j) {
      gp_Pnt p;
      gp_Vec du, dv;
      surf.D1(umin + (umax - umin) * (i + 0.5) / 5.0,
              vmin + (vmax - vmin) * (j + 0.5) / 5.0, p, du, dv);
      sum += du.Crossed(dv).Magnitude();
    }
  }
  return sum / 25.0;
}

// ∬ f(u, v) du dv over the UV region of `face` (oriented FORWARD): Green's
// theorem, ∮ F(u, v) dv with F(u, v) = ∫ f du from the face's smallest u.
// Positive when the wires run counterclockwise in UV. Both integrals are
// adaptive Gauss-Kronrod, split at the C2 breaks of the pcurve and of the
// surface in u. `u_free`: f(u, v) = c(v), so F = (u − umin)·c(v) needs no
// inner integral. `scale`: a typical |f| on the face. Both integrals may err
// by their relative target times this scale (per unit of u, and per edge
// times the UV box), so an integrand that is only noise (an edge along which
// v does not change, a row where the surface collapses to a point) stops at
// once instead of spending the budget.
double green(const TopoDS_Face &face, const BRepAdaptor_Surface &surf,
             const std::function<double(double, double)> &f, bool u_free,
             double scale, long &budget) {
  double umin, umax, vmin, vmax;
  BRepTools::UVBounds(face, umin, umax, vmin, vmax);
  const double box_scale = scale * (umax - umin) * (vmax - vmin);
  const double inner_floor = kInnerRel * scale;

  std::function<double(double, double)> big_f;
  // F has no inner-integral noise when f is u-free.
  double outer_rel = kInnerRel;
  if (u_free) {
    big_f = [&f, umin](double u, double v) { return (u - umin) * f(u, v); };
  } else {
    std::vector<double> breaks =
        c2_breaks(surf, &BRepAdaptor_Surface::NbUIntervals,
                  &BRepAdaptor_Surface::UIntervals);
    if (surf.IsUPeriodic()) {
      const double period = surf.UPeriod();
      const long k0 =
          static_cast<long>(std::floor((umin - breaks.back()) / period)) - 1;
      const long k1 =
          static_cast<long>(std::ceil((umax - breaks.front()) / period)) + 1;
      std::set<double> all;
      for (long k = k0; k <= k1; ++k) {
        for (double x : breaks) {
          all.insert(x + static_cast<double>(k) * period);
        }
      }
      breaks.assign(all.begin(), all.end());
    }
    big_f = [&f, umin, breaks, inner_floor, &budget](double u, double v) {
      return integrate([&f, v](double s) { return f(s, v); }, umin, u, breaks,
                       kInnerRel, budget, inner_floor);
    };
    outer_rel = kOuterRel;
  }

  double total = 0.0;
  for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
    const TopoDS_Edge edge = TopoDS::Edge(ex.Current());
    if (edge.Orientation() != TopAbs_FORWARD &&
        edge.Orientation() != TopAbs_REVERSED) {
      continue; // INTERNAL / EXTERNAL edges bound no region
    }
    const BRepAdaptor_Curve2d curve(edge, face);
    if (curve.GetType() == GeomAbs_Line &&
        curve.Line().Direction().Y() == 0.0) {
      continue; // dv = 0 along the whole edge
    }
    if (v_extent(curve) <= kFlatEdge * (vmax - vmin)) {
      continue; // dv ≈ 0 along the whole edge: a constant-v spline
    }
    auto h = [&curve, &big_f](double t) {
      gp_Pnt2d p;
      gp_Vec2d d;
      curve.D1(t, p, d);
      return big_f(p.X(), p.Y()) * d.Y();
    };
    const double t0 = curve.FirstParameter(), t1 = curve.LastParameter();
    const double length = std::abs(t1 - t0);
    const double floor = length > 0.0 ? outer_rel * box_scale / length : 0.0;
    const double value =
        integrate(h, t0, t1,
                  c2_breaks(curve, &BRepAdaptor_Curve2d::NbIntervals,
                            &BRepAdaptor_Curve2d::Intervals),
                  outer_rel, budget, floor);
    total += edge.Orientation() == TopAbs_REVERSED ? -value : value;
  }
  return total;
}

// True on surfaces where |S_u × S_v| does not depend on u.
bool jacobian_u_free(const BRepAdaptor_Surface &surf) {
  switch (surf.GetType()) {
  case GeomAbs_Plane:
  case GeomAbs_Cylinder:
  case GeomAbs_Cone:
  case GeomAbs_Sphere:
  case GeomAbs_Torus:
  case GeomAbs_SurfaceOfRevolution:
    return true;
  default:
    return false;
  }
}

// Area of one face: ∬ |S_u × S_v| du dv. OCCT's own SurfaceProperties uses a
// fixed-order rule that does not converge on extrusions of B-splines.
double face_area_precise(const TopoDS_Face &input, long face_budget) {
  const TopoDS_Face face = TopoDS::Face(input.Oriented(TopAbs_FORWARD));
  const BRepAdaptor_Surface surf(face);
  double umin, umax, vmin, vmax;
  BRepTools::UVBounds(face, umin, umax, vmin, vmax);
  auto g = [&surf](double u, double v) {
    gp_Pnt p;
    gp_Vec du, dv;
    surf.D1(u, v, p, du, dv);
    return du.Crossed(dv).Magnitude();
  };
  long budget = face_budget;
  return std::abs(green(face, surf, g, jacobian_u_free(surf),
                        mean_jacobian(surf, umin, umax, vmin, vmax), budget));
}

// Signed volume that one face adds: the flux of (r − c)/3 through it,
// ∬ (S − c)·(S_u × S_v)/3 du dv, with the face's outward normal (the cone
// from `c` over the face). `radius`: half the bounding-box diagonal, the
// scale of |r − c|.
double face_volume_precise(const TopoDS_Face &input, const gp_Pnt &c,
                           double radius, long face_budget) {
  const TopoDS_Face face = TopoDS::Face(input.Oriented(TopAbs_FORWARD));
  const BRepAdaptor_Surface surf(face);
  double umin, umax, vmin, vmax;
  BRepTools::UVBounds(face, umin, umax, vmin, vmax);
  auto f = [&surf, c](double u, double v) {
    gp_Pnt p;
    gp_Vec du, dv;
    surf.D1(u, v, p, du, dv);
    return gp_Vec(c, p).Dot(du.Crossed(dv)) / 3.0;
  };
  auto one = [](double, double) { return 1.0; };
  long budget = face_budget;
  // The sign of the UV region's orientation.
  const double uv_area = green(face, surf, one, true, 1.0, budget);
  const double flux =
      green(face, surf, f, false,
            radius * mean_jacobian(surf, umin, umax, vmin, vmax), budget);
  const double signed_flux = uv_area < 0.0 ? -flux : flux;
  return input.Orientation() == TopAbs_REVERSED ? -signed_flux : signed_flux;
}

// A pcurve that strays more than this (mm) from the face on the other side of
// its edge is projected again for the integrals. A boolean can widen the
// tolerance of a new edge to cover a pcurve that is ~0.1 mm off (sphere ∩
// cylinder); the Green's integral follows the pcurve, so the face's region is
// off by a band that wide. The other face judges the pcurve, not the 3D
// curve: on fillets the pcurves are exact and the 3D curve is the
// approximation. Smaller gaps (~1e-3 on fillet junctions) are left alone:
// the volume over such a band is ~1e-6 of the part, the same spread other
// tools give on the same B-rep, and a projected pcurve is no truer there.
constexpr double kStrayPcurve = 1e-2;
constexpr int kGapSamples = 32;

// Largest distance between the pcurve of `edge` on `face`, mapped onto the
// surface, and the 3D curve at the same parameter. A cheap filter: a pcurve
// that stays this close to the 3D curve stays within the edge's tolerance of
// the other face.
double pcurve_gap_same_parameter(const TopoDS_Edge &edge,
                                 const TopoDS_Face &face) {
  const BRepAdaptor_Curve2d pcurve(edge, face);
  const BRepAdaptor_Surface surf(face);
  const BRepAdaptor_Curve curve(edge);
  const double t0 = pcurve.FirstParameter(), t1 = pcurve.LastParameter();
  double gap = 0.0;
  for (int k = 0; k <= kGapSamples; ++k) {
    const double t = t0 + (t1 - t0) * k / kGapSamples;
    const gp_Pnt2d uv = pcurve.Value(t);
    gap = std::max(gap, surf.Value(uv.X(), uv.Y()).Distance(curve.Value(t)));
  }
  return gap;
}

// Largest distance from the pcurve of `edge` on `face`, mapped onto the
// surface, to `other` (the surface of the face on the other side of the
// edge), sampled. Infinity where a projection fails.
double pcurve_gap(const TopoDS_Edge &edge, const TopoDS_Face &face,
                  const Handle(Geom_Surface) & other) {
  const BRepAdaptor_Curve2d pcurve(edge, face);
  const BRepAdaptor_Surface surf(face);
  const double t0 = pcurve.FirstParameter(), t1 = pcurve.LastParameter();
  double gap = 0.0;
  for (int k = 0; k <= kGapSamples; ++k) {
    const gp_Pnt2d uv = pcurve.Value(t0 + (t1 - t0) * k / kGapSamples);
    GeomAPI_ProjectPointOnSurf proj(surf.Value(uv.X(), uv.Y()), other);
    if (!proj.IsDone() || proj.NbPoints() == 0) {
      return std::numeric_limits<double>::infinity();
    }
    gap = std::max(gap, proj.LowerDistance());
  }
  return gap;
}

// The surface of the other face of `edge` (`edge_faces`: the shape's edges
// with their faces), or null unless the edge bounds exactly two faces.
Handle(Geom_Surface)
    other_surface(const TopoDS_Edge &edge, const TopoDS_Face &face,
                  const TopTools_IndexedDataMapOfShapeListOfShape &edge_faces) {
  const TopTools_ListOfShape *faces = edge_faces.Seek(edge);
  if (faces == nullptr || faces->Extent() != 2) {
    return nullptr;
  }
  for (TopTools_ListOfShape::Iterator it(*faces); it.More(); it.Next()) {
    if (!it.Value().IsSame(face)) {
      return BRep_Tool::Surface(TopoDS::Face(it.Value()));
    }
  }
  return nullptr;
}

// The distance from the pcurve of `edge` on `face` to `other` if it is above
// kStrayPcurve, else 0. Seam and degenerated edges count as 0: they keep
// their pcurves.
double stray_gap(const TopoDS_Edge &edge, const TopoDS_Face &face,
                 const Handle(Geom_Surface) & other) {
  double first, last;
  if (other.IsNull() || BRep_Tool::Tolerance(edge) <= kStrayPcurve ||
      BRep_Tool::Degenerated(edge) || BRep_Tool::IsClosed(edge, face) ||
      BRep_Tool::Curve(edge, first, last).IsNull() ||
      pcurve_gap_same_parameter(edge, face) <= kStrayPcurve) {
    return 0.0;
  }
  const double gap = pcurve_gap(edge, face, other);
  return gap > kStrayPcurve && std::isfinite(gap) ? gap : 0.0;
}

// Projects the 3D curve of `edge` onto `face` again, in place of its pcurve.
// The new pcurve is moved by whole periods to start where the old one starts.
// It is kept only if it lies closer to `other` than the old one and both its
// ends stay at the old ends (within twice the edge's tolerance in 3D and less
// than a quarter period in UV); else the old pcurve is put back.
void reproject_pcurve(const TopoDS_Edge &edge, const TopoDS_Face &face,
                      const Handle(Geom_Surface) & other, double old_gap) {
  double first, last;
  const Handle(Geom2d_Curve) old_pcurve =
      BRep_Tool::CurveOnSurface(edge, face, first, last);
  const double tol = BRep_Tool::Tolerance(edge);
  BRep_Builder builder;
  auto restore = [&] {
    builder.UpdateEdge(edge, old_pcurve, face, tol);
    builder.Range(edge, face, first, last);
  };
  builder.UpdateEdge(edge, Handle(Geom2d_Curve)(), face, tol);
  ShapeFix_Edge fix;
  if (!fix.FixAddPCurve(edge, face, Standard_False, Precision::Confusion()) ||
      fix.Status(ShapeExtend_FAIL)) {
    restore();
    return;
  }
  double nfirst, nlast;
  const Handle(Geom2d_Curve) pcurve =
      BRep_Tool::CurveOnSurface(edge, face, nfirst, nlast);
  if (pcurve.IsNull()) {
    restore();
    return;
  }
  const BRepAdaptor_Surface surf(face);
  const gp_Pnt2d old0 = old_pcurve->Value(first), old1 = old_pcurve->Value(last);
  const gp_Pnt2d new0 = pcurve->Value(nfirst);
  gp_Vec2d shift(0.0, 0.0);
  if (surf.IsUPeriodic()) {
    const double p = surf.UPeriod();
    shift.SetX(p * std::round((old0.X() - new0.X()) / p));
  }
  if (surf.IsVPeriodic()) {
    const double p = surf.VPeriod();
    shift.SetY(p * std::round((old0.Y() - new0.Y()) / p));
  }
  if (shift.Magnitude() > 0.0) {
    pcurve->Translate(shift);
  }
  auto same_end = [&](const gp_Pnt2d &a, const gp_Pnt2d &b) {
    if (surf.IsUPeriodic() &&
        std::abs(a.X() - b.X()) >= 0.25 * surf.UPeriod()) {
      return false;
    }
    if (surf.IsVPeriodic() &&
        std::abs(a.Y() - b.Y()) >= 0.25 * surf.VPeriod()) {
      return false;
    }
    return surf.Value(a.X(), a.Y()).Distance(surf.Value(b.X(), b.Y())) <=
           2.0 * tol;
  };
  if (!same_end(old0, pcurve->Value(nfirst)) ||
      !same_end(old1, pcurve->Value(nlast)) ||
      pcurve_gap(edge, face, other) >= old_gap) {
    restore();
  }
}

// The face to integrate: `face` itself, or, if the pcurve of an edge strays
// from the face on the edge's other side by more than kStrayPcurve, a copy
// where such pcurves are projected again. `edge_faces`: the shape's edges
// with their faces.
TopoDS_Face
integration_face(const TopoDS_Face &face,
                 const TopTools_IndexedDataMapOfShapeListOfShape &edge_faces) {
  struct Stray {
    TopoDS_Edge edge;
    Handle(Geom_Surface) other;
    double gap;
  };
  std::vector<Stray> strays;
  for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
    const TopoDS_Edge edge = TopoDS::Edge(ex.Current());
    const Handle(Geom_Surface) other = other_surface(edge, face, edge_faces);
    const double gap = stray_gap(edge, face, other);
    if (gap > 0.0) {
      strays.push_back({edge, other, gap});
    }
  }
  if (strays.empty()) {
    return face;
  }
  BRepBuilderAPI_Copy copy(face);
  const TopoDS_Face out = TopoDS::Face(copy.Shape());
  for (const Stray &s : strays) {
    reproject_pcurve(TopoDS::Edge(copy.ModifiedShape(s.edge)), out, s.other,
                     s.gap);
  }
  return TopoDS::Face(out.Oriented(face.Orientation()));
}

TopTools_IndexedDataMapOfShapeListOfShape
edge_face_map(const TopoDS_Shape &shape) {
  TopTools_IndexedDataMapOfShapeListOfShape map;
  TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_EDGE, TopAbs_FACE, map);
  return map;
}

// Volume by the divergence theorem: the sum of the faces' fluxes of
// (r − c)/3, c the middle of the bounding box, each by the same
// Gauss-Kronrod Green's integral as the area. OCCT's VolumePropertiesGK
// spends seconds on offset faces where its integrand is only noise. The
// symmetric field keeps the result close to independent of c where the faces
// of a B-rep meet only within tolerance (a field along z alone moved a
// filleted part by 5e-7 when c moved by 7).
double precise_volume(const TopoDS_Shape &shape,
                      long face_budget = kFaceBudget) {
  Bnd_Box bbox;
  BRepBndLib::Add(shape, bbox);
  if (bbox.IsVoid()) {
    return 0.0;
  }
  double x0, y0, z0, x1, y1, z1;
  bbox.Get(x0, y0, z0, x1, y1, z1);
  const gp_Pnt centre(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (z0 + z1));
  const double radius = 0.5 * gp_Pnt(x0, y0, z0).Distance(gp_Pnt(x1, y1, z1));
  const TopTools_IndexedDataMapOfShapeListOfShape edge_faces =
      edge_face_map(shape);
  double total = 0.0;
  for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
    total += face_volume_precise(
        integration_face(TopoDS::Face(ex.Current()), edge_faces), centre,
        radius, face_budget);
  }
  return total;
}

double precise_volume_default(const TopoDS_Shape &shape) {
  return precise_volume(shape);
}

double precise_area(const TopoDS_Shape &shape, long face_budget = kFaceBudget) {
  const TopTools_IndexedDataMapOfShapeListOfShape edge_faces =
      edge_face_map(shape);
  double total = 0.0;
  for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
    total += face_area_precise(
        integration_face(TopoDS::Face(ex.Current()), edge_faces), face_budget);
  }
  return total;
}

// Box of the edges and vertices of `shape`. The edges' curves are exact, so
// the box is tight.
Bnd_Box edges_box(const TopoDS_Shape &shape) {
  Bnd_Box box;
  for (TopExp_Explorer ex(shape, TopAbs_EDGE); ex.More(); ex.Next()) {
    const TopoDS_Edge &edge = TopoDS::Edge(ex.Current());
    if (BRep_Tool::Degenerated(edge) || !BRep_Tool::IsGeometric(edge)) {
      continue;
    }
    BRepAdaptor_Curve curve(edge);
    BndLib_Add3dCurve::AddOptimal(curve, 0.0, box);
  }
  for (TopExp_Explorer ex(shape, TopAbs_VERTEX); ex.More(); ex.Next()) {
    box.Add(BRep_Tool::Pnt(TopoDS::Vertex(ex.Current())));
  }
  return box;
}

// The largest value of d·S over the points S of a trimmed face. Every value it
// reports is the value of a point of the face, so it never lies above the true
// largest value. The candidates are the points of a UV grid inside the face
// and points of its pcurves; the best of them climb by Newton steps (gradient
// steps where the surface is not concave along d) that stay inside the face,
// so an interior maximum is found to rounding.
class FaceExtreme {
public:
  explicit FaceExtreme(const TopoDS_Face &face)
      : face_(TopoDS::Face(face.Oriented(TopAbs_FORWARD))), surf_(face_),
        cls_(face_, std::max({surf_.UResolution(Precision::Confusion()),
                              surf_.VResolution(Precision::Confusion()),
                              Precision::PConfusion()})) {
    BRepTools::UVBounds(face_, u0_, u1_, v0_, v1_);
    for (int i = 0; i < kGrid; ++i) {
      for (int j = 0; j < kGrid; ++j) {
        const double u = u0_ + (u1_ - u0_) * (i + 0.5) / kGrid;
        const double v = v0_ + (v1_ - v0_) * (j + 0.5) / kGrid;
        Sample s{u, v, gp_Pnt(), inside(u, v)};
        if (s.inside) {
          s.p = value(u, v);
        }
        grid_.push_back(s);
      }
    }
    for (TopExp_Explorer ex(face_, TopAbs_EDGE); ex.More(); ex.Next()) {
      const TopoDS_Edge &edge = TopoDS::Edge(ex.Current());
      double first, last;
      if (BRep_Tool::CurveOnSurface(edge, face_, first, last).IsNull()) {
        continue;
      }
      const BRepAdaptor_Curve2d curve(edge, face_);
      for (int k = 0; k <= kEdgePoints; ++k) {
        const gp_Pnt2d uv = curve.Value(first + (last - first) * k / kEdgePoints);
        if (uv.X() >= u0_ && uv.X() <= u1_ && uv.Y() >= v0_ && uv.Y() <= v1_) {
          rim_.push_back({uv.X(), uv.Y(), value(uv.X(), uv.Y()), true});
        }
      }
    }
  }

  double max_along(const gp_Vec &d) {
    auto f = [&d](const gp_Pnt &p) { return d.Dot(gp_Vec(p.XYZ())); };
    double best = -std::numeric_limits<double>::infinity();
    std::vector<std::pair<double, std::size_t>> starts; // grid local maxima
    for (int i = 0; i < kGrid; ++i) {
      for (int j = 0; j < kGrid; ++j) {
        const Sample &s = grid_[i * kGrid + j];
        if (!s.inside) {
          continue;
        }
        const double fs = f(s.p);
        best = std::max(best, fs);
        bool peak = true;
        for (int di = -1; di <= 1 && peak; ++di) {
          for (int dj = -1; dj <= 1; ++dj) {
            const int a = i + di, b = j + dj;
            if ((di != 0 || dj != 0) && a >= 0 && a < kGrid && b >= 0 &&
                b < kGrid && grid_[a * kGrid + b].inside &&
                f(grid_[a * kGrid + b].p) > fs) {
              peak = false;
              break;
            }
          }
        }
        if (peak) {
          starts.push_back({fs, static_cast<std::size_t>(i * kGrid + j)});
        }
      }
    }
    std::sort(starts.begin(), starts.end(),
              [](const auto &a, const auto &b) { return a.first > b.first; });
    if (starts.size() > kStarts) {
      starts.resize(kStarts);
    }
    for (const auto &st : starts) {
      const Sample &s = grid_[st.second];
      best = std::max(best, ascend(d, s.u, s.v, st.first));
    }
    const Sample *rim_best = nullptr;
    for (const Sample &s : rim_) {
      if (rim_best == nullptr || f(s.p) > f(rim_best->p)) {
        rim_best = &s;
      }
    }
    if (rim_best != nullptr) {
      best = std::max(best, ascend(d, rim_best->u, rim_best->v, f(rim_best->p)));
    }
    return best;
  }

private:
  static constexpr int kGrid = 16;
  static constexpr int kEdgePoints = 8;
  static constexpr std::size_t kStarts = 4;
  static constexpr int kSteps = 50;
  static constexpr int kHalvings = 40;

  struct Sample {
    double u, v;
    gp_Pnt p;
    bool inside;
  };

  bool inside(double u, double v) {
    ++bbox_eval_count;
    const TopAbs_State state = cls_.Perform(gp_Pnt2d(u, v));
    return state == TopAbs_IN || state == TopAbs_ON;
  }

  gp_Pnt value(double u, double v) {
    ++bbox_eval_count;
    return surf_.Value(u, v);
  }

  // Climbs from the face point (u, v) with value `f`; returns the best value
  // of a face point on the way.
  double ascend(const gp_Vec &d, double u, double v, double f) {
    const double ur = u1_ - u0_, vr = v1_ - v0_;
    for (int step = 0; step < kSteps; ++step) {
      gp_Pnt p;
      gp_Vec su, sv, suu, svv, suv;
      ++bbox_eval_count;
      surf_.D2(u, v, p, su, sv, suu, svv, suv);
      const double gu = d.Dot(su), gv = d.Dot(sv);
      const double huu = d.Dot(suu), hvv = d.Dot(svv), huv = d.Dot(suv);
      const double det = huu * hvv - huv * huv;
      double du, dv;
      if (huu < 0.0 && det > 0.0) {
        du = -(hvv * gu - huv * gv) / det;
        dv = -(huu * gv - huv * gu) / det;
      } else {
        const double a = gu * ur, b = gv * vr, n = std::hypot(a, b);
        if (n == 0.0) {
          break;
        }
        du = 0.1 * ur * a / n;
        dv = 0.1 * vr * b / n;
      }
      bool moved = false;
      for (int h = 0; h < kHalvings && !moved; ++h, du *= 0.5, dv *= 0.5) {
        const double nu = u + du, nv = v + dv;
        if (nu < u0_ || nu > u1_ || nv < v0_ || nv > v1_) {
          continue;
        }
        const double nf = d.Dot(gp_Vec(value(nu, nv).XYZ()));
        if (nf > f && inside(nu, nv)) {
          u = nu;
          v = nv;
          f = nf;
          moved = true;
        }
      }
      if (!moved) {
        break;
      }
    }
    return f;
  }

  TopoDS_Face face_;
  BRepAdaptor_Surface surf_;
  BRepTopAdaptor_FClass2d cls_;
  double u0_ = 0.0, u1_ = 0.0, v0_ = 0.0, v1_ = 0.0;
  std::vector<Sample> grid_, rim_;
};

// The bounding box of `shape`, tight on trimmed faces. OCCT's optimal box of a
// face bounds its surface over the face's UV range, which can overhang the
// trimmed face (a round's spline surface next to a drafted wall). Where a
// face's box reaches past the box of its edges, the extreme on that side is
// either on the edges or an interior extreme of the surface inside the face
// (FaceExtreme).
Bnd_Box tight_box(const TopoDS_Shape &shape) {
  Bnd_Box out;
  TopTools_IndexedMapOfShape faces;
  TopExp::MapShapes(shape, TopAbs_FACE, faces);
  for (int k = 1; k <= faces.Extent(); ++k) {
    const TopoDS_Face &face = TopoDS::Face(faces(k));
    Bnd_Box fb;
    BRepBndLib::AddOptimal(face, fb, Standard_False, Standard_False);
    if (fb.IsVoid()) {
      continue;
    }
    const Bnd_Box eb = edges_box(face);
    if (eb.IsVoid()) {
      out.Add(fb);
      continue;
    }
    double f[6], e[6];
    fb.Get(f[0], f[1], f[2], f[3], f[4], f[5]);
    eb.Get(e[0], e[1], e[2], e[3], e[4], e[5]);
    const double tol =
        1e-9 * std::max(1.0, std::sqrt(fb.SquareExtent()));
    std::optional<FaceExtreme> extreme;
    // The face's largest value along `d`, or none when no point of the face
    // was found (then OCCT's outer bound stays).
    auto search = [&](const gp_Vec &d) -> std::optional<double> {
      if (!extreme) {
        extreme.emplace(face);
      }
      const double v = extreme->max_along(d);
      return std::isfinite(v) ? std::optional<double>(v) : std::nullopt;
    };
    for (int i = 0; i < 3; ++i) {
      gp_Vec axis(0.0, 0.0, 0.0);
      axis.SetCoord(i + 1, 1.0);
      if (f[i] < e[i] - tol) {
        if (const auto v = search(-axis)) {
          f[i] = std::min(e[i], -*v);
        }
      }
      if (f[i + 3] > e[i + 3] + tol) {
        if (const auto v = search(axis)) {
          f[i + 3] = std::max(e[i + 3], *v);
        }
      }
    }
    out.Update(f[0], f[1], f[2], f[3], f[4], f[5]);
  }
  for (TopExp_Explorer ex(shape, TopAbs_EDGE, TopAbs_FACE); ex.More();
       ex.Next()) {
    BRepBndLib::AddOptimal(ex.Current(), out, Standard_False, Standard_False);
  }
  for (TopExp_Explorer ex(shape, TopAbs_VERTEX, TopAbs_EDGE); ex.More();
       ex.Next()) {
    out.Add(BRep_Tool::Pnt(TopoDS::Vertex(ex.Current())));
  }
  return out;
}

} // namespace

RawMetrics metrics(const Shape &s) {
  return guarded([&] {
    RawMetrics m{};
    m.valid = shape_valid(s);

    m.volume = precise_volume(s.shape);
    m.area = precise_area(s.shape);

    // Exact geometric box: no triangulation, no tolerance gap.
    const Bnd_Box box = tight_box(s.shape);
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
  return guarded([&] { return precise_volume(s.shape); });
}

double area_with_budget(const Shape &s, std::int64_t face_budget) {
  return guarded(
      [&] { return precise_area(s.shape, static_cast<long>(face_budget)); });
}

bool is_valid(const Shape &s) {
  return guarded([&] { return shape_valid(s); });
}

std::uint64_t analyzer_runs() {
  return analyzer_run_count.load(std::memory_order_relaxed);
}

std::unique_ptr<Shape> tagged(const Shape &s, rust::Str tag) {
  return guarded([&] {
    auto out = std::make_unique<Shape>(s);
    const std::vector<std::string> tags{std::string(tag)};
    TopTools_IndexedMapOfShape subs;
    TopExp::MapShapes(s.shape, TopAbs_FACE, subs);
    TopExp::MapShapes(s.shape, TopAbs_EDGE, subs);
    for (int i = 1; i <= subs.Extent(); ++i) {
      add_tags(out->tags, subs(i), tags);
    }
    return out;
  });
}

namespace {

void set3(std::array<double, 3> &dst, const gp_XYZ &v) {
  dst = {v.X(), v.Y(), v.Z()};
}

void set_bbox(RawSub &r, const TopoDS_Shape &sub) {
  const Bnd_Box box = tight_box(sub);
  if (!box.IsVoid()) {
    box.Get(r.bbox_min[0], r.bbox_min[1], r.bbox_min[2], r.bbox_max[0],
            r.bbox_max[1], r.bbox_max[2]);
  }
}

// Kind codes: index into `KINDS` in src/ffi.rs.
RawSub describe_face(const TopoDS_Face &face) {
  RawSub r{};
  r.radius = std::numeric_limits<double>::quiet_NaN();
  GProp_GProps props;
  BRepGProp::SurfaceProperties(face, props);
  r.size = props.Mass();
  set3(r.center, props.CentreOfMass().XYZ());
  BRepAdaptor_Surface surf(face);
  switch (surf.GetType()) {
  case GeomAbs_Plane: {
    r.kind = 0;
    // BRepGProp_Face honors the face orientation, so this is the outward
    // normal of a face of a solid.
    BRepGProp_Face gf(face);
    double u1, u2, v1, v2;
    gf.Bounds(u1, u2, v1, v2);
    gp_Pnt p;
    gp_Vec n;
    gf.Normal((u1 + u2) / 2, (v1 + v2) / 2, p, n);
    if (n.Magnitude() > 0) {
      set3(r.normal, n.Normalized().XYZ());
      r.has_normal = true;
    }
    break;
  }
  case GeomAbs_Cylinder:
    r.kind = 1;
    r.radius = surf.Cylinder().Radius();
    set3(r.axis, surf.Cylinder().Axis().Direction().XYZ());
    r.has_axis = true;
    set3(r.origin, surf.Cylinder().Location().XYZ());
    r.has_origin = true;
    break;
  case GeomAbs_Cone:
    r.kind = 2;
    set3(r.axis, surf.Cone().Axis().Direction().XYZ());
    r.has_axis = true;
    set3(r.origin, surf.Cone().Location().XYZ());
    r.has_origin = true;
    break;
  case GeomAbs_Sphere:
    r.kind = 3;
    r.radius = surf.Sphere().Radius();
    set3(r.origin, surf.Sphere().Location().XYZ());
    r.has_origin = true;
    break;
  case GeomAbs_Torus:
    r.kind = 4;
    break;
  case GeomAbs_BezierSurface:
  case GeomAbs_BSplineSurface:
    r.kind = 8;
    break;
  default:
    r.kind = 9;
    break;
  }
  set_bbox(r, face);
  return r;
}

RawSub describe_edge(const TopoDS_Edge &edge) {
  RawSub r{};
  r.radius = std::numeric_limits<double>::quiet_NaN();
  GProp_GProps props;
  BRepGProp::LinearProperties(edge, props);
  r.size = props.Mass();
  set3(r.center, props.CentreOfMass().XYZ());
  BRepAdaptor_Curve curve(edge);
  switch (curve.GetType()) {
  case GeomAbs_Line:
    r.kind = 5;
    set3(r.direction, curve.Line().Direction().XYZ());
    r.has_direction = true;
    break;
  case GeomAbs_Circle:
    r.kind = 6;
    r.radius = curve.Circle().Radius();
    set3(r.axis, curve.Circle().Axis().Direction().XYZ());
    r.has_axis = true;
    set3(r.origin, curve.Circle().Location().XYZ());
    r.has_origin = true;
    break;
  case GeomAbs_Ellipse:
    r.kind = 7;
    break;
  case GeomAbs_BezierCurve:
  case GeomAbs_BSplineCurve:
    r.kind = 8;
    break;
  default:
    r.kind = 9;
    break;
  }
  set_bbox(r, edge);
  return r;
}

} // namespace

rust::Vec<RawSub> sub_shapes(const Shape &s, bool faces) {
  return guarded([&] {
    rust::Vec<RawSub> out;
    TopTools_IndexedMapOfShape subs;
    TopExp::MapShapes(s.shape, faces ? TopAbs_FACE : TopAbs_EDGE, subs);
    for (int i = 1; i <= subs.Extent(); ++i) {
      const TopoDS_Shape &sub = subs(i);
      RawSub r;
      if (faces) {
        r = describe_face(TopoDS::Face(sub));
      } else {
        const TopoDS_Edge &edge = TopoDS::Edge(sub);
        if (BRep_Tool::Degenerated(edge)) {
          continue;
        }
        r = describe_edge(edge);
      }
      if (const std::vector<std::string> *tags = s.tags.Seek(sub)) {
        for (const std::string &t : *tags) {
          r.tags.push_back(rust::String(t));
        }
      }
      out.push_back(std::move(r));
    }
    return out;
  });
}

namespace {

// Non-degenerated edges in the order of sub_shapes.
std::vector<TopoDS_Edge> listed_edges(const TopoDS_Shape &s) {
  std::vector<TopoDS_Edge> out;
  TopTools_IndexedMapOfShape subs;
  TopExp::MapShapes(s, TopAbs_EDGE, subs);
  for (int i = 1; i <= subs.Extent(); ++i) {
    const TopoDS_Edge &edge = TopoDS::Edge(subs(i));
    if (!BRep_Tool::Degenerated(edge)) {
      out.push_back(edge);
    }
  }
  return out;
}

// Outward normal of `face` at parameter `t` of `edge` (through the edge's curve on the
// face); false if it has none there.
bool normal_on_edge(const TopoDS_Edge &edge, const TopoDS_Face &face, double t,
                    gp_Dir &n) {
  BRepAdaptor_Curve2d pcurve(edge, face);
  const gp_Pnt2d uv = pcurve.Value(t);
  BRepAdaptor_Surface surface(face);
  BRepLProp_SLProps props(surface, uv.X(), uv.Y(), 1, 1e-9);
  if (!props.IsNormalDefined()) {
    return false;
  }
  n = props.Normal();
  if (face.Orientation() == TopAbs_REVERSED) {
    n.Reverse();
  }
  return true;
}

// True if `f1` and `f2` join smoothly along `edge`. A fillet seam on a drafted or sphere
// face is an approximation whose tangency error (up to ~3e-4 rad) fails
// `ContinuityOfFaces`, so the outward normals are also compared at 5 points along the edge:
// within 1e-3 rad everywhere is smooth.
bool smooth_join(const TopoDS_Edge &edge, const TopoDS_Face &f1,
                 const TopoDS_Face &f2) {
  try {
    if (BRepLib::ContinuityOfFaces(edge, f1, f2, 1e-5) != GeomAbs_C0) {
      return true;
    }
    double first = 0.0;
    double last = 0.0;
    BRep_Tool::Range(edge, first, last);
    for (int i = 1; i <= 5; ++i) {
      const double t = first + (last - first) * i / 6.0;
      gp_Dir n1;
      gp_Dir n2;
      if (!normal_on_edge(edge, f1, t, n1) || !normal_on_edge(edge, f2, t, n2) ||
          n1.Angle(n2) > 1e-3) {
        return false;
      }
    }
    return true;
  } catch (const Standard_Failure &) {
    return false;
  }
}

} // namespace

rust::Vec<double> edge_ends(const Shape &s, std::size_t index) {
  return guarded([&] {
    const std::vector<TopoDS_Edge> edges = listed_edges(s.shape);
    if (index >= edges.size()) {
      throw std::runtime_error("edge index out of range");
    }
    BRepAdaptor_Curve curve(edges[index]);
    rust::Vec<double> out;
    for (const double t : {curve.FirstParameter(), curve.LastParameter()}) {
      gp_Pnt p;
      gp_Vec d;
      curve.D1(t, p, d);
      if (d.Magnitude() <= 1e-12) {
        throw UserError("the edge has no tangent at one of its ends.");
      }
      d.Normalize();
      for (const double v : {p.X(), p.Y(), p.Z(), d.X(), d.Y(), d.Z()}) {
        out.push_back(v);
      }
    }
    return out;
  });
}

rust::Vec<std::uint8_t> edge_joins(const Shape &s) {
  return guarded([&] {
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    rust::Vec<std::uint8_t> out;
    for (const TopoDS_Edge &edge : listed_edges(s.shape)) {
      std::uint8_t join = 0;
      const TopTools_ListOfShape *faces = faces_of_edge.Seek(edge);
      if (faces != nullptr && faces->Extent() == 1) {
        if (BRep_Tool::IsClosed(edge, TopoDS::Face(faces->First()))) {
          join = 1;
        }
      } else if (faces != nullptr && faces->Extent() == 2 &&
                 smooth_join(edge, TopoDS::Face(faces->First()),
                             TopoDS::Face(faces->Last()))) {
        join = 2;
      }
      out.push_back(join);
    }
    return out;
  });
}

rust::Vec<std::uint8_t> edge_concavity(const Shape &s) {
  return guarded([&] {
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    rust::Vec<std::uint8_t> out;
    for (const TopoDS_Edge &edge : listed_edges(s.shape)) {
      std::uint8_t kind = 0;
      const TopTools_ListOfShape *fs = faces_of_edge.Seek(edge);
      // A tangent join (`smooth_join`) is neither convex nor concave, also where
      // `DefineConnectType` answers for a seam whose normals differ by ~1e-7 rad.
      if (fs != nullptr && fs->Extent() == 2 && !BRep_Tool::Degenerated(edge) &&
          !smooth_join(edge, TopoDS::Face(fs->First()), TopoDS::Face(fs->Last()))) {
        try {
          const ChFiDS_TypeOfConcavity type = ChFi3d::DefineConnectType(
              edge, TopoDS::Face(fs->First()), TopoDS::Face(fs->Last()), 1e-6,
              Standard_True);
          if (type == ChFiDS_Convex) {
            kind = 1;
          } else if (type == ChFiDS_Concave) {
            kind = 2;
          }
        } catch (const Standard_Failure &) {
          // No answer for this edge: other.
        }
      }
      out.push_back(kind);
    }
    return out;
  });
}

rust::Vec<double> edge_bends(const Shape &s) {
  return guarded([&] {
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    rust::Vec<double> out;
    for (const TopoDS_Edge &edge : listed_edges(s.shape)) {
      double bend = -1.0;
      const TopTools_ListOfShape *fs = faces_of_edge.Seek(edge);
      if (fs != nullptr && fs->Extent() == 2 && !BRep_Tool::Degenerated(edge)) {
        try {
          double first = 0.0;
          double last = 0.0;
          BRep_Tool::Range(edge, first, last);
          const double t = 0.5 * (first + last);
          gp_Dir n1;
          gp_Dir n2;
          if (normal_on_edge(edge, TopoDS::Face(fs->First()), t, n1) &&
              normal_on_edge(edge, TopoDS::Face(fs->Last()), t, n2)) {
            bend = n1.Angle(n2) * 180.0 / M_PI;
          }
        } catch (const Standard_Failure &) {
          // No normals at the middle: no answer for this edge.
        }
      }
      out.push_back(bend);
    }
    return out;
  });
}

rust::Vec<double> tangent_contacts(const Shape &s, bool by_normals) {
  return guarded([&] {
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_vertex;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_FACE,
                                        faces_of_vertex);
    TopTools_IndexedDataMapOfShapeListOfShape edges_of_vertex;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_EDGE,
                                        edges_of_vertex);
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    TopTools_IndexedMapOfShape all_faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all_faces);
    rust::Vec<double> out;
    for (int i = 1; i <= faces_of_vertex.Extent(); ++i) {
      const TopoDS_Vertex vertex = TopoDS::Vertex(faces_of_vertex.FindKey(i));
      std::vector<TopoDS_Face> faces;
      std::vector<gp_Dir> normals;
      for (const TopoDS_Shape &f : faces_of_vertex(i)) {
        const TopoDS_Face face = TopoDS::Face(f);
        try {
          const gp_Pnt2d uv = BRep_Tool::Parameters(vertex, face);
          BRepAdaptor_Surface surface(face);
          BRepLProp_SLProps props(surface, uv.X(), uv.Y(), 1, 1e-9);
          if (!props.IsNormalDefined()) {
            continue;
          }
          gp_Dir n = props.Normal();
          if (face.Orientation() == TopAbs_REVERSED) {
            n.Reverse();
          }
          faces.push_back(face);
          normals.push_back(n);
        } catch (const Standard_Failure &) {
          // No parameters of the vertex on this face: not a candidate.
        }
      }
      // Group the faces at this vertex through the smooth edges at it: faces of one
      // group blend into each other (a corner where fillets meet tangent walls).
      std::vector<std::size_t> group(faces.size());
      for (std::size_t a = 0; a < faces.size(); ++a) {
        group[a] = a;
      }
      auto root = [&](std::size_t a) {
        while (group[a] != a) {
          a = group[a] = group[group[a]];
        }
        return a;
      };
      auto index_of = [&](const TopoDS_Shape &f) {
        for (std::size_t a = 0; a < faces.size(); ++a) {
          if (faces[a].IsSame(f)) {
            return a;
          }
        }
        return faces.size();
      };
      if (const TopTools_ListOfShape *edges = edges_of_vertex.Seek(vertex)) {
        for (const TopoDS_Shape &e : *edges) {
          const TopTools_ListOfShape *fs = faces_of_edge.Seek(e);
          if (fs == nullptr || fs->Extent() != 2) {
            continue;
          }
          const TopoDS_Face f1 = TopoDS::Face(fs->First());
          const TopoDS_Face f2 = TopoDS::Face(fs->Last());
          const std::size_t a = index_of(f1);
          const std::size_t b = index_of(f2);
          if (a < faces.size() && b < faces.size() &&
              (by_normals ? smooth_join(TopoDS::Edge(e), f1, f2)
                          : BRepLib::ContinuityOfFaces(TopoDS::Edge(e), f1, f2,
                                                       1e-5) != GeomAbs_C0)) {
            group[root(a)] = root(b);
          }
        }
      }
      // The touching pair, best first: a plane and a cylinder (a boss on a plane face),
      // two cylinders (a round face in a round face), any other pair with a curved face,
      // two planes last. A contact also splits a plane face into pieces that meet at the
      // point (the plate bottom around a hub corner that touches the rim); those pieces
      // are not what touches.
      auto rank = [&](std::size_t a, std::size_t b) {
        const GeomAbs_SurfaceType ta = BRepAdaptor_Surface(faces[a]).GetType();
        const GeomAbs_SurfaceType tb = BRepAdaptor_Surface(faces[b]).GetType();
        const int planes = (ta == GeomAbs_Plane) + (tb == GeomAbs_Plane);
        const int cylinders = (ta == GeomAbs_Cylinder) + (tb == GeomAbs_Cylinder);
        if (planes == 1 && cylinders == 1) {
          return 3;
        }
        if (cylinders == 2) {
          return 2;
        }
        return planes == 2 ? 0 : 1;
      };
      std::size_t fa = faces.size();
      std::size_t fb = faces.size();
      int best = -1;
      for (std::size_t a = 0; a < faces.size(); ++a) {
        for (std::size_t b = a + 1; b < faces.size(); ++b) {
          if (faces[a].IsSame(faces[b]) || root(a) == root(b) ||
              normals[a].Angle(normals[b]) > 1e-3) {
            continue;
          }
          const int r = rank(a, b);
          if (r > best) {
            best = r;
            fa = a;
            fb = b;
          }
        }
      }
      if (fa < faces.size()) {
        const gp_Pnt p = BRep_Tool::Pnt(vertex);
        const gp_Dir &n = normals[fa];
        for (const double v : {p.X(), p.Y(), p.Z(), n.X(), n.Y(), n.Z()}) {
          out.push_back(v);
        }
        // Surface kind (0 other, 1 plane, 2 convex cylinder, 3 concave cylinder: the
        // outward normal points to the axis, a hole wall) and cylinder radius of each face.
        for (const std::size_t f : {fa, fb}) {
          BRepAdaptor_Surface surface(faces[f]);
          double kind = 0.0;
          double radius = 0.0;
          if (surface.GetType() == GeomAbs_Plane) {
            kind = 1.0;
          } else if (surface.GetType() == GeomAbs_Cylinder) {
            const gp_Cylinder cyl = surface.Cylinder();
            radius = cyl.Radius();
            const gp_Ax1 axis = cyl.Axis();
            const gp_Vec to_p(axis.Location(), p);
            const gp_Vec along(axis.Direction());
            const gp_Vec radial = to_p - along * to_p.Dot(along);
            kind = radial.Dot(gp_Vec(normals[f])) >= 0.0 ? 2.0 : 3.0;
          }
          out.push_back(kind);
          out.push_back(radius);
        }
        // Index of each face in the `sub_shapes` face list.
        for (const std::size_t f : {fa, fb}) {
          out.push_back(static_cast<double>(all_faces.FindIndex(faces[f]) - 1));
        }
      }
    }
    return out;
  });
}

rust::Vec<std::size_t> round_end_edges(const Shape &s,
                                       rust::Slice<const std::size_t> rounds,
                                       rust::Slice<const std::size_t> open) {
  return guarded([&] {
    TopTools_IndexedMapOfShape all_faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all_faces);
    auto listed = [&](rust::Slice<const std::size_t> indices) {
      TopTools_IndexedMapOfShape out;
      for (const std::size_t i : indices) {
        if (i >= static_cast<std::size_t>(all_faces.Extent())) {
          throw std::runtime_error("face index out of range");
        }
        out.Add(all_faces(static_cast<int>(i) + 1));
      }
      return out;
    };
    const TopTools_IndexedMapOfShape round_faces = listed(rounds);
    const TopTools_IndexedMapOfShape open_faces = listed(open);
    TopTools_IndexedMapOfShape round_vertices;
    for (int i = 1; i <= round_faces.Extent(); ++i) {
      TopExp::MapShapes(round_faces(i), TopAbs_VERTEX, round_vertices);
    }
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    rust::Vec<std::size_t> out;
    const std::vector<TopoDS_Edge> edges = listed_edges(s.shape);
    for (std::size_t i = 0; i < edges.size(); ++i) {
      const TopoDS_Edge &edge = edges[i];
      const TopTools_ListOfShape *fs = faces_of_edge.Seek(edge);
      if (fs == nullptr || fs->Extent() != 2) {
        continue;
      }
      const TopoDS_Face f1 = TopoDS::Face(fs->First());
      const TopoDS_Face f2 = TopoDS::Face(fs->Last());
      if (round_faces.Contains(f1) || round_faces.Contains(f2) ||
          open_faces.Contains(f1) || open_faces.Contains(f2) ||
          smooth_join(edge, f1, f2)) {
        continue;
      }
      if (round_vertices.Contains(TopExp::FirstVertex(edge)) ||
          round_vertices.Contains(TopExp::LastVertex(edge))) {
        out.push_back(i);
      }
    }
    return out;
  });
}

rust::Vec<double> tangent_junctions(const Shape &s) {
  return guarded([&] {
    TopTools_IndexedDataMapOfShapeListOfShape edges_of_vertex;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_EDGE,
                                        edges_of_vertex);
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    // Edges at the vertex within 10 degrees of one line: one continues the other, or
    // both leave the same way (the plate top edge and the plate/boss arc beside it).
    const double min_cos = std::cos(10.0 * M_PI / 180.0);
    rust::Vec<double> out;
    for (int i = 1; i <= edges_of_vertex.Extent(); ++i) {
      const TopoDS_Vertex vertex = TopoDS::Vertex(edges_of_vertex.FindKey(i));
      // Direction and faces of each convex or concave edge at the vertex.
      struct Leg {
        gp_Dir dir;
        TopoDS_Face f1;
        TopoDS_Face f2;
      };
      std::vector<Leg> convex;
      std::vector<Leg> concave;
      for (const TopoDS_Shape &e : edges_of_vertex(i)) {
        const TopoDS_Edge edge = TopoDS::Edge(e);
        const TopTools_ListOfShape *fs = faces_of_edge.Seek(edge);
        if (fs == nullptr || fs->Extent() != 2 || BRep_Tool::Degenerated(edge)) {
          continue;
        }
        try {
          const ChFiDS_TypeOfConcavity type = ChFi3d::DefineConnectType(
              edge, TopoDS::Face(fs->First()), TopoDS::Face(fs->Last()), 1e-6,
              Standard_True);
          if (type != ChFiDS_Convex && type != ChFiDS_Concave) {
            continue;
          }
          BRepAdaptor_Curve curve(edge);
          const double t = BRep_Tool::Parameter(vertex, edge);
          gp_Pnt p;
          gp_Vec d;
          curve.D1(t, p, d);
          if (d.Magnitude() <= 1e-12) {
            continue;
          }
          (type == ChFiDS_Convex ? convex : concave)
              .push_back({gp_Dir(d), TopoDS::Face(fs->First()), TopoDS::Face(fs->Last())});
        } catch (const Standard_Failure &) {
          // No type or no direction for this edge: not a candidate.
        }
      }
      // A flush junction: a face of the convex edge and a different face of the concave
      // edge are planes on one plane with opposite outward normals (a cut that ends on the
      // plane of an outer face).
      const auto flush_pair = [](const TopoDS_Face &a, const TopoDS_Face &b) {
        if (a.IsSame(b)) {
          return false;
        }
        BRepAdaptor_Surface sa(a, Standard_False);
        BRepAdaptor_Surface sb(b, Standard_False);
        if (sa.GetType() != GeomAbs_Plane || sb.GetType() != GeomAbs_Plane) {
          return false;
        }
        const gp_Pln pa = sa.Plane();
        const gp_Pln pb = sb.Plane();
        gp_Dir na = pa.Axis().Direction();
        gp_Dir nb = pb.Axis().Direction();
        if (a.Orientation() == TopAbs_REVERSED) {
          na.Reverse();
        }
        if (b.Orientation() == TopAbs_REVERSED) {
          nb.Reverse();
        }
        return na.Dot(nb) <= -std::cos(1e-3) && pa.Distance(pb.Location()) <= 1e-6;
      };
      bool found = false;
      bool flush = false;
      for (const Leg &a : convex) {
        for (const Leg &b : concave) {
          if (std::abs(a.dir.Dot(b.dir)) < min_cos) {
            continue;
          }
          found = true;
          for (const TopoDS_Face &fa : {a.f1, a.f2}) {
            for (const TopoDS_Face &fb : {b.f1, b.f2}) {
              flush = flush || flush_pair(fa, fb);
            }
          }
        }
      }
      if (found) {
        const gp_Pnt p = BRep_Tool::Pnt(vertex);
        for (const double v : {p.X(), p.Y(), p.Z(), flush ? 1.0 : 0.0}) {
          out.push_back(v);
        }
      }
    }
    return out;
  });
}

rust::Vec<std::size_t> face_neighbours(const Shape &s, std::size_t index) {
  return guarded([&] {
    TopTools_IndexedMapOfShape all;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all);
    if (index >= static_cast<std::size_t>(all.Extent())) {
      throw UserError("face index " + std::to_string(index) +
                      " is out of range; the shape has " +
                      std::to_string(all.Extent()) + " faces.");
    }
    const TopoDS_Shape &face = all(static_cast<int>(index) + 1);
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    std::vector<std::size_t> found;
    for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
      const TopTools_ListOfShape *faces = faces_of_edge.Seek(ex.Current());
      if (faces == nullptr) {
        continue;
      }
      for (const TopoDS_Shape &other : *faces) {
        const int i = all.FindIndex(other);
        if (i > 0 && !other.IsSame(face)) {
          found.push_back(static_cast<std::size_t>(i - 1));
        }
      }
    }
    std::sort(found.begin(), found.end());
    found.erase(std::unique(found.begin(), found.end()), found.end());
    rust::Vec<std::size_t> out;
    for (std::size_t i : found) {
      out.push_back(i);
    }
    return out;
  });
}

rust::Vec<double> narrow_gaps(const Shape &s,
                              rust::Slice<const std::size_t> edges,
                              double max) {
  return guarded([&] {
    const std::vector<TopoDS_Edge> all = listed_edges(s.shape);
    for (std::size_t i : edges) {
      if (i >= all.size()) {
        throw UserError("edge index " + std::to_string(i) +
                        " is out of range; the shape has " +
                        std::to_string(all.size()) + " edges.");
      }
    }
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, faces);
    std::set<std::pair<std::size_t, std::size_t>> seen;
    rust::Vec<double> out;
    for (int f = 1; f <= faces.Extent(); ++f) {
      const TopoDS_Shape &face = faces(f);
      std::vector<std::size_t> on;
      for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
        for (std::size_t i : edges) {
          if (all[i].IsSame(ex.Current()) &&
              std::find(on.begin(), on.end(), i) == on.end()) {
            on.push_back(i);
          }
        }
      }
      for (std::size_t m = 0; m < on.size(); ++m) {
        for (std::size_t n = m + 1; n < on.size(); ++n) {
          const std::size_t a = std::min(on[m], on[n]);
          const std::size_t b = std::max(on[m], on[n]);
          if (seen.count({a, b}) != 0) {
            continue;
          }
          BRepExtrema_DistShapeShape dist(all[a], all[b]);
          if (!dist.IsDone() || dist.NbSolution() == 0) {
            continue;
          }
          const double d = dist.Value();
          // Touching edges (a shared vertex) are not a gap.
          if (d <= 1e-6 || d >= max) {
            continue;
          }
          // The face lies between the two edges where the midpoint of their closest
          // points is on it; across a void (the two rims of a slot) it is not.
          bool between = false;
          for (int k = 1; k <= dist.NbSolution() && !between; ++k) {
            const gp_Pnt p = dist.PointOnShape1(k);
            const gp_Pnt q = dist.PointOnShape2(k);
            const gp_Pnt mid((p.XYZ() + q.XYZ()) / 2.0);
            BRepExtrema_DistShapeShape to_face(
                BRepBuilderAPI_MakeVertex(mid).Vertex(), face);
            between = to_face.IsDone() && to_face.Value() <= 0.1 * d;
          }
          if (between) {
            seen.insert({a, b});
            out.push_back(static_cast<double>(a));
            out.push_back(static_cast<double>(b));
            out.push_back(d);
          }
        }
      }
    }
    return out;
  });
}

rust::Vec<double> end_ledges(const Shape &s,
                             rust::Slice<const std::size_t> edges, double max) {
  return guarded([&] {
    const std::vector<TopoDS_Edge> all = listed_edges(s.shape);
    for (std::size_t i : edges) {
      if (i >= all.size()) {
        throw UserError("edge index " + std::to_string(i) +
                        " is out of range; the shape has " +
                        std::to_string(all.size()) + " edges.");
      }
    }
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, faces);
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_vertex;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_FACE,
                                        faces_of_vertex);
    rust::Vec<double> out;
    for (std::size_t i : edges) {
      const TopoDS_Edge &edge = all[i];
      TopoDS_Vertex ends[2];
      TopExp::Vertices(edge, ends[0], ends[1]);
      for (const TopoDS_Vertex &vertex : ends) {
        if (vertex.IsNull()) {
          continue;
        }
        const TopTools_ListOfShape *at = faces_of_vertex.Seek(vertex);
        if (at == nullptr) {
          continue;
        }
        for (const TopoDS_Shape &face : *at) {
          bool holds_edge = false;
          for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More() && !holds_edge;
               ex.Next()) {
            holds_edge = ex.Current().IsSame(edge);
          }
          if (holds_edge) {
            continue;
          }
          // Width at the vertex: the distance to the face edges that do not touch it.
          double width = -1.0;
          for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
            const TopoDS_Edge &other = TopoDS::Edge(ex.Current());
            if (BRep_Tool::Degenerated(other)) {
              continue;
            }
            TopoDS_Vertex a;
            TopoDS_Vertex b;
            TopExp::Vertices(other, a, b);
            if (vertex.IsSame(a) || vertex.IsSame(b)) {
              continue;
            }
            BRepExtrema_DistShapeShape dist(vertex, other);
            if (dist.IsDone() && dist.NbSolution() > 0 &&
                (width < 0.0 || dist.Value() < width)) {
              width = dist.Value();
            }
          }
          if (width > 1e-6 && width < max) {
            out.push_back(static_cast<double>(i));
            out.push_back(static_cast<double>(faces.FindIndex(face) - 1));
            out.push_back(width);
          }
        }
      }
    }
    return out;
  });
}

namespace {

// Unit tangent of `edge` at its end `vertex`, or null when it has none there.
std::optional<gp_Dir> tangent_at(const TopoDS_Edge &edge,
                                 const TopoDS_Vertex &vertex) {
  if (BRep_Tool::Degenerated(edge)) {
    return std::nullopt;
  }
  const BRepAdaptor_Curve curve(edge);
  gp_Pnt p;
  gp_Vec d;
  curve.D1(BRep_Tool::Parameter(vertex, edge), p, d);
  if (d.Magnitude() <= 1e-12) {
    return std::nullopt;
  }
  return gp_Dir(d);
}

// A face at an open end of a chain of `edges` that holds none of them (the
// wall a round of the chain must end against), with the end point.
struct WallEnd {
  TopoDS_Face face;
  gp_Pnt point;
};

std::vector<WallEnd> wall_ends(const TopoDS_Shape &shape,
                               const std::vector<TopoDS_Edge> &edges) {
    TopTools_IndexedDataMapOfShapeListOfShape edges_of_vertex;
    TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_VERTEX, TopAbs_EDGE,
                                        edges_of_vertex);
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_vertex;
    TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_VERTEX, TopAbs_FACE,
                                        faces_of_vertex);
    TopTools_MapOfShape picked;
    for (const TopoDS_Edge &edge : edges) {
      picked.Add(edge);
    }
    // A face holds a picked edge.
    auto holds_picked = [&](const TopoDS_Shape &face) {
      for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
        if (picked.Contains(ex.Current())) {
          return true;
        }
      }
      return false;
    };
    TopTools_MapOfShape seen;
    std::vector<WallEnd> out;
    for (const TopoDS_Edge &edge : edges) {
      TopoDS_Vertex ends[2];
      TopExp::Vertices(edge, ends[0], ends[1]);
      for (const TopoDS_Vertex &vertex : ends) {
        if (vertex.IsNull() || !seen.Add(vertex)) {
          continue;
        }
        const TopTools_ListOfShape *at = edges_of_vertex.Seek(vertex);
        if (at == nullptr) {
          continue;
        }
        const std::optional<gp_Dir> along = tangent_at(edge, vertex);
        int picked_here = 0;
        bool continued = false;
        for (const TopoDS_Shape &other : *at) {
          if (picked.Contains(other)) {
            ++picked_here;
            continue;
          }
          // The fillet runs on along an edge that continues this one tangentially.
          const std::optional<gp_Dir> next =
              tangent_at(TopoDS::Edge(other), vertex);
          if (along && next && std::abs(along->Dot(*next)) >= std::cos(M_PI / 36)) {
            continued = true;
          }
        }
        if (picked_here != 1 || continued) {
          continue;
        }
        const TopTools_ListOfShape *walls = faces_of_vertex.Seek(vertex);
        if (walls == nullptr) {
          continue;
        }
        const gp_Pnt p = BRep_Tool::Pnt(vertex);
        for (const TopoDS_Shape &face : *walls) {
          if (holds_picked(face)) {
            continue;
          }
          out.push_back(WallEnd{TopoDS::Face(face), p});
        }
      }
    }
    return out;
}

} // namespace

namespace {
// A corner between two picked edges at which `junction_fillet` cannot make the
// rounds meet. `upright`: the edge below it is square to both picked edges, as
// at a corner of an extruded sketch.
struct BlockedCorner {
  gp_Pnt point;
  bool upright;
};

std::unique_ptr<Shape> junction_fillet(const Shape &s,
                                       const std::vector<TopoDS_Edge> &picked,
                                       double r, rust::Str tag,
                                       std::vector<BlockedCorner> *blocked = nullptr);
} // namespace

rust::Vec<double> blocked_corners(const Shape &s,
                                  rust::Slice<const std::size_t> edges) {
  return guarded([&] {
    const std::vector<TopoDS_Edge> all = listed_edges(s.shape);
    std::vector<TopoDS_Edge> picked;
    for (std::size_t i : edges) {
      if (i >= all.size()) {
        throw UserError("edge index " + std::to_string(i) +
                        " is out of range; the shape has " +
                        std::to_string(all.size()) + " edges.");
      }
      picked.push_back(all[i]);
    }
    std::vector<BlockedCorner> corners;
    junction_fillet(s, picked, 1.0, rust::Str(), &corners);
    rust::Vec<double> out;
    for (const BlockedCorner &corner : corners) {
      out.push_back(corner.point.X());
      out.push_back(corner.point.Y());
      out.push_back(corner.point.Z());
      out.push_back(corner.upright ? 1.0 : 0.0);
    }
    return out;
  });
}

rust::Vec<double> end_walls(const Shape &s,
                            rust::Slice<const std::size_t> edges) {
  return guarded([&] {
    const std::vector<TopoDS_Edge> all = listed_edges(s.shape);
    std::vector<TopoDS_Edge> picked;
    for (std::size_t i : edges) {
      if (i >= all.size()) {
        throw UserError("edge index " + std::to_string(i) +
                        " is out of range; the shape has " +
                        std::to_string(all.size()) + " edges.");
      }
      picked.push_back(all[i]);
    }
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, faces);
    rust::Vec<double> out;
    for (const WallEnd &end : wall_ends(s.shape, picked)) {
      out.push_back(static_cast<double>(faces.FindIndex(end.face) - 1));
      out.push_back(end.point.X());
      out.push_back(end.point.Y());
      out.push_back(end.point.Z());
    }
    return out;
  });
}

rust::Vec<double> side_widths(const Shape &s,
                              rust::Slice<const std::size_t> edges,
                              double max) {
  return guarded([&] {
    const std::vector<TopoDS_Edge> all = listed_edges(s.shape);
    for (std::size_t i : edges) {
      if (i >= all.size()) {
        throw UserError("edge index " + std::to_string(i) +
                        " is out of range; the shape has " +
                        std::to_string(all.size()) + " edges.");
      }
    }
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, faces);
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    rust::Vec<double> out;
    for (std::size_t i : edges) {
      const TopoDS_Edge &edge = all[i];
      if (BRep_Tool::Degenerated(edge)) {
        continue;
      }
      TopoDS_Vertex e0;
      TopoDS_Vertex e1;
      TopExp::Vertices(edge, e0, e1);
      const TopTools_ListOfShape *beside = faces_of_edge.Seek(edge);
      if (beside == nullptr) {
        continue;
      }
      std::vector<gp_Pnt> inner;
      {
        const BRepAdaptor_Curve curve(edge);
        const double t0 = curve.FirstParameter();
        const double t1 = curve.LastParameter();
        for (double f : {0.25, 0.5, 0.75}) {
          inner.push_back(curve.Value(t0 + f * (t1 - t0)));
        }
      }
      for (const TopoDS_Shape &face : *beside) {
        // Width across the edge: the distance to the face edges that share no vertex with
        // it (the far rim of a wall strip above a junction edge), from inner points.
        double width = -1.0;
        gp_Pnt at;
        for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
          const TopoDS_Edge &other = TopoDS::Edge(ex.Current());
          if (other.IsSame(edge) || BRep_Tool::Degenerated(other)) {
            continue;
          }
          TopoDS_Vertex a;
          TopoDS_Vertex b;
          TopExp::Vertices(other, a, b);
          const auto touches = [&](const TopoDS_Vertex &v) {
            return !v.IsNull() && (v.IsSame(e0) || v.IsSame(e1));
          };
          if (touches(a) || touches(b)) {
            continue;
          }
          // Measured from inner points of the edge: a face that is narrow only at an
          // end of the edge is a ledge at the end, not a narrow side.
          for (const gp_Pnt &p : inner) {
            BRepExtrema_DistShapeShape dist(BRepBuilderAPI_MakeVertex(p).Vertex(),
                                            other);
            if (dist.IsDone() && dist.NbSolution() > 0 &&
                (width < 0.0 || dist.Value() < width)) {
              width = dist.Value();
              at = gp_Pnt((p.XYZ() + dist.PointOnShape2(1).XYZ()) / 2.0);
            }
          }
        }
        if (width > 1e-6 && width < max) {
          out.push_back(static_cast<double>(i));
          out.push_back(static_cast<double>(faces.FindIndex(face) - 1));
          out.push_back(width);
          out.push_back(at.X());
          out.push_back(at.Y());
          out.push_back(at.Z());
        }
      }
    }
    return out;
  });
}

rust::Vec<std::size_t> face_edges(const Shape &s, std::size_t index) {
  return guarded([&] {
    TopTools_IndexedMapOfShape all;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all);
    if (index >= static_cast<std::size_t>(all.Extent())) {
      throw UserError("face index " + std::to_string(index) +
                      " is out of range; the shape has " +
                      std::to_string(all.Extent()) + " faces.");
    }
    const TopoDS_Shape &face = all(static_cast<int>(index) + 1);
    const std::vector<TopoDS_Edge> edges = listed_edges(s.shape);
    std::vector<std::size_t> found;
    for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
      for (std::size_t i = 0; i < edges.size(); ++i) {
        if (edges[i].IsSame(ex.Current())) {
          found.push_back(i);
          break;
        }
      }
    }
    std::sort(found.begin(), found.end());
    found.erase(std::unique(found.begin(), found.end()), found.end());
    rust::Vec<std::size_t> out;
    for (std::size_t i : found) {
      out.push_back(i);
    }
    return out;
  });
}

namespace {

// The result of `mk` (a fillet or chamfer maker that is done): moves the tags
// of `s` through its history and tags the faces generated from the contour
// edges (the picked edges and their tangent continuations) and their vertices,
// plus the edges of those faces.
template <typename Maker>
std::unique_ptr<Shape> tagged_edge_feature(Maker &mk, const Shape &s,
                                           const std::vector<TopoDS_Edge> &picked,
                                           rust::Str tag) {
  auto out = std::make_unique<Shape>(Shape{mk.Shape(), TagMap()});
  out->tags = propagate(mk, {&s}, out->shape);
  if (tag.empty()) {
    return out;
  }
  const std::vector<std::string> tags{std::string(tag)};
  TopTools_IndexedMapOfShape present;
  TopExp::MapShapes(out->shape, TopAbs_FACE, present);
  auto tag_generated = [&](const TopoDS_Shape &from) {
    const TopTools_ListOfShape &generated = mk.Generated(from);
    for (TopTools_ListOfShape::Iterator g(generated); g.More(); g.Next()) {
      const TopoDS_Shape &face = g.Value();
      if (face.ShapeType() != TopAbs_FACE || !present.Contains(face)) {
        continue;
      }
      add_tags(out->tags, face, tags);
      TopTools_IndexedMapOfShape face_edges;
      TopExp::MapShapes(face, TopAbs_EDGE, face_edges);
      for (int i = 1; i <= face_edges.Extent(); ++i) {
        add_tags(out->tags, face_edges(i), tags);
      }
    }
  };
  // The contours hold the picked edges plus the edges OCCT added along tangent
  // continuations; the feature makes a face on each of them.
  std::vector<TopoDS_Edge> contour_edges = picked;
  for (int c = 1; c <= mk.NbContours(); ++c) {
    for (int e = 1; e <= mk.NbEdges(c); ++e) {
      contour_edges.push_back(mk.Edge(c, e));
    }
  }
  TopTools_IndexedMapOfShape sources;
  for (const TopoDS_Edge &edge : contour_edges) {
    sources.Add(edge);
    TopExp::MapShapes(edge, TopAbs_VERTEX, sources);
  }
  for (int i = 1; i <= sources.Extent(); ++i) {
    tag_generated(sources(i));
  }
  return out;
}

// Builds `mk` (a fillet or chamfer maker with its edges added) and returns its
// tagged result (tagged_edge_feature).
template <typename Maker>
std::unique_ptr<Shape> finish_edge_feature(Maker &mk, const Shape &s,
                                           const std::vector<TopoDS_Edge> &picked,
                                           rust::Str tag, const char *name) {
  mk.Build();
  if (!mk.IsDone()) {
    throw std::runtime_error(std::string(name) + " did not finish");
  }
  return tagged_edge_feature(mk, s, picked, tag);
}

// The words of a failed fillet contour's status (FilletFaultStatus on the Rust
// side).
const char *fault_status_text(ChFiDS_ErrorStatus status) {
  switch (status) {
  case ChFiDS_StartsolFailure:
    return "no starting solution";
  case ChFiDS_WalkingFailure:
    return "walking failure";
  case ChFiDS_TwistedSurface:
    return "twisted surface";
  default:
    return "error";
  }
}

// The contours of the failed fillet `mk` that OCCT reports as failed, as
// "OCCT's failing contours: [edges 3 7: no starting solution] [edges 12:
// walking failure]" (edge indices into listed_edges of `shape`;
// KernelError::fillet_faults reads it), or "" when OCCT reports none.
std::string faulty_contours(BRepFilletAPI_MakeFillet &mk,
                            const TopoDS_Shape &shape) {
  const std::vector<TopoDS_Edge> all = listed_edges(shape);
  std::ostringstream out;
  for (int i = 1; i <= mk.NbFaultyContours(); ++i) {
    const int contour = mk.FaultyContour(i);
    // OCCT reads the contour's spine unchecked.
    if (contour < 1 || contour > mk.NbContours()) {
      continue;
    }
    std::ostringstream edges;
    for (int e = 1; e <= mk.NbEdges(contour); ++e) {
      const TopoDS_Edge edge = mk.Edge(contour, e);
      for (std::size_t k = 0; k < all.size(); ++k) {
        if (all[k].IsSame(edge)) {
          edges << ' ' << k;
          break;
        }
      }
    }
    if (edges.str().empty()) {
      continue;
    }
    out << " [edges" << edges.str() << ": "
        << fault_status_text(mk.StripeStatus(contour)) << ']';
  }
  return out.str().empty() ? std::string()
                           : "OCCT's failing contours:" + out.str();
}

// finish_edge_feature of a fillet: a failed build names OCCT's faulty contours.
std::unique_ptr<Shape> finish_fillet(BRepFilletAPI_MakeFillet &mk, const Shape &s,
                                     const std::vector<TopoDS_Edge> &picked,
                                     rust::Str tag) {
  mk.Build();
  if (!mk.IsDone()) {
    std::string message = "BRepFilletAPI_MakeFillet did not finish";
    const std::string faults = faulty_contours(mk, s.shape);
    if (!faults.empty()) {
      message += ". " + faults;
    }
    throw std::runtime_error(message);
  }
  return tagged_edge_feature(mk, s, picked, tag);
}

// Largest tolerance of an edge or vertex of `s`.
double max_tolerance(const TopoDS_Shape &s) {
  double worst = 0.0;
  for (TopExp_Explorer e(s, TopAbs_EDGE); e.More(); e.Next()) {
    worst = std::max(worst, BRep_Tool::Tolerance(TopoDS::Edge(e.Current())));
  }
  for (TopExp_Explorer v(s, TopAbs_VERTEX); v.More(); v.Next()) {
    worst = std::max(worst, BRep_Tool::Tolerance(TopoDS::Vertex(v.Current())));
  }
  return worst;
}

// Largest distance by which the faces of `s` may fail to close up: the largest
// edge or vertex tolerance, except at the vertex of a cross edge. A fillet can
// split its round with short cross edges whose two ends lie apart but are one
// vertex (often marked degenerated): that vertex joins both rails of the
// round, and its tolerance is as large as the round is wide. Such a vertex
// counts with the largest distance from an edge end there to the nearer end of
// a cross edge, and, on each wire of each face, from an edge end (its pcurve)
// to the nearest other edge end of the wire at that vertex: zero when every
// rail and cross edge meets the next one.
double face_gap(const TopoDS_Shape &s) {
  double worst = 0.0;
  TopTools_IndexedDataMapOfShapeListOfShape edge_faces;
  TopExp::MapShapesAndAncestors(s, TopAbs_EDGE, TopAbs_FACE, edge_faces);
  // Per vertex: the 3D ends of its edges, and the ends of its cross edges.
  struct Ends {
    std::vector<gp_Pnt> ends;
    std::vector<gp_Pnt> cross;
  };
  std::map<const TopoDS_TShape *, Ends> at;
  for (int i = 1; i <= edge_faces.Extent(); ++i) {
    const TopoDS_Edge edge = TopoDS::Edge(edge_faces.FindKey(i));
    worst = std::max(worst, BRep_Tool::Tolerance(edge));
    TopoDS_Vertex v_first, v_last;
    TopExp::Vertices(edge, v_first, v_last);
    if (v_first.IsNull() || v_last.IsNull()) {
      continue;
    }
    // The 3D curve; for an edge without one, its curve on a face. An edge that
    // has neither adds no ends; one that OCCT cannot evaluate counts with the
    // tolerances of its vertices.
    const TopoDS_Edge forward = TopoDS::Edge(edge.Oriented(TopAbs_FORWARD));
    const bool has_curve = !BRep_Tool::Degenerated(edge) && BRep_Tool::IsGeometric(edge);
    if (!has_curve && edge_faces.FindFromIndex(i).IsEmpty()) {
      continue;
    }
    gp_Pnt p_first;
    gp_Pnt p_last;
    try {
      const BRepAdaptor_Curve curve =
          has_curve
              ? BRepAdaptor_Curve(forward)
              : BRepAdaptor_Curve(forward, TopoDS::Face(edge_faces.FindFromIndex(i).First()));
      p_first = curve.Value(curve.FirstParameter());
      p_last = curve.Value(curve.LastParameter());
    } catch (const Standard_Failure &) {
      worst = std::max({worst, BRep_Tool::Tolerance(v_first), BRep_Tool::Tolerance(v_last)});
      continue;
    }
    at[v_first.TShape().get()].ends.push_back(p_first);
    at[v_last.TShape().get()].ends.push_back(p_last);
    if (v_first.IsSame(v_last) &&
        p_first.Distance(p_last) > BRep_Tool::Tolerance(edge)) {
      Ends &both = at[v_first.TShape().get()];
      both.cross.push_back(p_first);
      both.cross.push_back(p_last);
    }
  }
  TopTools_IndexedMapOfShape vertices;
  TopExp::MapShapes(s, TopAbs_VERTEX, vertices);
  std::set<const TopoDS_TShape *> split;
  for (int i = 1; i <= vertices.Extent(); ++i) {
    const TopoDS_Vertex vertex = TopoDS::Vertex(vertices(i));
    const auto found = at.find(vertex.TShape().get());
    if (found == at.end() || found->second.cross.empty()) {
      worst = std::max(worst, BRep_Tool::Tolerance(vertex));
      continue;
    }
    split.insert(found->first);
    for (const gp_Pnt &p : found->second.ends) {
      double nearest = std::numeric_limits<double>::infinity();
      for (const gp_Pnt &q : found->second.cross) {
        nearest = std::min(nearest, p.Distance(q));
      }
      worst = std::max(worst, nearest);
    }
  }
  if (split.empty()) {
    return worst;
  }
  for (TopExp_Explorer f(s, TopAbs_FACE); f.More(); f.Next()) {
    const TopoDS_Face face = TopoDS::Face(f.Current());
    const Handle(Geom_Surface) surface = BRep_Tool::Surface(face);
    if (surface.IsNull()) {
      continue;
    }
    for (TopoDS_Iterator w(face); w.More(); w.Next()) {
      if (w.Value().ShapeType() != TopAbs_WIRE) {
        continue;
      }
      std::map<const TopoDS_TShape *, std::vector<gp_Pnt>> ends;
      for (TopoDS_Iterator e(w.Value()); e.More(); e.Next()) {
        if (e.Value().ShapeType() != TopAbs_EDGE) {
          continue;
        }
        const TopoDS_Edge edge = TopoDS::Edge(e.Value());
        double first = 0.0;
        double last = 0.0;
        const Handle(Geom2d_Curve) pcurve =
            BRep_Tool::CurveOnSurface(edge, face, first, last);
        if (pcurve.IsNull()) {
          continue;
        }
        for (TopoDS_Iterator v(edge, false, false); v.More(); v.Next()) {
          const TopoDS_Vertex vertex = TopoDS::Vertex(v.Value());
          if ((vertex.Orientation() != TopAbs_FORWARD &&
               vertex.Orientation() != TopAbs_REVERSED) ||
              split.count(vertex.TShape().get()) == 0) {
            continue;
          }
          // An end that OCCT cannot place counts with the vertex's tolerance.
          try {
            const gp_Pnt2d uv =
                pcurve->Value(BRep_Tool::Parameter(vertex, edge, face));
            ends[vertex.TShape().get()].push_back(surface->Value(uv.X(), uv.Y()));
          } catch (const Standard_Failure &) {
            worst = std::max(worst, BRep_Tool::Tolerance(vertex));
          }
        }
      }
      for (const auto &[vertex, points] : ends) {
        if (points.size() < 2) {
          continue;
        }
        for (std::size_t a = 0; a < points.size(); ++a) {
          double nearest = std::numeric_limits<double>::infinity();
          for (std::size_t b = 0; b < points.size(); ++b) {
            if (a != b) {
              nearest = std::min(nearest, points[a].Distance(points[b]));
            }
          }
          worst = std::max(worst, nearest);
        }
      }
    }
  }
  return worst;
}

double shape_volume(const TopoDS_Shape &s) {
  GProp_GProps props;
  BRepGProp::VolumeProperties(s, props);
  return props.Mass();
}

// True when `p` lies inside `face` (on its surface within 1e-6, not on its
// boundary). A face of a periodic surface
// may have a u range past one period (a wall merged with the boss face above
// it), so u is also tried one period lower and higher.
bool inside_face(const TopoDS_Face &face, const gp_Pnt &p) {
  TopLoc_Location loc;
  const Handle(Geom_Surface) surface = BRep_Tool::Surface(face, loc);
  const gp_Pnt local = p.Transformed(loc.Transformation().Inverted());
  ShapeAnalysis_Surface analysis(surface);
  const gp_Pnt2d uv = analysis.ValueOfUV(local, 1e-6);
  if (analysis.Gap() > 1e-6) {
    return false;
  }
  const double period = surface->IsUPeriodic() ? surface->UPeriod() : 0.0;
  for (const double shift : {0.0, -period, period}) {
    BRepClass_FaceClassifier inside(face, gp_Pnt2d(uv.X() + shift, uv.Y()),
                                    1e-6);
    if (inside.State() == TopAbs_IN) {
      return true;
    }
    if (period == 0.0) {
      break;
    }
  }
  return false;
}

// True when the faces lie on one plane or one cylinder.
bool same_surface(const TopoDS_Face &a, const TopoDS_Face &b) {
  BRepAdaptor_Surface sa(a, Standard_False);
  BRepAdaptor_Surface sb(b, Standard_False);
  if (sa.GetType() == GeomAbs_Plane && sb.GetType() == GeomAbs_Plane) {
    const gp_Pln pa = sa.Plane();
    return pa.Axis().IsParallel(sb.Plane().Axis(), 1e-9) &&
           pa.Distance(sb.Plane().Location()) <= 1e-7;
  }
  if (sa.GetType() == GeomAbs_Cylinder && sb.GetType() == GeomAbs_Cylinder) {
    const gp_Cylinder ca = sa.Cylinder();
    const gp_Cylinder cb = sb.Cylinder();
    return std::abs(ca.Radius() - cb.Radius()) <= 1e-7 &&
           ca.Axis().IsParallel(cb.Axis(), 1e-9) &&
           gp_Lin(ca.Axis()).Distance(cb.Location()) <= 1e-7;
  }
  return false;
}

// Section of a fillet with radius `r` across an edge at `p0`, in the plane
// square to the edge direction `d`: the corner region between the two faces
// and the fillet arc tangent to both.
struct FilletSection {
  TopoDS_Face face;
  gp_Pnt centre;  // centre of the fillet arc
  gp_Pnt feet[2]; // where the fillet arc touches faces[0] and faces[1]
};

// The section at `p0`, or nothing when a face's trace in the section plane is
// not a line or circle that stays the same along the edge. A straight edge
// (`arc_axis` null) takes planes and cylinders parallel to it; an arc around
// `arc_axis` takes the plane of the arc and the cylinder coaxial with it
// through the arc (both traces are lines in the section plane, which holds
// the axis). `param_on(face)` is the edge parameter at `p0` on `face`.
std::optional<FilletSection>
fillet_section(const TopoDS_Edge &edge, const TopoDS_Face faces[2], double r,
               bool concave, const gp_Pnt &p0, const gp_Dir &d,
               const gp_Ax1 *arc_axis,
               const std::function<double(const TopoDS_Face &)> &param_on) {
  const double side = concave ? 1.0 : -1.0;
  const gp_Ax3 frame(p0, d);
  const gp_Dir x = frame.XDirection();
  const gp_Dir y = frame.YDirection();
  auto to2d = [&](const gp_Pnt &p) {
    const gp_Vec v(p0, p);
    return gp_Pnt2d(v.Dot(x), v.Dot(y));
  };
  auto to3d = [&](const gp_Pnt2d &q) {
    return p0.Translated(gp_Vec(x) * q.X() + gp_Vec(y) * q.Y());
  };
  struct Curve {
    bool circle;
    gp_Pnt2d point; // a point of the line, or the circle centre
    gp_Dir2d dir;   // line direction
    double radius;
  };
  Curve curves[2];
  Handle(Geom2d_Curve) offsets[2];
  for (int i = 0; i < 2; ++i) {
    const TopoDS_Face &face = faces[i];
    double first = 0.0;
    double last = 0.0;
    const Handle(Geom2d_Curve) pcurve =
        BRep_Tool::CurveOnSurface(edge, face, first, last);
    if (pcurve.IsNull()) {
      return std::nullopt;
    }
    const gp_Pnt2d uv = pcurve->Value(param_on(face));
    BRepAdaptor_Surface surface(face);
    gp_Pnt on;
    gp_Vec du, dv;
    surface.D1(uv.X(), uv.Y(), on, du, dv);
    const gp_Vec nv = du.Crossed(dv);
    if (nv.Magnitude() <= 1e-12) {
      return std::nullopt;
    }
    gp_Dir n(nv);
    if (face.Orientation() == TopAbs_REVERSED) {
      n.Reverse();
    }
    if (std::abs(n.Dot(d)) > 1e-9) {
      return std::nullopt;
    }
    const gp_Vec2d n2d(n.Dot(x), n.Dot(y));
    bool straight = surface.GetType() == GeomAbs_Plane;
    if (arc_axis != nullptr) {
      if (surface.GetType() == GeomAbs_Plane) {
        straight = std::abs(n.Dot(arc_axis->Direction())) >= 1.0 - 1e-9;
      } else if (surface.GetType() == GeomAbs_Cylinder) {
        const gp_Cylinder cylinder = surface.Cylinder();
        straight = cylinder.Axis().IsParallel(*arc_axis, 1e-9) &&
                   gp_Lin(*arc_axis).Distance(cylinder.Location()) <= 1e-7 &&
                   std::abs(gp_Lin(*arc_axis).Distance(p0) - cylinder.Radius()) <= 1e-7;
      }
      if (!straight) {
        return std::nullopt;
      }
    }
    if (straight) {
      const gp_Dir2d along(-n2d.Y(), n2d.X());
      curves[i] = Curve{false, gp_Pnt2d(0.0, 0.0), along, 0.0};
      offsets[i] = new Geom2d_Line(
          gp_Pnt2d(0.0, 0.0).Translated(n2d * (side * r)), along);
    } else if (surface.GetType() == GeomAbs_Cylinder) {
      const gp_Cylinder cylinder = surface.Cylinder();
      if (std::abs(cylinder.Axis().Direction().Dot(d)) < 1.0 - 1e-9) {
        return std::nullopt;
      }
      const gp_Pnt2d centre = to2d(cylinder.Location());
      const double radius = cylinder.Radius();
      // +1 when the outward normal points away from the axis.
      const double away =
          gp_Vec2d(centre, gp_Pnt2d(0.0, 0.0)).Dot(n2d) > 0.0 ? 1.0 : -1.0;
      const double offset_radius = radius + side * away * r;
      if (offset_radius <= Precision::Confusion()) {
        return std::nullopt;
      }
      curves[i] = Curve{true, centre, gp_Dir2d(1.0, 0.0), radius};
      offsets[i] = new Geom2d_Circle(
          gp_Circ2d(gp_Ax2d(centre, gp_Dir2d(1.0, 0.0)), offset_radius));
    } else {
      return std::nullopt;
    }
  }
  Geom2dAPI_InterCurveCurve inter(offsets[0], offsets[1], 1e-9);
  if (inter.NbPoints() == 0) {
    return std::nullopt;
  }
  gp_Pnt2d centre = inter.Point(1);
  for (int i = 2; i <= inter.NbPoints(); ++i) {
    if (inter.Point(i).SquareDistance(gp_Pnt2d(0.0, 0.0)) <
        centre.SquareDistance(gp_Pnt2d(0.0, 0.0))) {
      centre = inter.Point(i);
    }
  }
  auto foot = [&](const Curve &c) {
    if (!c.circle) {
      const gp_Vec2d along(c.dir);
      return c.point.Translated(along * gp_Vec2d(c.point, centre).Dot(along));
    }
    const gp_Vec2d out(c.point, centre);
    return c.point.Translated(out.Normalized() * c.radius);
  };
  const gp_Pnt2d feet[2] = {foot(curves[0]), foot(curves[1])};
  // Arc of a circle with centre `c` from `a` to `b` (shorter than a half turn).
  auto arc = [&](const gp_Pnt2d &c, double radius, const gp_Pnt2d &a,
                 const gp_Pnt2d &b) -> std::optional<TopoDS_Edge> {
    const gp_Vec2d to_mid(c, gp_Pnt2d((a.XY() + b.XY()) / 2.0));
    if (to_mid.Magnitude() <= 1e-9) {
      return std::nullopt;
    }
    const gp_Pnt2d mid = c.Translated(to_mid.Normalized() * radius);
    GC_MakeArcOfCircle mk(to3d(a), to3d(mid), to3d(b));
    if (!mk.IsDone()) {
      return std::nullopt;
    }
    return BRepBuilderAPI_MakeEdge(mk.Value()).Edge();
  };
  // Section: the corner point, along face 0 to its foot, the fillet arc, along
  // face 1 back to the corner.
  const gp_Pnt2d corner(0.0, 0.0);
  BRepBuilderAPI_MakeWire wire;
  std::optional<TopoDS_Edge> sides[2];
  for (int i = 0; i < 2; ++i) {
    if (curves[i].circle) {
      sides[i] = arc(curves[i].point, curves[i].radius, corner, feet[i]);
    } else if (corner.Distance(feet[i]) > Precision::Confusion()) {
      sides[i] = BRepBuilderAPI_MakeEdge(p0, to3d(feet[i])).Edge();
    }
    if (!sides[i]) {
      return std::nullopt;
    }
  }
  const std::optional<TopoDS_Edge> fillet_arc = arc(centre, r, feet[0], feet[1]);
  if (!fillet_arc) {
    return std::nullopt;
  }
  wire.Add(*sides[0]);
  wire.Add(*fillet_arc);
  wire.Add(*sides[1]);
  if (!wire.IsDone()) {
    return std::nullopt;
  }
  BRepBuilderAPI_MakeFace section(wire.Wire(), Standard_True);
  if (!section.IsDone()) {
    return std::nullopt;
  }
  return FilletSection{section.Face(), to3d(centre), {to3d(feet[0]), to3d(feet[1])}};
}

// The fillet of one straight edge as a solid piece to fuse or cut.
struct CornerPiece {
  TopoDS_Shape prism;
  bool fuse;
  gp_Ax1 axis; // axis of the fillet cylinder
  double volume;
};

// The corner piece of a fillet with radius `r` on `edge`, or nothing when the
// edge is not straight between two faces (planes or cylinders) parallel to it,
// with planes square to it at both ends. Then every section across the edge
// is the same: two lines or circles and the fillet arc tangent to both.
std::optional<CornerPiece>
corner_piece(const TopoDS_Edge &edge, double r,
             const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_edge,
             const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_vertex) {
  if (BRep_Tool::Degenerated(edge) ||
      BRepAdaptor_Curve(edge).GetType() != GeomAbs_Line) {
    return std::nullopt;
  }
  const TopTools_ListOfShape *fs = faces_of_edge.Seek(edge);
  if (fs == nullptr || fs->Extent() != 2) {
    return std::nullopt;
  }
  const TopoDS_Face faces[2] = {TopoDS::Face(fs->First()),
                                TopoDS::Face(fs->Last())};
  TopoDS_Vertex v0, v1;
  TopExp::Vertices(edge, v0, v1);
  const gp_Pnt p0 = BRep_Tool::Pnt(v0);
  const gp_Pnt p1 = BRep_Tool::Pnt(v1);
  const double length = p0.Distance(p1);
  if (length <= Precision::Confusion()) {
    return std::nullopt;
  }
  const gp_Dir d(gp_Vec(p0, p1));
  const ChFiDS_TypeOfConcavity type =
      ChFi3d::DefineConnectType(edge, faces[0], faces[1], 1e-6, Standard_True);
  if (type != ChFiDS_Concave && type != ChFiDS_Convex) {
    return std::nullopt;
  }
  // The fillet centre is offset by r from both faces: into the air for a
  // concave edge (the fillet adds material), into the material for a convex one.
  const bool concave = type == ChFiDS_Concave;
  for (const TopoDS_Vertex &v : {v0, v1}) {
    bool square_end = false;
    for (const TopoDS_Shape &f : faces_of_vertex.FindFromKey(v)) {
      if (f.IsSame(faces[0]) || f.IsSame(faces[1])) {
        continue;
      }
      const TopoDS_Face face = TopoDS::Face(f);
      if (same_surface(face, faces[0]) || same_surface(face, faces[1])) {
        continue;
      }
      BRepAdaptor_Surface end(face, Standard_False);
      if (end.GetType() != GeomAbs_Plane ||
          std::abs(end.Plane().Axis().Direction().Dot(d)) < 1.0 - 1e-9) {
        return std::nullopt;
      }
      square_end = true;
    }
    if (!square_end) {
      return std::nullopt;
    }
  }
  const std::optional<FilletSection> section = fillet_section(
      edge, faces, r, concave, p0, d, nullptr,
      [&](const TopoDS_Face &face) { return BRep_Tool::Parameter(v0, edge, face); });
  if (!section) {
    return std::nullopt;
  }
  // The fillet must stay on its faces over the whole edge.
  for (int i = 0; i < 2; ++i) {
    for (const double t : {0.02, 0.5, 0.98}) {
      const gp_Pnt p = section->feet[i].Translated(gp_Vec(d) * (t * length));
      if (!inside_face(faces[i], p)) {
        return std::nullopt;
      }
    }
  }
  BRepPrimAPI_MakePrism prism(section->face, gp_Vec(d) * length);
  if (!prism.IsDone()) {
    return std::nullopt;
  }
  const double volume = std::abs(shape_volume(prism.Shape()));
  return CornerPiece{prism.Shape(), concave, gp_Ax1(section->centre, d), volume};
}

// Fillet of straight edges between planes or cylinders parallel to them, such
// as the vertical corners of a pocket that ends at a round boss. The fillet is
// the corner piece of every edge, fused (concave edge) or cut (convex edge).
// BRepFilletAPI_MakeFillet fails on some of these corners, depending on how
// the cylinder face is parametrized. Returns null when an edge is not of this
// kind or the result is not a valid solid with the expected volume.
std::unique_ptr<Shape> corner_fillet(const Shape &s,
                                     const std::vector<TopoDS_Edge> &picked,
                                     double r, rust::Str tag) {
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                      faces_of_edge);
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_vertex;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_FACE,
                                      faces_of_vertex);
  std::vector<CornerPiece> pieces;
  double change = 0.0;
  for (const TopoDS_Edge &edge : picked) {
    std::optional<CornerPiece> piece =
        corner_piece(edge, r, faces_of_edge, faces_of_vertex);
    if (!piece) {
      return nullptr;
    }
    // Fillets that meet (both sides of a strip) are a full round, not this.
    for (const CornerPiece &other : pieces) {
      BRepExtrema_DistShapeShape dist(other.prism, piece->prism);
      if (!dist.IsDone() || dist.Value() <= 1e-6) {
        return nullptr;
      }
    }
    change += piece->fuse ? piece->volume : -piece->volume;
    pieces.push_back(*piece);
  }
  auto out = std::make_unique<Shape>(s);
  for (const CornerPiece &piece : pieces) {
    out = boolean_shapes(*out, Shape{piece.prism, TagMap()},
                         piece.fuse ? 0 : 1);
  }
  const double before = shape_volume(s.shape);
  if (!shape_valid(*out) ||
      count(out->shape, TopAbs_SOLID) != count(s.shape, TopAbs_SOLID) ||
      std::abs(shape_volume(out->shape) - before - change) >
          1e-7 * std::max(1.0, std::abs(before))) {
    return nullptr;
  }
  if (tag.empty()) {
    return out;
  }
  const std::vector<std::string> tags{std::string(tag)};
  for (TopExp_Explorer f(out->shape, TopAbs_FACE); f.More(); f.Next()) {
    BRepAdaptor_Surface surface(TopoDS::Face(f.Current()));
    if (surface.GetType() != GeomAbs_Cylinder) {
      continue;
    }
    const gp_Cylinder cylinder = surface.Cylinder();
    for (const CornerPiece &piece : pieces) {
      if (std::abs(cylinder.Radius() - r) <= 1e-7 * std::max(1.0, r) &&
          cylinder.Axis().IsParallel(piece.axis, 1e-9) &&
          gp_Lin(piece.axis).Distance(cylinder.Location()) <= 1e-6) {
        add_tags(out->tags, f.Current(), tags);
        for (TopExp_Explorer e(f.Current(), TopAbs_EDGE); e.More(); e.Next()) {
          add_tags(out->tags, e.Current(), tags);
        }
      }
    }
  }
  return out;
}

// The material side of the surface of a wall: a solid that holds the part of
// `bounds` behind the wall, and the depth of a point behind the surface.
struct MaterialSide {
  TopoDS_Shape solid;
  std::function<double(const gp_Pnt &)> depth;
};

// Material side of a planar, cylindrical or conical `wall` inside `bounds`;
// none for other surfaces.
std::optional<MaterialSide> material_side(const TopoDS_Face &wall,
                                          const Bnd_Box &bounds) {
  BRepGProp_Face gf(wall);
  double u1, u2, v1, v2;
  gf.Bounds(u1, u2, v1, v2);
  gp_Pnt at;
  gp_Vec normal;
  gf.Normal((u1 + u2) / 2, (v1 + v2) / 2, at, normal);
  if (normal.Magnitude() <= 1e-12) {
    return std::nullopt;
  }
  const gp_Dir out(normal);
  double x0, y0, z0, x1, y1, z1;
  bounds.Get(x0, y0, z0, x1, y1, z1);
  const gp_Pnt lo(x0, y0, z0);
  const gp_Pnt hi(x1, y1, z1);
  const double size = 2.0 * lo.Distance(hi) + 1.0;
  const gp_Pnt middle((lo.XYZ() + hi.XYZ()) / 2.0);
  const BRepAdaptor_Surface surface(wall);
  if (surface.GetType() == GeomAbs_Plane) {
    const gp_Pln plane = surface.Plane();
    const gp_Pnt origin = plane.Location();
    // A box behind the plane, its top face on the plane, around `bounds`.
    const gp_Dir z = out.Reversed();
    const gp_Dir x = plane.Position().XDirection();
    const gp_Dir y = z.Crossed(x);
    const gp_Vec to_middle(origin, middle);
    const gp_Pnt base = origin.Translated(gp_Vec(x) * (to_middle.Dot(gp_Vec(x)) - size))
                            .Translated(gp_Vec(y) * (to_middle.Dot(gp_Vec(y)) - size));
    BRepPrimAPI_MakeBox box(gp_Ax2(base, z, x), 2.0 * size, 2.0 * size, size);
    return MaterialSide{box.Shape(), [origin, out](const gp_Pnt &p) {
                          return -gp_Vec(origin, p).Dot(gp_Vec(out));
                        }};
  }
  if (surface.GetType() != GeomAbs_Cylinder && surface.GetType() != GeomAbs_Cone) {
    return std::nullopt;
  }
  // A cylinder or cone: radius r0 + v · slope at the axial coordinate v from
  // the axis location (slope 0 for a cylinder).
  const bool cone = surface.GetType() == GeomAbs_Cone;
  const gp_Ax3 position = cone ? surface.Cone().Position() : surface.Cylinder().Position();
  const double r0 = cone ? surface.Cone().RefRadius() : surface.Cylinder().Radius();
  const double angle = cone ? surface.Cone().SemiAngle() : 0.0;
  const double slope = std::tan(angle);
  const gp_Ax1 axis = position.Axis();
  const gp_Vec dir(axis.Direction());
  const gp_Lin line(axis);
  auto axial = [axis, dir](const gp_Pnt &p) {
    return gp_Vec(axis.Location(), p).Dot(dir);
  };
  // The outward normal points away from the axis on a boss, toward it in a hole.
  const gp_Vec radial(axis.Location().Translated(dir * axial(at)), at);
  const bool boss = radial.Dot(gp_Vec(out)) > 0.0;
  const double along = axial(middle);
  double v_lo = along - size;
  double v_hi = along + size;
  // A cone stops at its apex: the other nappe is no part of the wall.
  if (cone) {
    const double apex = -r0 / slope;
    if (slope > 0.0) {
      v_lo = std::max(v_lo, apex);
    } else {
      v_hi = std::min(v_hi, apex);
    }
  }
  if (v_hi - v_lo <= Precision::Confusion()) {
    return std::nullopt;
  }
  // BRepPrimAPI_MakeCone takes a radius of exactly 0 (the apex), but not one
  // near it.
  auto radius_at = [&](double v) {
    const double radius = r0 + v * slope;
    return radius <= Precision::Confusion() ? 0.0 : radius;
  };
  const gp_Pnt start = axis.Location().Translated(dir * v_lo);
  const gp_Ax2 base(start, axis.Direction(), position.XDirection());
  TopoDS_Shape rod =
      cone ? BRepPrimAPI_MakeCone(base, radius_at(v_lo), radius_at(v_hi), v_hi - v_lo).Shape()
           : BRepPrimAPI_MakeCylinder(base, r0, v_hi - v_lo).Shape();
  if (!boss) {
    const gp_Dir x = position.XDirection();
    const gp_Dir y = position.YDirection();
    const gp_Pnt corner = axis.Location()
                              .Translated(dir * (along - size))
                              .Translated(gp_Vec(x) * -size)
                              .Translated(gp_Vec(y) * -size);
    BRepPrimAPI_MakeBox box(gp_Ax2(corner, axis.Direction(), x), 2.0 * size, 2.0 * size,
                            2.0 * size);
    BRepAlgoAPI_Cut cut(box.Shape(), rod);
    if (!cut.IsDone()) {
      return std::nullopt;
    }
    rod = cut.Shape();
  }
  // Distance to the surface along its normal, positive behind it.
  const double normal_scale = std::cos(angle);
  return MaterialSide{rod, [line, axial, r0, slope, normal_scale, boss](const gp_Pnt &p) {
                        const double gap = r0 + axial(p) * slope - line.Distance(p);
                        return (boss ? gap : -gap) * normal_scale;
                      }};
}

// Fillet of chains that end against a wall at an obtuse angle (a pocket rim
// that runs into a hub inside the pocket), which BRepFilletAPI_MakeFillet
// cannot round at any radius. The round is made on the part without the end
// walls (BRepAlgoAPI_Defeaturing) and then cut off at each wall: behind the
// wall's surface the part stays as it was. Returns null when the walls are
// not planes, cylinders or cones, a picked edge lies behind a wall, the walls'
// removal changes the part outside their material side, or the result is not
// one valid solid per solid of the part.
std::unique_ptr<Shape> wall_fillet(const Shape &s,
                                   const std::vector<TopoDS_Edge> &picked,
                                   double r, rust::Str tag) {
  const std::vector<WallEnd> ends = wall_ends(s.shape, picked);
  if (ends.empty()) {
    return nullptr;
  }
  Bnd_Box bounds;
  BRepBndLib::Add(s.shape, bounds);
  TopTools_IndexedMapOfShape walls;
  std::vector<MaterialSide> sides;
  for (const WallEnd &end : ends) {
    if (walls.Contains(end.face)) {
      continue;
    }
    walls.Add(end.face);
    std::optional<MaterialSide> side = material_side(end.face, bounds);
    if (!side) {
      return nullptr;
    }
    sides.push_back(*side);
  }
  // The part behind a wall is restored from `s`, so a round there would be
  // lost. A round reaches up to `r` from its edge: away from the wall ends,
  // every picked edge must stay at least `r` in front of every wall surface.
  const double near_end = 4.0 * r;
  for (const TopoDS_Edge &edge : picked) {
    const BRepAdaptor_Curve curve(edge);
    const int samples = 64;
    for (int i = 0; i <= samples; ++i) {
      const gp_Pnt p = curve.Value(curve.FirstParameter() +
                                   (curve.LastParameter() - curve.FirstParameter()) * i /
                                       samples);
      if (std::any_of(ends.begin(), ends.end(), [&](const WallEnd &end) {
            return end.point.Distance(p) <= near_end;
          })) {
        continue;
      }
      for (const MaterialSide &side : sides) {
        if (side.depth(p) > -r) {
          return nullptr;
        }
      }
    }
  }
  Shape keep{sides.front().solid, TagMap()};
  for (std::size_t i = 1; i < sides.size(); ++i) {
    keep = *boolean_shapes(keep, Shape{sides[i].solid, TagMap()}, 0);
  }
  const double tolerance = 1e-7 * std::max(1.0, std::abs(shape_volume(s.shape)));
  // `open` differs from the part only behind the walls.
  auto same_outside = [&](const Shape &open) {
    for (const auto &[a, b] : {std::pair{&open, &s}, std::pair{&s, &open}}) {
      const std::unique_ptr<Shape> added = boolean_shapes(*a, *b, 1);
      if (std::abs(shape_volume(boolean_shapes(*added, keep, 1)->shape)) > tolerance) {
        return false;
      }
    }
    return true;
  };
  // `shape` without `faces`, or none when BRepAlgoAPI_Defeaturing cannot
  // remove them all.
  auto defeatured = [&](const Shape &shape,
                        const TopTools_IndexedMapOfShape &faces) -> std::optional<Shape> {
    if (faces.IsEmpty()) {
      return std::nullopt;
    }
    BRepAlgoAPI_Defeaturing defeat;
    defeat.SetShape(shape.shape);
    for (int i = 1; i <= faces.Extent(); ++i) {
      defeat.AddFaceToRemove(faces(i));
    }
    defeat.SetRunParallel(Standard_False);
    defeat.SetToFillHistory(Standard_True);
    defeat.Build();
    if (!defeat.IsDone() || defeat.HasWarnings() ||
        !analyzed_valid(defeat.Shape())) {
      return std::nullopt;
    }
    Shape open{defeat.Shape(), TagMap()};
    open.tags = propagate(defeat, {&shape}, open.shape);
    return open;
  };
  // The edges of `open` that hold the middle of a picked edge.
  auto images = [&](const Shape &open) {
    std::vector<TopoDS_Edge> found;
    const std::vector<TopoDS_Edge> all = listed_edges(open.shape);
    for (const TopoDS_Edge &edge : picked) {
      const BRepAdaptor_Curve curve(edge);
      const TopoDS_Vertex middle = BRepBuilderAPI_MakeVertex(
          curve.Value((curve.FirstParameter() + curve.LastParameter()) / 2.0));
      for (const TopoDS_Edge &candidate : all) {
        BRepExtrema_DistShapeShape dist(middle, candidate);
        if (dist.IsDone() && dist.Value() <= 1e-6 &&
            std::none_of(found.begin(), found.end(), [&](const TopoDS_Edge &e) {
              return e.IsSame(candidate);
            })) {
          found.push_back(candidate);
        }
      }
    }
    return found;
  };
  // The round on `open`, cut off at the walls, with the part behind them.
  auto rounded_on = [&](const Shape &open) -> std::unique_ptr<Shape> {
    const std::vector<TopoDS_Edge> edges = images(open);
    if (edges.size() < picked.size() || !same_outside(open)) {
      return nullptr;
    }
    BRepFilletAPI_MakeFillet mk(open.shape);
    for (const TopoDS_Edge &edge : edges) {
      mk.Add(r, edge);
    }
    const std::unique_ptr<Shape> rounded =
        finish_edge_feature(mk, open, edges, tag, "BRepFilletAPI_MakeFillet");
    if (!shape_valid(*rounded)) {
      return nullptr;
    }
    std::unique_ptr<Shape> out =
        boolean_shapes(*boolean_shapes(*rounded, keep, 1), *boolean_shapes(s, keep, 2), 0);
    if (!shape_valid(*out) ||
        count(out->shape, TopAbs_SOLID) != count(s.shape, TopAbs_SOLID) ||
        max_tolerance(out->shape) > r / 4.0) {
      return nullptr;
    }
    return out;
  };
  // A part on which the picked edges run on through the walls: the walls
  // removed, or the material behind them cut away and the hole that leaves
  // removed (a simple feature where the walls may not be one, e.g. a tube that
  // stands above the faces of the edges).
  auto attempt = [&](const std::function<std::optional<Shape>()> &open)
      -> std::unique_ptr<Shape> {
    try {
      if (std::optional<Shape> part = open()) {
        return rounded_on(*part);
      }
    } catch (...) {
    }
    return nullptr;
  };
  if (std::unique_ptr<Shape> out = attempt([&] { return defeatured(s, walls); })) {
    return out;
  }
  return attempt([&]() -> std::optional<Shape> {
    const std::unique_ptr<Shape> drilled = boolean_shapes(s, keep, 1);
    TopTools_IndexedMapOfShape holes;
    for (const WallEnd &end : wall_ends(drilled->shape, images(*drilled))) {
      holes.Add(end.face);
    }
    return defeatured(*drilled, holes);
  });
}

// True when the faces lie on one plane or one cylinder and their outward
// normals point to the same side of it.
bool same_side_surface(const TopoDS_Face &a, const TopoDS_Face &b) {
  if (!same_surface(a, b)) {
    return false;
  }
  // The outward normal along the plane normal, or away from the cylinder axis.
  auto side = [&](const TopoDS_Face &face) {
    BRepGProp_Face gf(face);
    double u1, u2, v1, v2;
    gf.Bounds(u1, u2, v1, v2);
    gp_Pnt at;
    gp_Vec normal;
    gf.Normal((u1 + u2) / 2, (v1 + v2) / 2, at, normal);
    const BRepAdaptor_Surface surface(a, Standard_False);
    if (surface.GetType() == GeomAbs_Plane) {
      return normal.Dot(gp_Vec(surface.Plane().Axis().Direction())) > 0.0;
    }
    const gp_Ax1 axis = surface.Cylinder().Axis();
    const gp_Vec from_axis(axis.Location(), at);
    const gp_Vec along(axis.Direction());
    return (from_axis - along * from_axis.Dot(along)).Dot(normal) > 0.0;
  };
  return side(a) == side(b);
}

// The plane in which the rounds of the convex edges `edge` and `other` meet at
// `vertex`, a sharp inner corner (a rim corner of a pocket with sharp
// corners), as a face whose outward normal points away from `edge`. The edges
// are lines on one plane, and the plane walls below them meet at a concave
// edge. With the same angle between that plane and each wall, two rounds of
// one radius meet in the plane that bisects the corner. None for any other
// corner. `faces_at` and `edges_at` are the faces and edges at the vertex.
std::optional<TopoDS_Face>
mitre_plane(const TopoDS_Edge &edge, const TopoDS_Edge &other, const TopoDS_Vertex &vertex,
            const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_edge,
            const TopTools_ListOfShape &faces_at, const TopTools_ListOfShape &edges_at) {
  const TopTools_ListOfShape *own = faces_of_edge.Seek(edge);
  const TopTools_ListOfShape *next = faces_of_edge.Seek(other);
  if (own == nullptr || next == nullptr || own->Extent() != 2 || next->Extent() != 2 ||
      BRepAdaptor_Curve(edge).GetType() != GeomAbs_Line ||
      BRepAdaptor_Curve(other).GetType() != GeomAbs_Line) {
    return std::nullopt;
  }
  const TopoDS_Face a[2] = {TopoDS::Face(own->First()), TopoDS::Face(own->Last())};
  const TopoDS_Face b[2] = {TopoDS::Face(next->First()), TopoDS::Face(next->Last())};
  for (const TopoDS_Face &face : {a[0], a[1], b[0], b[1]}) {
    if (BRepAdaptor_Surface(face, Standard_False).GetType() != GeomAbs_Plane) {
      return std::nullopt;
    }
  }
  for (int i = 0; i < 2; ++i) {
    for (int j = 0; j < 2; ++j) {
      const TopoDS_Face &base = a[i];
      const TopoDS_Face &wall = a[1 - i];
      const TopoDS_Face &next_wall = b[1 - j];
      if (!same_side_surface(base, b[j]) || same_side_surface(wall, next_wall)) {
        continue;
      }
      // Nothing else meets there.
      for (const TopoDS_Shape &f : faces_at) {
        const TopoDS_Face face = TopoDS::Face(f);
        if (!same_side_surface(face, base) && !same_side_surface(face, wall) &&
            !same_side_surface(face, next_wall)) {
          return std::nullopt;
        }
      }
      bool inner = false;
      for (const TopoDS_Shape &e : edges_at) {
        const TopTools_ListOfShape *beside = faces_of_edge.Seek(e);
        if (beside == nullptr || beside->Extent() != 2) {
          continue;
        }
        const TopoDS_Face f0 = TopoDS::Face(beside->First());
        const TopoDS_Face f1 = TopoDS::Face(beside->Last());
        inner = inner || (((same_side_surface(f0, wall) && same_side_surface(f1, next_wall)) ||
                           (same_side_surface(f1, wall) && same_side_surface(f0, next_wall))) &&
                          ChFi3d::DefineConnectType(TopoDS::Edge(e), f0, f1, 1e-6,
                                                    Standard_True) == ChFiDS_Concave);
      }
      if (!inner) {
        return std::nullopt;
      }
      auto outward = [](const TopoDS_Face &face) {
        BRepGProp_Face gf(face);
        double u1, u2, v1, v2;
        gf.Bounds(u1, u2, v1, v2);
        gp_Pnt at;
        gp_Vec normal;
        gf.Normal((u1 + u2) / 2, (v1 + v2) / 2, at, normal);
        return gp_Dir(normal);
      };
      const gp_Dir up = outward(base);
      if (std::abs(up.Dot(outward(wall)) - up.Dot(outward(next_wall))) > 1e-9) {
        return std::nullopt;
      }
      // Unit direction of an edge toward the vertex.
      const gp_Pnt corner = BRep_Tool::Pnt(vertex);
      auto toward = [&](const TopoDS_Edge &e) {
        const BRepAdaptor_Curve curve(e);
        return gp_Vec(
                   curve.Value((curve.FirstParameter() + curve.LastParameter()) / 2.0),
                   corner)
            .Normalized();
      };
      const gp_Vec normal = toward(edge) - toward(other);
      BRepBuilderAPI_MakeFace plane(gp_Pln(corner, gp_Dir(normal)), -1.0, 1.0, -1.0, 1.0);
      if (!plane.IsDone()) {
        return std::nullopt;
      }
      return plane.Face();
    }
  }
  return std::nullopt;
}

// Convex fillet of lines and arcs whose chain ends against a wall that
// BRepFilletAPI_MakeFillet cannot end a round at. The wall (a plane, cylinder
// or cone) rises from the faces of the edge at concave edges, at any angle, or
// the chain ends at a tangent junction: a concave non-picked edge continues it
// smoothly into the wall (an arm side tangent to a boss wall, the top edge
// running on into the concave arc where the top meets the boss). The material
// outside the round of every edge (its fillet section swept along the edge) is
// cut away, except behind the walls the round ends at: the part behind them
// stays as it was. Every other end must be against planes at convex edges (a
// line's round runs on to the planes at any angle, so two rounds that meet at
// a corner overlap in a mitre; an arc's round only ends at a plane square to
// it), a tangent join with another picked edge, or a sharp inner corner with
// one (`mitre_plane`: both rounds run on to the plane that bisects the
// corner). Returns null when an edge or end is not of this kind, or the result
// is not one valid solid per solid of the part with the volume and the area of
// the cut. With `blocked`, only collects there the corners between two picked
// convex edges that are not of this kind, and returns null.
std::unique_ptr<Shape> junction_fillet(const Shape &s,
                                       const std::vector<TopoDS_Edge> &picked,
                                       double r, rust::Str tag,
                                       std::vector<BlockedCorner> *blocked) {
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE, faces_of_edge);
  TopTools_IndexedDataMapOfShapeListOfShape edges_of_vertex;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_EDGE, edges_of_vertex);
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_vertex;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_VERTEX, TopAbs_FACE, faces_of_vertex);
  TopTools_MapOfShape chosen;
  for (const TopoDS_Edge &edge : picked) {
    chosen.Add(edge);
  }
  auto has_edge = [](const TopoDS_Shape &face, const TopoDS_Shape &edge) {
    for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
      if (ex.Current().IsSame(edge)) {
        return true;
      }
    }
    return false;
  };
  auto holds_picked = [&](const TopoDS_Shape &face) {
    for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
      if (chosen.Contains(ex.Current())) {
        return true;
      }
    }
    return false;
  };
  const double smooth = std::cos(M_PI / 36);
  TopTools_IndexedMapOfShape walls;
  // Per picked edge: the slanted end planes its round is cut at, and at each
  // such end how far past the vertex the round must run before the cut, per
  // unit of distance from the edge (tangent of the plane's slant).
  struct Reach {
    gp_Pnt vertex;
    double slope;
  };
  std::vector<std::vector<TopoDS_Face>> clips(picked.size());
  std::vector<std::vector<Reach>> reaches(picked.size());
  // Per picked edge: its ends at a sharp inner corner, with the bisecting plane.
  struct Mitre {
    Reach reach;
    TopoDS_Face plane;
  };
  std::vector<std::vector<Mitre>> mitres(picked.size());
  // Per picked edge: its ends at a wall (index into `walls`). At a tangent
  // junction the round reaches the wall before the end of the edge.
  struct AtWall {
    TopoDS_Vertex vertex;
    int wall;
    bool junction;
  };
  std::vector<std::vector<AtWall>> at_walls(picked.size());
  // The planes of the ends: with the faces of the edges, the part's faces that
  // the cut material may touch.
  std::vector<TopoDS_Face> skins;
  // An end against planes: every other face is a plane that meets the faces of
  // the edge at convex edges. A line's round runs on to the plane (two rounds
  // that meet at a corner overlap in a mitre); an arc's round only ends at a
  // plane square to it. False for any other end.
  auto ends_at_planes = [&](std::size_t index, const TopoDS_Vertex &vertex,
                            const gp_Dir &along) {
    const TopTools_ListOfShape &own = faces_of_edge.FindFromKey(picked[index]);
    const bool line = BRepAdaptor_Curve(picked[index]).GetType() == GeomAbs_Line;
    bool planar = false;
    double slope = 0.0;
    for (const TopoDS_Shape &f : faces_of_vertex.FindFromKey(vertex)) {
      if (own.Contains(f)) {
        continue;
      }
      const TopoDS_Face face = TopoDS::Face(f);
      if (same_surface(face, TopoDS::Face(own.First())) ||
          same_surface(face, TopoDS::Face(own.Last()))) {
        continue;
      }
      BRepAdaptor_Surface end(face, Standard_False);
      if (end.GetType() != GeomAbs_Plane) {
        return false;
      }
      const double cosine = std::abs(end.Plane().Axis().Direction().Dot(along));
      if (cosine < (line ? 0.1 : 1.0 - 1e-9)) {
        return false;
      }
      for (const TopoDS_Shape &e : edges_of_vertex.FindFromKey(vertex)) {
        const TopoDS_Edge between = TopoDS::Edge(e);
        if (!has_edge(face, between)) {
          continue;
        }
        for (const TopoDS_Shape &o : own) {
          if (has_edge(o, between) &&
              ChFi3d::DefineConnectType(between, face, TopoDS::Face(o), 1e-6,
                                        Standard_True) != ChFiDS_Convex) {
            return false;
          }
        }
      }
      if (cosine < 1.0 - 1e-9) {
        clips[index].push_back(face);
        slope = std::max(slope, std::sqrt(1.0 - cosine * cosine) / cosine);
      }
      skins.push_back(face);
      planar = true;
    }
    if (planar && slope > 0.0) {
      reaches[index].push_back({BRep_Tool::Pnt(vertex), slope});
    }
    return planar;
  };
  auto convex = [&](const TopoDS_Edge &edge) {
    const TopTools_ListOfShape *own = faces_of_edge.Seek(edge);
    return own != nullptr && own->Extent() == 2 &&
           ChFi3d::DefineConnectType(edge, TopoDS::Face(own->First()),
                                     TopoDS::Face(own->Last()), 1e-6,
                                     Standard_True) == ChFiDS_Convex;
  };
  for (std::size_t index = 0; index < picked.size(); ++index) {
    const TopoDS_Edge &edge = picked[index];
    const TopTools_ListOfShape *own = faces_of_edge.Seek(edge);
    if (own == nullptr || own->Extent() != 2 || BRep_Tool::Degenerated(edge)) {
      if (blocked != nullptr) {
        continue;
      }
      return nullptr;
    }
    for (const TopoDS_Shape &o : *own) {
      skins.push_back(TopoDS::Face(o));
    }
    TopoDS_Vertex ends[2];
    TopExp::Vertices(edge, ends[0], ends[1]);
    // A full circle has no end.
    if (!ends[0].IsNull() && ends[0].IsSame(ends[1]) &&
        BRepAdaptor_Curve(edge).GetType() == GeomAbs_Circle) {
      continue;
    }
    for (const TopoDS_Vertex &vertex : ends) {
      const TopTools_ListOfShape *at = edges_of_vertex.Seek(vertex);
      const std::optional<gp_Dir> along = tangent_at(edge, vertex);
      if (vertex.IsNull() || at == nullptr || !along) {
        if (blocked != nullptr) {
          continue;
        }
        return nullptr;
      }
      std::vector<TopoDS_Edge> others;
      std::vector<TopoDS_Edge> continuing;
      for (const TopoDS_Shape &e : *at) {
        if (e.IsSame(edge)) {
          continue;
        }
        const TopoDS_Edge other = TopoDS::Edge(e);
        if (chosen.Contains(other)) {
          others.push_back(other);
          continue;
        }
        // Only a concave edge makes a junction; a convex one that goes on
        // smoothly is the rest of a chain the selection leaves out.
        const std::optional<gp_Dir> next = tangent_at(other, vertex);
        const TopTools_ListOfShape *beside = faces_of_edge.Seek(other);
        if (next && std::abs(along->Dot(*next)) >= smooth && beside != nullptr &&
            beside->Extent() == 2 &&
            ChFi3d::DefineConnectType(other, TopoDS::Face(beside->First()),
                                      TopoDS::Face(beside->Last()), 1e-6,
                                      Standard_True) == ChFiDS_Concave) {
          continuing.push_back(other);
        }
      }
      // A tangent junction: the walls are the faces of the continuing edge
      // that hold no picked edge.
      if (others.empty() && !continuing.empty()) {
        bool found = false;
        for (const TopoDS_Shape &f : faces_of_vertex.FindFromKey(vertex)) {
          if (holds_picked(f)) {
            continue;
          }
          for (const TopoDS_Edge &c : continuing) {
            if (has_edge(f, c)) {
              at_walls[index].push_back({vertex, walls.Add(f), true});
              found = true;
              break;
            }
          }
        }
        if (!found && blocked == nullptr) {
          return nullptr;
        }
        continue;
      }
      if (others.size() == 1 && continuing.empty()) {
        // A tangent join with the next picked edge.
        const std::optional<gp_Dir> next = tangent_at(others.front(), vertex);
        if (next && std::abs(along->Dot(*next)) >= 1.0 - 1e-9) {
          continue;
        }
        // A sharp inner corner.
        if (const std::optional<TopoDS_Face> plane =
                mitre_plane(edge, others.front(), vertex, faces_of_edge,
                            faces_of_vertex.FindFromKey(vertex), *at)) {
          const double cosine = std::abs(
              BRepAdaptor_Surface(*plane).Plane().Axis().Direction().Dot(*along));
          if (cosine >= 0.1) {
            const Reach reach{BRep_Tool::Pnt(vertex),
                              std::sqrt(std::max(0.0, 1.0 - cosine * cosine)) / cosine};
            clips[index].push_back(*plane);
            reaches[index].push_back(reach);
            mitres[index].push_back({reach, *plane});
            continue;
          }
        }
      }
      // An end against walls: every other face meets the faces of the edge at
      // concave edges only, or goes on from such a face on the same surface.
      if (others.empty()) {
        std::vector<TopoDS_Face> rising;
        std::vector<TopoDS_Face> apart;
        bool only_walls = true;
        for (const TopoDS_Shape &f : faces_of_vertex.FindFromKey(vertex)) {
          if (own->Contains(f)) {
            continue;
          }
          const TopoDS_Face face = TopoDS::Face(f);
          bool meets = false;
          for (const TopoDS_Shape &e : *at) {
            const TopoDS_Edge between = TopoDS::Edge(e);
            if (!has_edge(face, between)) {
              continue;
            }
            for (const TopoDS_Shape &o : *own) {
              if (has_edge(o, between)) {
                meets = true;
                only_walls = only_walls &&
                             ChFi3d::DefineConnectType(between, face, TopoDS::Face(o), 1e-6,
                                                       Standard_True) == ChFiDS_Concave;
              }
            }
          }
          (meets ? rising : apart).push_back(face);
        }
        for (const TopoDS_Face &face : apart) {
          only_walls = only_walls &&
                       (same_side_surface(face, TopoDS::Face(own->First())) ||
                        same_side_surface(face, TopoDS::Face(own->Last())) ||
                        std::any_of(rising.begin(), rising.end(), [&](const TopoDS_Face &w) {
                          return same_side_surface(face, w);
                        }));
        }
        if (only_walls && !rising.empty()) {
          for (const TopoDS_Face &wall : rising) {
            at_walls[index].push_back({vertex, walls.Add(wall), false});
          }
          continue;
        }
      }
      if (ends_at_planes(index, vertex, *along)) {
        continue;
      }
      if (blocked == nullptr) {
        return nullptr;
      }
      const gp_Pnt corner = BRep_Tool::Pnt(vertex);
      if (convex(edge) && std::any_of(others.begin(), others.end(), convex) &&
          std::none_of(blocked->begin(), blocked->end(), [&](const BlockedCorner &known) {
            return known.point.Distance(corner) <= 1e-9;
          })) {
        const std::optional<gp_Dir> next = tangent_at(others.front(), vertex);
        const bool upright =
            next && std::any_of(at->begin(), at->end(), [&](const TopoDS_Shape &e) {
              const std::optional<gp_Dir> down = tangent_at(TopoDS::Edge(e), vertex);
              return !chosen.Contains(e) && down && std::abs(down->Dot(*along)) <= 1e-9 &&
                     std::abs(down->Dot(*next)) <= 1e-9;
            });
        blocked->push_back({corner, upright});
      }
    }
  }
  if (walls.IsEmpty() || blocked != nullptr) {
    return nullptr;
  }
  Bnd_Box bounds;
  BRepBndLib::Add(s.shape, bounds);
  std::vector<MaterialSide> sides;
  for (int i = 1; i <= walls.Extent(); ++i) {
    std::optional<MaterialSide> side = material_side(TopoDS::Face(walls(i)), bounds);
    if (!side) {
      return nullptr;
    }
    sides.push_back(*side);
  }
  // The section of the round of each edge at the start of the edge, and how it
  // moves along the edge.
  struct Sweep {
    TopoDS_Face faces[2];
    bool arc;
    gp_Ax1 axis;    // of the arc
    gp_Pnt start;   // point of the edge at t = 0
    gp_Dir d;       // direction of a line
    double span;    // parameter range of the edge
    double length;  // length of the edge
    FilletSection section;
    // Points around the section: the edge point, the feet, then the round.
    std::vector<gp_Pnt> outline;
    // How far the round runs past the ends of the edge (fractions of it).
    double past_start = 0.0;
    double past_end = 0.0;
    // The walls (index into `sides`) that cut the round off.
    std::set<std::size_t> cut_by;
    // How far the round runs past a sharp inner corner (fractions of the edge)
    // at most, and the near sides of the planes that bisect these corners.
    double mitre_start = 0.0;
    double mitre_end = 0.0;
    std::vector<MaterialSide> mitres;

    // Where the point `p` of the section is at the fraction `t` of the edge.
    gp_Pnt moved(const gp_Pnt &p, double t) const {
      return arc ? p.Rotated(axis, t * span) : p.Translated(gp_Vec(d) * (t * span));
    }
    // The end of the edge at `p`: 0 or 1.
    double end_at(const gp_Pnt &p) const {
      return p.SquareDistance(start) <= p.SquareDistance(moved(start, 1.0)) ? 0.0 : 1.0;
    }
  };
  std::vector<Sweep> sweeps;
  for (const TopoDS_Edge &edge : picked) {
    const TopTools_ListOfShape &own = faces_of_edge.FindFromKey(edge);
    const TopoDS_Face faces[2] = {TopoDS::Face(own.First()), TopoDS::Face(own.Last())};
    if (ChFi3d::DefineConnectType(edge, faces[0], faces[1], 1e-6, Standard_True) !=
        ChFiDS_Convex) {
      return nullptr;
    }
    const BRepAdaptor_Curve curve(edge);
    const double first = curve.FirstParameter();
    const double last = curve.LastParameter();
    gp_Pnt p0;
    gp_Vec d0;
    curve.D1(first, p0, d0);
    if (d0.Magnitude() <= 1e-12 || last - first <= Precision::Confusion()) {
      return nullptr;
    }
    const gp_Dir d(d0);
    const bool arc = curve.GetType() == GeomAbs_Circle;
    if (!arc && curve.GetType() != GeomAbs_Line) {
      return nullptr;
    }
    const gp_Ax1 axis = arc ? curve.Circle().Axis() : gp_Ax1();
    const std::optional<FilletSection> section = fillet_section(
        edge, faces, r, false, p0, d, arc ? &axis : nullptr,
        [&](const TopoDS_Face &) { return first; });
    if (!section) {
      return nullptr;
    }
    Sweep sweep{{faces[0], faces[1]},
                arc,
                axis,
                p0,
                d,
                last - first,
                (last - first) * (arc ? curve.Circle().Radius() : 1.0),
                *section,
                {p0, section->feet[0], section->feet[1]}};
    const gp_Vec to0(section->centre, section->feet[0]);
    const gp_Vec to1(section->centre, section->feet[1]);
    for (int i = 1; i < 8; ++i) {
      const gp_Vec between = to0 * (1.0 - i / 8.0) + to1 * (i / 8.0);
      if (between.Magnitude() <= 1e-9) {
        return nullptr;
      }
      sweep.outline.push_back(section->centre.Translated(between.Normalized() * r));
    }
    for (const Mitre &mitre : mitres[sweeps.size()]) {
      std::optional<MaterialSide> near_side = material_side(mitre.plane, bounds);
      if (!near_side) {
        return nullptr;
      }
      sweep.mitres.push_back(*near_side);
      const double extent =
          std::max(p0.Distance(section->feet[0]), p0.Distance(section->feet[1]));
      (sweep.end_at(mitre.reach.vertex) == 0.0 ? sweep.mitre_start : sweep.mitre_end) =
          extent * mitre.reach.slope / sweep.length;
    }
    sweeps.push_back(sweep);
  }
  // Largest depth of the section at `t` behind a wall.
  auto deepest = [&](const Sweep &sweep, std::size_t wall, double t) {
    double depth = -std::numeric_limits<double>::infinity();
    for (const gp_Pnt &p : sweep.outline) {
      depth = std::max(depth, sides[wall].depth(sweep.moved(p, t)));
    }
    return depth;
  };
  // A wall cuts the rounds that end at it. It may also reach over the end of
  // such an edge into the round of the next edge of the chain. A round that
  // only crosses the wall's surface elsewhere, where the wall does not go, is
  // not cut.
  const double touch = 1e-6;
  for (std::size_t i = 0; i < sweeps.size(); ++i) {
    for (const AtWall &end : at_walls[i]) {
      sweeps[i].cut_by.insert(static_cast<std::size_t>(end.wall - 1));
    }
  }
  // The walls that cut a round from the end `t` of edge `i` on.
  auto from_end = [&](std::size_t i, double t, std::size_t wall) {
    TopoDS_Vertex ends[2];
    TopExp::Vertices(picked[i], ends[0], ends[1]);
    for (const TopoDS_Vertex &vertex : ends) {
      if (sweeps[i].end_at(BRep_Tool::Pnt(vertex)) != t) {
        continue;
      }
      for (const AtWall &end : at_walls[i]) {
        if (end.vertex.IsSame(vertex) && static_cast<std::size_t>(end.wall - 1) == wall) {
          return true;
        }
      }
      for (std::size_t j = 0; j < sweeps.size(); ++j) {
        TopoDS_Vertex a, b;
        TopExp::Vertices(picked[j], a, b);
        if (j != i && (vertex.IsSame(a) || vertex.IsSame(b)) &&
            sweeps[j].cut_by.count(wall) != 0) {
          return true;
        }
      }
    }
    return false;
  };
  for (bool more = true; more;) {
    more = false;
    for (std::size_t i = 0; i < sweeps.size(); ++i) {
      for (std::size_t wall = 0; wall < sides.size(); ++wall) {
        for (const double t : {0.0, 1.0}) {
          if (sweeps[i].cut_by.count(wall) == 0 && deepest(sweeps[i], wall, t) > touch &&
              from_end(i, t, wall)) {
            sweeps[i].cut_by.insert(wall);
            more = true;
          }
        }
      }
    }
  }
  for (std::size_t i = 0; i < sweeps.size(); ++i) {
    Sweep &sweep = sweeps[i];
    for (std::size_t wall = 0; wall < sides.size(); ++wall) {
      const gp_Pnt middle = sweep.moved(sweep.start, 0.5);
      if (sweep.cut_by.count(wall) == 0) {
        // An edge of the wall itself.
        if (std::abs(sides[wall].depth(middle)) <= 1e-7) {
          return nullptr;
        }
        continue;
      }
      if (sides[wall].depth(middle) >= -1e-7) {
        return nullptr;
      }
      // The wall must cut the round only from the ends on: a stretch cut off
      // in between would leave a gap in the round.
      const int steps = static_cast<int>(
          std::min(20000.0, std::max(64.0, std::ceil(4.0 * sweep.length / r))));
      int lead = 0;
      if (from_end(i, 0.0, wall)) {
        while (lead <= steps && deepest(sweep, wall, double(lead) / steps) > touch) {
          ++lead;
        }
      }
      int trail = steps;
      if (from_end(i, 1.0, wall)) {
        while (trail >= lead && deepest(sweep, wall, double(trail) / steps) > touch) {
          --trail;
        }
      }
      for (int k = lead; k <= trail; ++k) {
        if (deepest(sweep, wall, double(k) / steps) > touch) {
          return nullptr;
        }
      }
    }
  }
  // Where a wall meets the edge at an ordinary angle, the round runs on past
  // the end of the edge until its whole section is behind the wall.
  for (std::size_t i = 0; i < sweeps.size(); ++i) {
    Sweep &sweep = sweeps[i];
    for (const AtWall &end : at_walls[i]) {
      if (end.junction) {
        continue;
      }
      std::vector<std::size_t> here;
      for (const AtWall &other : at_walls[i]) {
        if (other.vertex.IsSame(end.vertex)) {
          here.push_back(static_cast<std::size_t>(other.wall - 1));
        }
      }
      auto depth = [&](const gp_Pnt &p) {
        double most = -std::numeric_limits<double>::infinity();
        for (const std::size_t wall : here) {
          most = std::max(most, sides[wall].depth(p));
        }
        return most;
      };
      const double at_end = sweep.end_at(BRep_Tool::Pnt(end.vertex));
      // The place `past` (a fraction of the edge) after the end.
      auto place = [&](double past) { return at_end == 0.0 ? -past : 1.0 + past; };
      const double step = r / 8.0 / sweep.length;
      double past = 0.0;
      while (std::any_of(sweep.outline.begin(), sweep.outline.end(), [&](const gp_Pnt &p) {
        return depth(sweep.moved(p, place(past))) < 0.01 * r;
      })) {
        past += step;
        if (past > 160.0 * step) {
          return nullptr;
        }
      }
      (at_end == 0.0 ? sweep.past_start : sweep.past_end) = past;
      // The wall must be there where the round ends: each border line of the
      // round reaches it on a face of the part.
      for (const gp_Pnt &foot : sweep.section.feet) {
        double behind = past;
        double front = past;
        while (front > -1.0 && depth(sweep.moved(foot, place(front))) > 0.0) {
          behind = front;
          front -= step;
        }
        for (int k = 0; k < 60; ++k) {
          const double mid = (behind + front) / 2.0;
          (depth(sweep.moved(foot, place(mid))) > 0.0 ? behind : front) = mid;
        }
        const TopoDS_Vertex reached =
            BRepBuilderAPI_MakeVertex(sweep.moved(foot, place(front)));
        bool on_wall = false;
        for (TopExp_Explorer f(s.shape, TopAbs_FACE); f.More() && !on_wall; f.Next()) {
          const TopoDS_Face face = TopoDS::Face(f.Current());
          if (std::none_of(here.begin(), here.end(), [&](std::size_t wall) {
                const TopoDS_Face known = TopoDS::Face(walls(static_cast<int>(wall) + 1));
                return face.IsSame(known) || same_side_surface(face, known);
              })) {
            continue;
          }
          BRepExtrema_DistShapeShape dist(reached, face);
          on_wall = dist.IsDone() && dist.Value() <= 1e-5 * std::max(1.0, r);
        }
        if (!on_wall) {
          return nullptr;
        }
      }
    }
    if (sweep.arc &&
        std::abs(sweep.span) * (1.0 + sweep.past_start + sweep.past_end) > 2.0 * M_PI + 1e-9) {
      return nullptr;
    }
  }
  // The picked edges `i` and `j` share a vertex.
  auto meet = [&](std::size_t i, std::size_t j) {
    TopoDS_Vertex a, b, c, d;
    TopExp::Vertices(picked[i], a, b);
    TopExp::Vertices(picked[j], c, d);
    return a.IsSame(c) || a.IsSame(d) || b.IsSame(c) || b.IsSame(d);
  };
  auto at_junction = [&](std::size_t i) {
    return std::any_of(at_walls[i].begin(), at_walls[i].end(),
                       [](const AtWall &end) { return end.junction; });
  };
  // How deep the point `p` of `face` lies in the strip that the round of
  // `other` takes from that face (negative: outside). With `inward`, only a
  // strip that comes from the opposite side counts.
  auto strip_depth = [&](const Sweep &other, const TopoDS_Face &face, const gp_Pnt &p,
                         const gp_Vec *inward) {
    const double outside = -std::numeric_limits<double>::infinity();
    double depth = outside;
    for (int side = 0; side < 2; ++side) {
      if (!face.IsSame(other.faces[side]) && !same_side_surface(face, other.faces[side])) {
        continue;
      }
      // The place on the edge nearest to `p`.
      double t = gp_Vec(other.start, p).Dot(gp_Vec(other.d)) / other.span;
      if (other.arc) {
        const gp_Vec along(other.axis.Direction());
        const gp_Vec from(other.axis.Location(), other.start);
        const gp_Vec to(other.axis.Location(), p);
        const gp_Vec from_flat = from - along * from.Dot(along);
        const gp_Vec to_flat = to - along * to.Dot(along);
        if (to_flat.Magnitude() <= 1e-9) {
          continue;
        }
        double angle = from_flat.AngleWithRef(to_flat, along);
        if (angle < -other.past_start * other.span - 1e-9) {
          angle += 2.0 * M_PI;
        }
        t = angle / other.span;
      }
      if (t < -std::max(other.past_start, other.mitre_start) - 1e-9 ||
          t > 1.0 + std::max(other.past_end, other.mitre_end) + 1e-9 ||
          std::any_of(other.mitres.begin(), other.mitres.end(),
                      [&](const MaterialSide &side) { return side.depth(p) < -1e-7; })) {
        continue;
      }
      const gp_Pnt nearest = other.moved(other.start, t);
      if (std::any_of(other.cut_by.begin(), other.cut_by.end(), [&](std::size_t wall) {
            return sides[wall].depth(p) >= -1e-7;
          })) {
        continue;
      }
      const gp_Vec away(nearest, p);
      if (inward != nullptr && away.Dot(*inward) >= -1e-9) {
        continue;
      }
      depth = std::max(depth,
                       other.section.feet[side].Distance(other.start) - away.Magnitude());
    }
    return depth;
  };
  // The pieces, and a test for a point on the round of one of them.
  std::vector<TopoDS_Shape> pieces;
  std::vector<std::function<bool(const gp_Pnt &)>> on_round;
  for (std::size_t index = 0; index < picked.size(); ++index) {
    const Sweep &sweep = sweeps[index];
    const FilletSection &section = sweep.section;
    auto behind_wall = [&](const gp_Pnt &p) {
      return std::any_of(sweep.cut_by.begin(), sweep.cut_by.end(),
                         [&](std::size_t wall) { return sides[wall].depth(p) >= -1e-7; });
    };
    std::vector<MaterialSide> cuts;
    for (const TopoDS_Face &plane : clips[index]) {
      std::optional<MaterialSide> side = material_side(plane, bounds);
      if (!side) {
        return nullptr;
      }
      cuts.push_back(*side);
    }
    auto cut_off = [&](const gp_Pnt &p) {
      return std::any_of(cuts.begin(), cuts.end(),
                         [&](const MaterialSide &side) { return side.depth(p) < -1e-7; });
    };
    // The fillet must stay on its faces up to the walls.
    for (int i = 0; i < 2; ++i) {
      for (const double t : {0.02, 0.5, 0.98}) {
        const gp_Pnt p = sweep.moved(section.feet[i], t);
        if (!behind_wall(p) && !cut_off(p) && !inside_face(sweep.faces[i], p)) {
          return nullptr;
        }
      }
    }
    // Two edges on opposite sides of a strip of one face need 2r between them:
    // on a narrower strip their rounds leave a ridge. Then the border line of
    // this round on the face lies in the strip that the other round takes. At
    // a corner cut by a short picked edge it does so only inside the round of
    // that edge, where the three rounds meet properly.
    const int samples = static_cast<int>(
        std::min(2000.0, std::max(64.0, std::ceil(4.0 * sweep.length / r))));
    // Places along the edge, then past it up to the mitres of sharp corners.
    std::vector<double> places;
    for (int k = 0; k <= samples; ++k) {
      places.push_back(double(k) / samples);
    }
    for (int k = 1; k <= 32 && !sweep.mitres.empty(); ++k) {
      places.push_back(-sweep.mitre_start * k / 32.0);
      places.push_back(1.0 + sweep.mitre_end * k / 32.0);
    }
    for (std::size_t j = 0; j < sweeps.size(); ++j) {
      if (j == index || meet(index, j)) {
        continue;
      }
      for (int side = 0; side < 2; ++side) {
        int seen = 0;
        int touching = 0;
        for (const double t : places) {
          const gp_Pnt foot = sweep.moved(section.feet[side], t);
          if (behind_wall(foot) || cut_off(foot)) {
            continue;
          }
          const gp_Vec inward(sweep.moved(sweep.start, t), foot);
          const double inside = strip_depth(sweeps[j], sweep.faces[side], foot, &inward);
          if (t >= 0.0 && t <= 1.0) {
            ++seen;
            if (inside >= -1e-6) {
              ++touching;
            }
          }
          if (inside > 1e-6) {
            bool joined = false;
            for (std::size_t m = 0; m < sweeps.size() && !joined; ++m) {
              joined = m != index && m != j && meet(index, m) &&
                       strip_depth(sweeps[m], sweep.faces[side], foot, nullptr) >= -1e-6;
            }
            if (!joined) {
              return nullptr;
            }
          }
        }
        // Exactly 2r apart, the rounds meet in one line: `full_round` makes
        // that shape, except where the strip runs smoothly into a wall.
        if (seen > 0 && touching == seen && !at_junction(index) && !at_junction(j)) {
          return nullptr;
        }
      }
    }
    Shape piece;
    if (sweep.arc) {
      const gp_Ax1 axis = sweep.axis;
      gp_Trsf back;
      back.SetRotation(axis, -sweep.past_start * sweep.span);
      BRepBuilderAPI_Transform moved_back(section.face, back, Standard_True);
      BRepPrimAPI_MakeRevol revol(moved_back.Shape(), axis,
                                  sweep.span * (1.0 + sweep.past_start + sweep.past_end));
      if (!revol.IsDone()) {
        return nullptr;
      }
      piece = Shape{revol.Shape(), TagMap()};
      const gp_Lin line(axis);
      const gp_Vec dir(axis.Direction());
      const double rho = line.Distance(section.centre);
      const double h = gp_Vec(axis.Location(), section.centre).Dot(dir);
      on_round.push_back([=](const gp_Pnt &p) {
        const double dr = line.Distance(p) - rho;
        const double dh = gp_Vec(axis.Location(), p).Dot(dir) - h;
        return std::abs(std::hypot(dr, dh) - r) <= 1e-6 * std::max(1.0, r);
      });
    } else {
      // Run on past the slanted ends, then cut at their planes.
      // The section reaches as far from the edge as its farther foot; a plane
      // at the vertex cuts it within that distance times the slope, past it.
      const gp_Lin axis_line(sweep.start, sweep.d);
      const double extent =
          std::max(axis_line.Distance(section.feet[0]), axis_line.Distance(section.feet[1]));
      double before_start = sweep.past_start * sweep.span;
      double after_end = sweep.past_end * sweep.span;
      for (const Reach &reach : reaches[index]) {
        double &run_on = sweep.end_at(reach.vertex) == 0.0 ? before_start : after_end;
        run_on = std::max(run_on, extent * reach.slope + r);
      }
      gp_Trsf back;
      back.SetTranslation(gp_Vec(sweep.d) * -before_start);
      BRepBuilderAPI_Transform moved_back(section.face, back, Standard_True);
      BRepPrimAPI_MakePrism prism(moved_back.Shape(),
                                  gp_Vec(sweep.d) * (sweep.span + before_start + after_end));
      if (!prism.IsDone()) {
        return nullptr;
      }
      piece = Shape{prism.Shape(), TagMap()};
      for (const MaterialSide &side : cuts) {
        piece = *boolean_shapes(piece, Shape{side.solid, TagMap()}, 2);
      }
      if (count(piece.shape, TopAbs_SOLID) != 1) {
        return nullptr;
      }
      const gp_Lin line(section.centre, sweep.d);
      on_round.push_back([=](const gp_Pnt &p) {
        return std::abs(line.Distance(p) - r) <= 1e-6 * std::max(1.0, r);
      });
    }
    for (const std::size_t wall : sweep.cut_by) {
      piece = *boolean_shapes(piece, Shape{sides[wall].solid, TagMap()}, 1);
    }
    if (count(piece.shape, TopAbs_SOLID) == 0) {
      return nullptr;
    }
    pieces.push_back(piece.shape);
  }
  Shape tool{pieces.front(), TagMap()};
  for (std::size_t i = 1; i < pieces.size(); ++i) {
    tool = *boolean_shapes(tool, Shape{pieces[i], TagMap()}, 0);
  }
  // The tool must lie in the material: the cut removes all of its volume.
  // The fixed-order volume is off by ~1e-5 on the thin ends of a round near a
  // tangent junction, so both are measured with the Gauss-Kronrod volume.
  const double before = precise_volume_default(s.shape);
  const double expected = before - std::abs(precise_volume_default(tool.shape));
  // Its faces on the faces of the edges and on the end planes must be skin of
  // the part: where other material stands on them (a pin on the rounded
  // strip), the cut would undercut it and leave faces there. The area of the
  // result tells: the skin goes, every other face of the tool is new.
  double skin = 0.0;
  for (TopExp_Explorer f(tool.shape, TopAbs_FACE); f.More(); f.Next()) {
    const TopoDS_Face face = TopoDS::Face(f.Current());
    if (std::any_of(skins.begin(), skins.end(),
                    [&](const TopoDS_Face &own) { return same_side_surface(face, own); })) {
      skin += precise_area(face);
    }
  }
  const double area_before = precise_area(s.shape);
  const double expected_area = area_before + precise_area(tool.shape) - 2.0 * skin;
  auto fits = [&](const Shape &out) {
    return shape_valid(out) && count(out.shape, TopAbs_SOLID) == count(s.shape, TopAbs_SOLID) &&
           max_tolerance(out.shape) <= r / 4.0 &&
           std::abs(precise_volume_default(out.shape) - expected) <=
               1e-7 * std::max(1.0, std::abs(before)) &&
           std::abs(precise_area(out.shape) - expected_area) <= 1e-6 * std::max(1.0, area_before);
  };
  // General Fuse can drop a whole region when the tool's faces lie on the
  // part's seamed faces (a hull arm whose outline follows the boss wall), and
  // still call the result valid; with the seams split first it is right.
  std::unique_ptr<Shape> out = boolean_shapes(s, tool, 1);
  if (!fits(*out)) {
    BooleanOptions split;
    split.split_seams = true;
    out = boolean_shapes(s, tool, 1, split);
    if (!fits(*out)) {
      return nullptr;
    }
  }
  if (tag.empty()) {
    return out;
  }
  const std::vector<std::string> tags{std::string(tag)};
  for (TopExp_Explorer f(out->shape, TopAbs_FACE); f.More(); f.Next()) {
    const TopoDS_Face face = TopoDS::Face(f.Current());
    BRepGProp_Face gf(face);
    double u1, u2, v1, v2;
    gf.Bounds(u1, u2, v1, v2);
    const gp_Pnt mid = BRepAdaptor_Surface(face).Value((u1 + u2) / 2, (v1 + v2) / 2);
    if (std::any_of(on_round.begin(), on_round.end(),
                    [&](const auto &on) { return on(mid); })) {
      add_tags(out->tags, face, tags);
      for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
        add_tags(out->tags, e.Current(), tags);
      }
    }
  }
  return out;
}

// Largest distance, at 41 samples, between the 3D curve of `edge` and the
// surface point of its pcurve on `face` at the same parameter.
double pcurve_deviation(const TopoDS_Edge &edge, const TopoDS_Face &face) {
  const BRepAdaptor_Curve curve(edge);
  const BRepAdaptor_Curve on_face(edge, face);
  const double first = curve.FirstParameter();
  const double last = curve.LastParameter();
  double worst = 0.0;
  for (int i = 0; i <= 40; ++i) {
    const double t = first + (last - first) * i / 40.0;
    worst = std::max(worst, curve.Value(t).Distance(on_face.Value(t)));
  }
  return worst;
}

// UV points where the other edges of `face` reach `vertex`.
std::vector<gp_Pnt2d> uv_at_vertex(const TopoDS_Face &face, const TopoDS_Edge &skip,
                                   const TopoDS_Vertex &vertex) {
  std::vector<gp_Pnt2d> out;
  for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
    const TopoDS_Edge other = TopoDS::Edge(e.Current());
    if (other.IsSame(skip)) {
      continue;
    }
    TopoDS_Vertex a, b;
    TopExp::Vertices(TopoDS::Edge(other.Oriented(TopAbs_FORWARD)), a, b);
    double first = 0.0, last = 0.0;
    const Handle(Geom2d_Curve) pcurve =
        BRep_Tool::CurveOnSurface(other, face, first, last);
    if (pcurve.IsNull()) {
      continue;
    }
    if (a.IsSame(vertex)) {
      out.push_back(pcurve->Value(first));
    }
    if (b.IsSame(vertex)) {
      out.push_back(pcurve->Value(last));
    }
  }
  return out;
}

// A fillet can return an edge whose 3D curve is right but whose pcurve on one
// of its faces runs from the wrong end: BRepCheck_Analyzer accepts it, and the
// edge and its vertices get a tolerance as large as that pcurve's error. This
// rebuilds such pcurves from the 3D curve (projected, shifted by whole periods
// to meet the face's other edges) and tightens the tolerances again. Only edges
// above `limit` are touched, and only new ones (not in `input`): their 3D curve
// must lie on at least one of their faces, and they must not be seams. Returns
// false, with `shape` unchanged, when some loose edge does not fit.
bool repair_loose_pcurves(const TopoDS_Shape &shape, const TopoDS_Shape &input,
                          double limit) {
  TopTools_IndexedMapOfShape old;
  TopExp::MapShapes(input, TopAbs_EDGE, old);
  TopExp::MapShapes(input, TopAbs_VERTEX, old);
  TopTools_IndexedDataMapOfShapeListOfShape edge_faces;
  TopExp::MapShapesAndAncestors(shape, TopAbs_EDGE, TopAbs_FACE, edge_faces);
  struct Fix {
    TopoDS_Edge edge;
    TopoDS_Face face;
    Handle(Geom2d_Curve) pcurve;
  };
  std::vector<Fix> fixes;
  std::vector<TopoDS_Edge> loose;
  for (int i = 1; i <= edge_faces.Extent(); ++i) {
    const TopoDS_Edge edge = TopoDS::Edge(edge_faces.FindKey(i));
    if (BRep_Tool::Tolerance(edge) <= limit) {
      continue;
    }
    TopoDS_Vertex v_first, v_last;
    TopExp::Vertices(TopoDS::Edge(edge.Oriented(TopAbs_FORWARD)), v_first, v_last);
    if (BRep_Tool::Degenerated(edge) || old.Contains(edge) || v_first.IsNull() ||
        v_last.IsNull() || old.Contains(v_first) || old.Contains(v_last)) {
      return false;
    }
    double first = 0.0, last = 0.0;
    const Handle(Geom_Curve) curve = BRep_Tool::Curve(edge, first, last);
    if (curve.IsNull()) {
      return false;
    }
    std::vector<TopoDS_Face> bad;
    int good = 0;
    TopTools_IndexedMapOfShape faces;
    for (const TopoDS_Shape &f : edge_faces.FindFromIndex(i)) {
      faces.Add(f);
    }
    for (int k = 1; k <= faces.Extent(); ++k) {
      const TopoDS_Face face = TopoDS::Face(faces(k));
      if (BRep_Tool::IsClosed(edge, face)) {
        return false;
      }
      if (pcurve_deviation(edge, face) <= limit) {
        ++good;
      } else {
        bad.push_back(face);
      }
    }
    if (good == 0 || bad.empty()) {
      return false;
    }
    for (const TopoDS_Face &face : bad) {
      const Handle(Geom_Surface) surface = BRep_Tool::Surface(face);
      Handle(Geom2d_Curve) pcurve = GeomProjLib::Curve2d(curve, first, last, surface);
      if (pcurve.IsNull()) {
        return false;
      }
      const std::vector<gp_Pnt2d> at_first = uv_at_vertex(face, edge, v_first);
      const std::vector<gp_Pnt2d> at_last = uv_at_vertex(face, edge, v_last);
      if (at_first.empty() && at_last.empty()) {
        return false;
      }
      const double u_period = surface->IsUPeriodic() ? surface->UPeriod() : 0.0;
      const double v_period = surface->IsVPeriodic() ? surface->VPeriod() : 0.0;
      const gp_Pnt2d start = pcurve->Value(first);
      const gp_Pnt2d end = pcurve->Value(last);
      // Distance from `p` to the nearest of `targets` (a vertex on a seam has
      // two UV points one period apart; either one closes the wire).
      const auto nearest = [](const gp_Pnt2d &p, const std::vector<gp_Pnt2d> &targets) {
        double d = std::numeric_limits<double>::infinity();
        for (const gp_Pnt2d &uv : targets) {
          d = std::min(d, p.Distance(uv));
        }
        return targets.empty() ? 0.0 : d;
      };
      gp_Vec2d best_shift;
      double best = std::numeric_limits<double>::infinity();
      for (int iu = -3; iu <= 3; ++iu) {
        for (int iv = -3; iv <= 3; ++iv) {
          const gp_Vec2d shift(iu * u_period, iv * v_period);
          const double miss = std::max(nearest(start.Translated(shift), at_first),
                                       nearest(end.Translated(shift), at_last));
          if (miss < best) {
            best = miss;
            best_shift = shift;
          }
        }
      }
      // No whole-period shift closes the face's wire in UV: not this fault.
      if (best > 1e-5) {
        return false;
      }
      pcurve->Translate(best_shift);
      fixes.push_back({edge, face, pcurve});
    }
    loose.push_back(edge);
  }
  if (loose.empty()) {
    return false;
  }
  BRep_Builder builder;
  for (const Fix &fix : fixes) {
    builder.UpdateEdge(fix.edge, fix.pcurve, fix.face, Precision::Confusion());
  }
  for (const TopoDS_Edge &edge : loose) {
    Handle(BRep_TEdge)::DownCast(edge.TShape())->Tolerance(Precision::Confusion());
    for (TopExp_Explorer v(edge, TopAbs_VERTEX); v.More(); v.Next()) {
      Handle(BRep_TVertex)::DownCast(v.Current().TShape())
          ->Tolerance(Precision::Confusion());
    }
    BRepLib::SameParameter(edge, Precision::Confusion(), Standard_True);
  }
  // Raise the reset tolerances again where the faces at the repaired vertices
  // need it; other sub-shapes (some shared with `input`) are left alone.
  TopTools_IndexedDataMapOfShapeListOfShape vertex_faces;
  TopExp::MapShapesAndAncestors(shape, TopAbs_VERTEX, TopAbs_FACE, vertex_faces);
  TopTools_IndexedMapOfShape near;
  for (const TopoDS_Edge &edge : loose) {
    for (TopExp_Explorer v(edge, TopAbs_VERTEX); v.More(); v.Next()) {
      for (const TopoDS_Shape &f : vertex_faces.FindFromKey(v.Current())) {
        near.Add(f);
      }
    }
  }
  TopoDS_Compound around;
  builder.MakeCompound(around);
  for (int i = 1; i <= near.Extent(); ++i) {
    builder.Add(around, near(i));
  }
  BRepLib::UpdateTolerances(around);
  return true;
}

// "cylinder face at (x, y, z)": the surface type and the middle of the longest
// edge, a point on the face also when the face has no area.
std::string face_on_edge_text(const TopoDS_Face &face) {
  gp_Pnt at;
  double longest = -1.0;
  for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
    const TopoDS_Edge &edge = TopoDS::Edge(ex.Current());
    if (BRep_Tool::Degenerated(edge)) {
      continue;
    }
    const BRepAdaptor_Curve curve(edge);
    const double first = curve.FirstParameter(), last = curve.LastParameter();
    const gp_Pnt mid = curve.Value(0.5 * (first + last));
    const double reach =
        curve.Value(first).Distance(mid) + mid.Distance(curve.Value(last));
    if (reach > longest) {
      longest = reach;
      at = mid;
    }
  }
  const char *kind = "free-form";
  switch (BRepAdaptor_Surface(face).GetType()) {
  case GeomAbs_Plane:
    kind = "plane";
    break;
  case GeomAbs_Cylinder:
    kind = "cylinder";
    break;
  case GeomAbs_Cone:
    kind = "cone";
    break;
  case GeomAbs_Sphere:
    kind = "sphere";
    break;
  case GeomAbs_Torus:
    kind = "torus";
    break;
  case GeomAbs_BezierSurface:
  case GeomAbs_BSplineSurface:
    kind = "spline";
    break;
  default:
    break;
  }
  // Four decimals, without "-0".
  const auto num = [](double v) {
    const double r = std::round(v * 1e4) / 1e4;
    return r == 0.0 ? 0.0 : r;
  };
  std::ostringstream out;
  out << std::setprecision(10) << kind << " face at (" << num(at.X()) << ", "
      << num(at.Y()) << ", " << num(at.Z()) << ")";
  return out.str();
}

// Takes one triangulation run from the area miss hook: true when the run must
// see every face's triangles with twice their area.
bool take_area_miss() {
  if (injected_mesh_area_miss == 0) {
    return false;
  }
  --injected_mesh_area_miss;
  return true;
}

// The area of the triangles `mesh` of a face with location `loc`.
double triangles_area(const Poly_Triangulation &mesh, const TopLoc_Location &loc) {
  const gp_Trsf trsf = loc.Transformation();
  double area = 0.0;
  for (int i = 1; i <= mesh.NbTriangles(); ++i) {
    int a, b, c;
    mesh.Triangle(i).Get(a, b, c);
    const gp_XYZ p = mesh.Node(a).Transformed(trsf).XYZ();
    const gp_XYZ q = mesh.Node(b).Transformed(trsf).XYZ();
    const gp_XYZ r = mesh.Node(c).Transformed(trsf).XYZ();
    area += 0.5 * ((q - p) ^ (r - p)).Modulus();
  }
  return area;
}

// The miss of the triangles `mesh` of `face` (linear deflection `tolerance`,
// angular 0.3), or nothing when they cover it. They cover it when their area
// lies within the chord error of the face's area (BRepGProp): the boundary
// polygons lie within `tolerance` of the edges, so the outline encloses at most
// perimeter × tolerance more or less; inside, an angle of 0.3 rad per triangle
// loses at most ~1 % on a doubly curved surface (θ²/24 per direction). The
// bound takes twice each. Measured on the T296 part at tolerance 0.17: every
// covered face stays below 0.3 of the perimeter term; the twisted face is 22 %
// (195 of 870) off. Faces whose properties OCCT cannot integrate pass.
std::optional<AreaMiss> area_miss(const TopoDS_Face &face,
                                  const Poly_Triangulation &mesh,
                                  const TopLoc_Location &loc, double tolerance,
                                  bool doubled) {
  try {
    GProp_GProps surface;
    GProp_GProps length;
    BRepGProp::SurfaceProperties(face, surface);
    BRepGProp::LinearProperties(face, length);
    const double area = surface.Mass();
    const double got = (doubled ? 2.0 : 1.0) * triangles_area(mesh, loc);
    if (std::abs(got - area) >
        0.02 * std::abs(area) + 2.0 * length.Mass() * tolerance) {
      return AreaMiss{got, area};
    }
  } catch (const Standard_Failure &) {
  }
  return std::nullopt;
}

// "; its triangles have area A, the face B" for a miss.
std::string area_miss_text(const AreaMiss &miss) {
  std::ostringstream out;
  out << std::setprecision(6) << "its triangles have area " << miss.mesh
      << ", the face " << miss.face;
  return out.str();
}

// The linear deflections of a triangulation, as fractions of the export
// tolerance: when a face fails the check (`area_miss`) at the export
// tolerance, the faces are meshed again finer. A flat strip narrower than the
// deflection (0.04 between two rounds of a ring wall, tolerance 0.12) can mesh
// as a sliver of 0.15 of its 414 area; at half the tolerance it is covered.
// Which runs give the sliver depends on the face's edges to the last bit, so an
// identity transform of an operand could decide it.
constexpr double kMeshScales[] = {1.0, 0.5, 0.25};

// The first of `faces` (faces of `out`) that has no triangulation or one that
// does not cover it (`area_miss`). One triangulation of a copy of those faces,
// with the tolerance of an export; when a face fails, again at the finer
// deflections of `kMeshScales`. A face fails only when it fails at all of
// them; the error names the failure at the export tolerance.
Unmeshable first_unmeshable(const TopoDS_Shape &out,
                            const std::vector<TopoDS_Face> &faces) {
  BRep_Builder builder;
  TopoDS_Compound changed;
  builder.MakeCompound(changed);
  for (const TopoDS_Face &face : faces) {
    builder.Add(changed, face);
  }
  Bnd_Box bounds;
  BRepBndLib::Add(out, bounds, Standard_False);
  const double export_tolerance = 1e-3 * std::sqrt(bounds.SquareExtent());
  const bool doubled = take_area_miss();
  std::optional<Unmeshable> first;
  for (const double scale : kMeshScales) {
    const double tolerance = scale * export_tolerance;
    const TopoDS_Shape copy =
        BRepBuilderAPI_Copy(changed, Standard_True, Standard_False).Shape();
    BRepMesh_IncrementalMesh(copy, tolerance, Standard_False, 0.3,
                             Standard_False);
    ++check_mesh_count;
    Unmeshable bad;
    // The copy keeps the order of the faces.
    std::size_t i = 0;
    for (TopoDS_Iterator it(copy); it.More() && i < faces.size();
         it.Next(), ++i) {
      const TopoDS_Face &face = TopoDS::Face(it.Value());
      TopLoc_Location loc;
      const Handle(Poly_Triangulation) mesh =
          BRep_Tool::Triangulation(face, loc);
      if (mesh.IsNull() || mesh->NbTriangles() == 0) {
        bad = Unmeshable{&faces[i], std::nullopt};
        break;
      }
      if (std::optional<AreaMiss> miss =
              area_miss(face, *mesh, loc, tolerance, doubled)) {
        bad = Unmeshable{&faces[i], miss};
        break;
      }
    }
    if (bad.face == nullptr) {
      return Unmeshable{};
    }
    if (!first) {
      first = bad;
    }
  }
  return *first;
}

// The error of a result whose face `bad.face` fails the triangulation check.
[[noreturn]] void throw_unmeshable(const Unmeshable &bad) {
  // The Rust side knows this error by its start (UNMESHABLE_MARK).
  std::string what = face_on_edge_text(*bad.face);
  if (bad.miss) {
    what += " (" + area_miss_text(*bad.miss) +
            ": the triangulation does not cover the face)";
  }
  throw UserError("a face of the result cannot be triangulated: " + what +
                  ". Such a solid has no STL, 3MF or PNG and can be broken in "
                  "STEP.");
}

// Throws when a face that the feature made or changed (a face of `out` that
// `input` does not have) cannot be triangulated; the error names the first one.
// BRepCheck_Analyzer accepts such a face, e.g. one of zero width between two
// coincident edges, where a round ends in one point with another one.
void refuse_unmeshable(const Shape &out, const TopoDS_Shape &input,
                       const std::string &tag) {
  TopTools_IndexedMapOfShape old, all;
  TopExp::MapShapes(input, TopAbs_FACE, old);
  TopExp::MapShapes(out.shape, TopAbs_FACE, all);
  std::vector<TopoDS_Face> faces;
  for (int i = 1; i <= all.Extent(); ++i) {
    if (!old.Contains(all(i))) {
      faces.push_back(TopoDS::Face(all(i)));
    }
  }
  if (faces.empty()) {
    return;
  }
  ++mesh_check_run_count;
  mesh_check_face_count += faces.size();
  Unmeshable bad = first_unmeshable(out.shape, faces);
  if (injected_unmeshable > 0) {
    --injected_unmeshable;
    for (const TopoDS_Face &face : faces) {
      const std::vector<std::string> *tags = out.tags.Seek(face);
      if (bad.face == nullptr && tags != nullptr &&
          std::find(tags->begin(), tags->end(), tag) != tags->end()) {
        bad.face = &face;
      }
    }
  }
  if (bad.face != nullptr) {
    throw_unmeshable(bad);
  }
}

// The first of `faces` of a boolean result `out` that fails the triangulation
// check (`first_unmeshable`), or none. A General Fuse result of faces that
// nearly coincide can pass BRepCheck_Analyzer with overlapping edges on one
// circle (an arc that follows a boss only to 5e-7), and the plane they bound
// has no triangulation. `injected` tells whether the test hook made the face.
Unmeshable boolean_unmeshable(const TopoDS_Shape &out,
                              const std::vector<TopoDS_Face> &faces,
                              bool &injected) {
  injected = false;
  if (faces.empty()) {
    return Unmeshable{};
  }
  ++boolean_mesh_run_count;
  boolean_mesh_face_count += faces.size();
  Unmeshable bad = first_unmeshable(out, faces);
  if (injected_unmeshable_boolean > 0) {
    --injected_unmeshable_boolean;
    if (bad.face == nullptr) {
      bad.face = &faces.front();
      injected = true;
    }
  }
  return bad;
}

// 2 · area / perimeter of `face`: the width of a long thin strip.
double face_width(const TopoDS_Face &face) {
  GProp_GProps area;
  GProp_GProps length;
  BRepGProp::SurfaceProperties(face, area);
  BRepGProp::LinearProperties(face, length);
  return length.Mass() > 0.0 ? 2.0 * area.Mass() / length.Mass() : 0.0;
}

// `out` without the strip faces of the feature: faces that `input` does not
// have and that are narrower than 1e-6 of the size of `out`. OCCT leaves such a
// face where a round ends against another one, folded onto itself, on some
// inputs on one CPU architecture only (seen on x86_64: two faces 1.7e-5 wide on
// a part 180 long). BRepCheck_Analyzer accepts them; the self-interference
// check does not. ShapeFix_FixSmallFace removes them and merges their edges;
// the tags follow its history. Throws when a strip stays, or the repair breaks
// the solid or changes its volume.
std::unique_ptr<Shape> without_strip_faces(std::unique_ptr<Shape> out,
                                           const TopoDS_Shape &input) {
  TopTools_IndexedMapOfShape old;
  TopExp::MapShapes(input, TopAbs_FACE, old);
  Bnd_Box bounds;
  BRepBndLib::Add(out->shape, bounds, Standard_False);
  const double narrow = 1e-6 * std::sqrt(bounds.SquareExtent());
  const auto strip = [&](const TopoDS_Shape &s) -> std::optional<TopoDS_Face> {
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s, TopAbs_FACE, faces);
    for (int i = 1; i <= faces.Extent(); ++i) {
      const TopoDS_Face &face = TopoDS::Face(faces(i));
      if (!old.Contains(face) && face_width(face) < narrow) {
        return face;
      }
    }
    return std::nullopt;
  };
  const std::optional<TopoDS_Face> first = strip(out->shape);
  if (!first) {
    return out;
  }
  const auto volume = [](const TopoDS_Shape &s) {
    GProp_GProps props;
    BRepGProp::VolumeProperties(s, props);
    return props.Mass();
  };
  const auto refuse = [&](const char *why) {
    std::ostringstream message;
    message << "the result has a strip face only " << face_width(*first)
            << " wide (" << face_on_edge_text(*first)
            << ") that cannot be removed: " << why;
    return std::runtime_error(message.str());
  };
  ShapeFix_FixSmallFace fix;
  fix.Init(out->shape);
  fix.SetPrecision(narrow);
  fix.SetMaxTolerance(10.0 * narrow);
  fix.Perform();
  auto fixed = std::make_unique<Shape>();
  fixed->shape = fix.FixShape();
  ReShapeHistory history{fix.Context()->History()};
  fixed->tags = propagate(history, {out.get()}, fixed->shape);
  if (strip(fixed->shape)) {
    throw refuse("ShapeFix_FixSmallFace leaves it");
  }
  if (!shape_valid(*fixed)) {
    throw refuse("without it the solid fails BRepCheck_Analyzer");
  }
  const double before = volume(out->shape);
  if (std::abs(volume(fixed->shape) - before) >
      1e-6 * std::max(1.0, std::abs(before))) {
    throw refuse("without it the volume changes");
  }
  return fixed;
}

// The face checks of a fillet or chamfer result `out` of `input`: every face of
// the feature triangulated (refuse_unmeshable), then strip faces removed
// (without_strip_faces). The order matters: a result that the triangulation
// check refuses stays refused, so the caller's fallbacks run. With the repair
// first, the first try of the T222 hub pocket (split_hub_wall_fillet.rs) passed
// and lost a pin that stands in the round's corner.
std::unique_ptr<Shape> checked_faces(std::unique_ptr<Shape> out,
                                     const TopoDS_Shape &input,
                                     const std::string &tag) {
  refuse_unmeshable(*out, input, tag);
  const TopoDS_Shape before = out->shape;
  out = without_strip_faces(std::move(out), input);
  if (!out->shape.IsSame(before)) {
    refuse_unmeshable(*out, input, tag);
  }
  return out;
}

// The tolerances of the edges and vertices of a shape. A fillet that fails can
// leave a large tolerance in a vertex of its input (seen: 33 mm), and every
// later operation on that input then takes the vertex for a wide one.
class Tolerances {
public:
  explicit Tolerances(const TopoDS_Shape &shape) {
    TopTools_IndexedMapOfShape parts;
    TopExp::MapShapes(shape, TopAbs_EDGE, parts);
    TopExp::MapShapes(shape, TopAbs_VERTEX, parts);
    for (int i = 1; i <= parts.Extent(); ++i) {
      const TopoDS_Shape &part = parts(i);
      kept_.push_back({part, part.ShapeType() == TopAbs_EDGE
                                 ? BRep_Tool::Tolerance(TopoDS::Edge(part))
                                 : BRep_Tool::Tolerance(TopoDS::Vertex(part))});
    }
  }
  void restore() const {
    for (const auto &[part, tolerance] : kept_) {
      if (part.ShapeType() == TopAbs_EDGE) {
        Handle(BRep_TEdge)::DownCast(part.TShape())->Tolerance(tolerance);
      } else {
        Handle(BRep_TVertex)::DownCast(part.TShape())->Tolerance(tolerance);
      }
    }
  }

private:
  std::vector<std::pair<TopoDS_Shape, double>> kept_;
};

// Runs the fillet or chamfer `f` of `s`. When it throws (a stop by the watchdog
// too) or gives no valid solid, `s` gets back the tolerances it had before the
// call. A valid result shares edges and vertices with `s`, so they stay as
// OCCT left them.
template <typename F>
std::unique_ptr<Shape> keeping_input(const Shape &s, F f) {
  const Tolerances tolerances =
      guarded([&] { return Tolerances(s.shape); });
  std::unique_ptr<Shape> out;
  try {
    out = f();
    if (out && guarded([&] { return shape_valid(*out); })) {
      return out;
    }
  } catch (...) {
    tolerances.restore();
    throw;
  }
  tolerances.restore();
  return out;
}

// The cylinder or cone below a face, in world coordinates.
struct RoundSurface {
  gp_Ax3 frame;
  double radius = 0.0;
  double half_angle = 0.0; // 0: a cylinder

  gp_Pnt value(double u, double v) const {
    return half_angle == 0.0
               ? ElSLib::CylinderValue(u, v, frame, radius)
               : ElSLib::ConeValue(u, v, frame, radius, half_angle);
  }
  // (u, v) of the point of the surface nearest to `p`, u in 0..2 pi.
  gp_Pnt2d parameters(const gp_Pnt &p) const {
    double u = 0.0, v = 0.0;
    if (half_angle == 0.0) {
      ElSLib::CylinderParameters(frame, radius, p, u, v);
    } else {
      ElSLib::ConeParameters(frame, radius, half_angle, p, u, v);
    }
    return gp_Pnt2d(u, v);
  }
  bool contains(const gp_Pnt &p) const {
    const gp_Pnt2d uv = parameters(p);
    return value(uv.X(), uv.Y()).Distance(p) <= 1e-6;
  }
  gp_Vec normal(double u, double v) const {
    gp_Pnt p;
    gp_Vec du, dv;
    if (half_angle == 0.0) {
      ElSLib::CylinderD1(u, v, frame, radius, p, du, dv);
    } else {
      ElSLib::ConeD1(u, v, frame, radius, half_angle, p, du, dv);
    }
    return du.Crossed(dv);
  }
  // The same surface with a right-handed frame and its angle 0 at `angle` of
  // this frame.
  RoundSurface turned(double angle) const {
    const gp_Vec x = gp_Vec(frame.XDirection()) * std::cos(angle) +
                     gp_Vec(frame.YDirection()) * std::sin(angle);
    return {gp_Ax3(frame.Location(), frame.Direction(), gp_Dir(x)), radius,
            half_angle};
  }
  Handle(Geom_Surface) geometry() const {
    if (half_angle == 0.0) {
      return new Geom_CylindricalSurface(frame, radius);
    }
    return new Geom_ConicalSurface(frame, half_angle, radius);
  }
};

std::optional<RoundSurface> round_surface_of(const TopoDS_Face &face) {
  const BRepAdaptor_Surface surface(face, Standard_False);
  if (surface.GetType() == GeomAbs_Cylinder) {
    const gp_Cylinder c = surface.Cylinder();
    return RoundSurface{c.Position(), c.Radius(), 0.0};
  }
  if (surface.GetType() == GeomAbs_Cone) {
    const gp_Cone c = surface.Cone();
    return RoundSurface{c.Position(), c.RefRadius(), c.SemiAngle()};
  }
  return std::nullopt;
}

struct UvBox {
  double umin = 0.0, umax = 0.0, vmin = 0.0, vmax = 0.0;
};

UvBox uv_box(const TopoDS_Face &face) {
  UvBox box;
  BRepTools::UVBounds(face, box.umin, box.umax, box.vmin, box.vmax);
  return box;
}

// True when `face` lies on `surface`.
bool lies_on(const TopoDS_Face &face, const RoundSurface &surface) {
  const std::optional<RoundSurface> own = round_surface_of(face);
  if (!own || (own->half_angle == 0.0) != (surface.half_angle == 0.0)) {
    return false;
  }
  const UvBox box = uv_box(face);
  for (const double u : {0.0, 2.0, 4.0}) {
    for (const double v : {box.vmin, box.vmax}) {
      if (!surface.contains(own->value(u, v))) {
        return false;
      }
    }
  }
  return true;
}

// The images of `edges` in the history `algo`, each once.
template <typename Algo>
std::vector<TopoDS_Edge> edge_images(Algo &algo,
                                     const std::vector<TopoDS_Edge> &edges) {
  TopTools_IndexedMapOfShape images;
  for (const TopoDS_Edge &edge : edges) {
    const TopTools_ListOfShape &modified = algo.Modified(edge);
    if (!modified.IsEmpty()) {
      for (const TopoDS_Shape &image : modified) {
        images.Add(image);
      }
    } else if (!algo.IsDeleted(edge)) {
      images.Add(edge);
    }
  }
  std::vector<TopoDS_Edge> out;
  for (int i = 1; i <= images.Extent(); ++i) {
    out.push_back(TopoDS::Edge(images(i)));
  }
  return out;
}

// A part with the edges that a feature takes.
struct PickedPart {
  Shape part;
  std::vector<TopoDS_Edge> picked;
};

// The connected faces of one part on one cylinder or cone.
struct RoundWall {
  RoundSurface surface;
  std::vector<TopoDS_Face> faces; // oriented as in the part
  // The edges between a face of the wall and another face, oriented as in the
  // face of the wall.
  struct Border {
    TopoDS_Edge edge;
    TopoDS_Face face;
  };
  std::vector<Border> border;
  // The angle on `surface` of an edge that is the seam of a face.
  std::optional<double> seam;
};

// The wall of `start`, or nothing if it runs through the apex of a cone.
std::optional<RoundWall>
round_wall(const TopoDS_Shape &part, const TopoDS_Face &start,
           const RoundSurface &surface,
           const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_edge) {
  TopTools_IndexedMapOfShape all, members;
  TopExp::MapShapes(part, TopAbs_FACE, all);
  members.Add(all(all.FindIndex(start)));
  for (int i = 1; i <= members.Extent(); ++i) {
    for (TopExp_Explorer e(members(i), TopAbs_EDGE); e.More(); e.Next()) {
      if (BRep_Tool::Degenerated(TopoDS::Edge(e.Current()))) {
        return std::nullopt;
      }
      for (const TopoDS_Shape &next : faces_of_edge.FindFromKey(e.Current())) {
        if (!members.Contains(next) && lies_on(TopoDS::Face(next), surface)) {
          members.Add(all(all.FindIndex(next)));
        }
      }
    }
  }
  RoundWall wall{surface, {}, {}, std::nullopt};
  NCollection_DataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> uses;
  for (int i = 1; i <= members.Extent(); ++i) {
    const TopoDS_Face face = TopoDS::Face(members(i));
    wall.faces.push_back(face);
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
      if (int *n = uses.ChangeSeek(e.Current())) {
        ++*n;
      } else {
        uses.Bind(e.Current(), 1);
      }
      const TopoDS_Edge edge = TopoDS::Edge(e.Current());
      if (BRep_Tool::IsClosed(edge, face)) {
        const BRepAdaptor_Curve curve(edge);
        wall.seam =
            surface.parameters(curve.Value(curve.FirstParameter())).X();
      }
    }
  }
  for (const TopoDS_Face &face : wall.faces) {
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
      if (uses.Find(e.Current()) == 1) {
        wall.border.push_back({TopoDS::Edge(e.Current()), face});
      }
    }
  }
  return wall;
}

// A range of angles of a wall's surface between two corners of the wall.
struct ClearRange {
  double middle = 0.0;
  double width = 0.0;
};

// The ranges without a corner of the wall, the widest first. A vertex where
// the border runs smoothly along one neighbour is not a corner.
std::vector<ClearRange> clear_ranges(
    const RoundWall &wall,
    const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_edge) {
  struct Meet {
    int edges = 0;
    TopTools_MapOfShape neighbours;
  };
  std::map<const TopoDS_TShape *, Meet> meets;
  TopTools_IndexedMapOfShape vertices;
  for (const RoundWall::Border &b : wall.border) {
    TopTools_IndexedMapOfShape ends;
    TopExp::MapShapes(b.edge, TopAbs_VERTEX, ends);
    for (int i = 1; i <= ends.Extent(); ++i) {
      vertices.Add(ends(i));
      Meet &meet = meets[ends(i).TShape().get()];
      ++meet.edges;
      for (const TopoDS_Shape &f : faces_of_edge.FindFromKey(b.edge)) {
        if (!f.IsSame(b.face)) {
          meet.neighbours.Add(f);
        }
      }
    }
  }
  std::vector<double> corners;
  for (int i = 1; i <= vertices.Extent(); ++i) {
    const Meet &meet = meets[vertices(i).TShape().get()];
    if (meet.edges > 2 || meet.neighbours.Extent() > 1) {
      corners.push_back(
          wall.surface.parameters(BRep_Tool::Pnt(TopoDS::Vertex(vertices(i))))
              .X());
    }
  }
  if (corners.empty()) {
    return {};
  }
  std::sort(corners.begin(), corners.end());
  std::vector<ClearRange> ranges;
  for (std::size_t i = 0; i < corners.size(); ++i) {
    const double next = i + 1 < corners.size() ? corners[i + 1]
                                               : corners[0] + 2.0 * M_PI;
    if (next - corners[i] > 1e-2) {
      ranges.push_back({0.5 * (next + corners[i]), next - corners[i]});
    }
  }
  std::stable_sort(ranges.begin(), ranges.end(),
                   [](const ClearRange &a, const ClearRange &b) {
                     return a.width > b.width;
                   });
  return ranges;
}

// A point where the border of a wall crosses a line along the wall's axis.
struct Crossing {
  TopoDS_Edge edge;
  double at = 0.0; // the parameter on the edge
  double v = 0.0;  // on the wall's surface
};

// The crossings of the border with the line at the angle `angle`, by v. A
// vertex counts once.
std::vector<Crossing> border_crossings(const RoundWall &wall, double angle) {
  std::vector<Crossing> found;
  for (const RoundWall::Border &b : wall.border) {
    const RoundSurface own = *round_surface_of(b.face);
    const UvBox box = uv_box(b.face);
    const double v = 0.5 * (box.vmin + box.vmax);
    const double height =
        wall.surface.parameters(own.value(0.0, v)).Y();
    const double u = own.parameters(wall.surface.value(angle, height)).X();
    double first = 0.0, last = 0.0;
    const Handle(Geom2d_Curve) curve =
        BRep_Tool::CurveOnSurface(b.edge, b.face, first, last);
    if (curve.IsNull()) {
      throw std::runtime_error("an edge of a round wall has no curve on it");
    }
    const Handle(Geom2d_TrimmedCurve) piece =
        new Geom2d_TrimmedCurve(curve, first, last);
    const double turn = 2.0 * M_PI;
    for (double at = u + turn * std::floor((box.umin - u) / turn);
         at <= box.umax + 1e-9; at += turn) {
      const Handle(Geom2d_Line) line =
          new Geom2d_Line(gp_Pnt2d(at, 0.0), gp_Dir2d(0.0, 1.0));
      const Geom2dAPI_InterCurveCurve cross(piece, line, 1e-9);
      for (int i = 1; i <= cross.NbPoints(); ++i) {
        const gp_Pnt2d uv = cross.Point(i);
        found.push_back({b.edge, cross.Intersector().Point(i).ParamOnFirst(),
                         wall.surface.parameters(own.value(uv.X(), uv.Y())).Y()});
      }
    }
  }
  std::sort(found.begin(), found.end(),
            [](const Crossing &a, const Crossing &b) { return a.v < b.v; });
  found.erase(std::unique(found.begin(), found.end(),
                          [](const Crossing &a, const Crossing &b) {
                            return b.v - a.v <= 1e-6;
                          }),
              found.end());
  return found;
}

// A place for the seam of a wall: the middle of a range, and where the border
// crosses it (nowhere: the wall does not reach this angle and needs no seam).
struct SeamPlace {
  ClearRange range;
  std::vector<Crossing> crossings;
};

// The places among `ranges`, the best first. A seam in the part of the wall
// next to a picked edge that runs along the axis (the wall of a pocket) breaks
// the round of that edge, however far away it is, so these come last.
std::vector<SeamPlace> seam_places(const RoundWall &wall,
                                   const std::vector<ClearRange> &ranges,
                                   const std::vector<TopoDS_Edge> &picked) {
  std::vector<gp_Pnt2d> middles; // of the picked edges along the axis
  for (const RoundWall::Border &b : wall.border) {
    const BRepAdaptor_Curve curve(b.edge);
    if (curve.GetType() == GeomAbs_Line &&
        std::any_of(picked.begin(), picked.end(), [&](const TopoDS_Edge &e) {
          return e.IsSame(b.edge);
        })) {
      middles.push_back(wall.surface.parameters(curve.Value(
          0.5 * (curve.FirstParameter() + curve.LastParameter()))));
    }
  }
  std::vector<SeamPlace> clear, beside;
  for (const ClearRange &range : ranges) {
    const std::vector<Crossing> at = border_crossings(wall, range.middle);
    // More than two crossings: a line there leaves the wall in between.
    if (!at.empty() &&
        (at.size() != 2 || at[0].edge.IsSame(at[1].edge))) {
      continue;
    }
    const bool next_to_picked =
        !at.empty() &&
        std::any_of(middles.begin(), middles.end(), [&](const gp_Pnt2d &m) {
          const double away = std::abs(
              std::remainder(m.X() - range.middle, 2.0 * M_PI));
          return std::abs(away - 0.5 * range.width) <= 1e-6 &&
                 at[0].v < m.Y() && m.Y() < at[1].v;
        });
    (next_to_picked ? beside : clear).push_back({range, at});
  }
  clear.insert(clear.end(), beside.begin(), beside.end());
  return clear;
}

// The two parts of `edge` before and after the parameter `at`, as a wire
// oriented like `edge`. Nothing when a vertex of the edge is there.
std::optional<TopoDS_Wire> cut_edge(const TopoDS_Edge &edge, double at) {
  const TopoDS_Edge whole = TopoDS::Edge(edge.Oriented(TopAbs_FORWARD));
  const BRepAdaptor_Curve curve(whole);
  const gp_Pnt point = curve.Value(at);
  TopoDS_Vertex ends[2];
  TopExp::Vertices(whole, ends[0], ends[1]);
  for (const TopoDS_Vertex &end : ends) {
    if (BRep_Tool::Pnt(end).Distance(point) <= 1e-6) {
      return std::nullopt;
    }
  }
  BRep_Builder builder;
  TopoDS_Vertex middle;
  builder.MakeVertex(middle, point, BRep_Tool::Tolerance(edge));
  double first = 0.0, last = 0.0;
  BRep_Tool::Range(whole, first, last);
  TopoDS_Wire wire;
  builder.MakeWire(wire);
  for (const bool before : {true, false}) {
    TopoDS_Edge part = TopoDS::Edge(whole.EmptyCopied());
    builder.Add(part, (before ? ends[0] : middle).Oriented(TopAbs_FORWARD));
    builder.Add(part, (before ? middle : ends[1]).Oriented(TopAbs_REVERSED));
    builder.Range(part, before ? first : at, before ? at : last);
    builder.Add(wire, part);
  }
  wire.Orientation(edge.Orientation());
  return wire;
}

// `in` after `reshape`, whose changes of edges are in `history`.
PickedPart reshaped(const PickedPart &in, BRepTools_ReShape &reshape,
                    const Handle(BRepTools_History) & history) {
  PickedPart out{Shape{reshape.Apply(in.part.shape), TagMap()}, {}};
  TopTools_IndexedMapOfShape faces;
  TopExp::MapShapes(in.part.shape, TopAbs_FACE, faces);
  for (int i = 1; i <= faces.Extent(); ++i) {
    const TopoDS_Shape image = reshape.Value(faces(i));
    if (!image.IsSame(faces(i))) {
      history->AddModified(faces(i), image);
    }
  }
  ReShapeHistory images{history};
  out.part.tags = propagate(images, {&in.part}, out.part.shape);
  out.picked = edge_images(images, in.picked);
  return out;
}

// The parameter of `p` on the line or conic of `edge` continued past its last
// end (or its first one, backwards). Nothing when `p` is not on it.
std::optional<double> continued_parameter(const TopoDS_Edge &edge,
                                          bool past_last, const gp_Pnt &p) {
  const BRepAdaptor_Curve curve(edge);
  double at = 0.0;
  switch (curve.GetType()) {
  case GeomAbs_Line:
    at = ElCLib::Parameter(curve.Line(), p);
    break;
  case GeomAbs_Circle:
    at = ElCLib::Parameter(curve.Circle(), p);
    break;
  case GeomAbs_Ellipse:
    at = ElCLib::Parameter(curve.Ellipse(), p);
    break;
  case GeomAbs_Hyperbola:
    at = ElCLib::Parameter(curve.Hyperbola(), p);
    break;
  case GeomAbs_Parabola:
    at = ElCLib::Parameter(curve.Parabola(), p);
    break;
  default:
    return std::nullopt;
  }
  const double from = past_last ? curve.LastParameter() : curve.FirstParameter();
  if (curve.GetType() == GeomAbs_Circle || curve.GetType() == GeomAbs_Ellipse) {
    // The first time the curve comes to `p` after its end.
    const double turn = 2.0 * M_PI;
    at = past_last ? at + turn * (std::floor((from + 1e-9 - at) / turn) + 1.0)
                   : at - turn * (std::floor((at - from + 1e-9) / turn) + 1.0);
  }
  if ((past_last ? at <= from : at >= from) ||
      curve.Value(at).Distance(p) > 1e-6) {
    return std::nullopt;
  }
  return at;
}

// Joins the two edges at `vertex` if they are parts of one line or conic, lie
// between the same two faces, and no other edge ends there: an old seam leaves
// such a vertex.
void join_edges_at(PickedPart &in, const TopoDS_Vertex &vertex) {
  TopTools_IndexedDataMapOfShapeListOfShape edges_of_vertex, faces_of_edge;
  TopExp::MapShapesAndAncestors(in.part.shape, TopAbs_VERTEX, TopAbs_EDGE,
                                edges_of_vertex);
  const TopTools_ListOfShape *at = edges_of_vertex.Seek(vertex);
  if (at == nullptr) {
    return;
  }
  TopTools_IndexedMapOfShape edges;
  for (const TopoDS_Shape &edge : *at) {
    edges.Add(edge.Oriented(TopAbs_FORWARD));
  }
  if (edges.Extent() != 2) {
    return;
  }
  const TopoDS_Edge kept = TopoDS::Edge(edges(1));
  const TopoDS_Edge gone = TopoDS::Edge(edges(2));
  TopExp::MapShapesAndAncestors(in.part.shape, TopAbs_EDGE, TopAbs_FACE,
                                faces_of_edge);
  TopTools_IndexedMapOfShape faces, others;
  for (const TopoDS_Shape &face : faces_of_edge.FindFromKey(kept)) {
    faces.Add(face);
  }
  for (const TopoDS_Shape &face : faces_of_edge.FindFromKey(gone)) {
    others.Add(face);
  }
  if (faces.Extent() != 2 || others.Extent() != 2 ||
      !others.Contains(faces(1)) || !others.Contains(faces(2))) {
    return;
  }
  TopoDS_Vertex ends[2], far[2];
  TopExp::Vertices(kept, ends[0], ends[1]);
  TopExp::Vertices(gone, far[0], far[1]);
  if (ends[0].IsSame(ends[1]) || far[0].IsSame(far[1])) {
    return;
  }
  const TopoDS_Vertex other = far[0].IsSame(vertex) ? far[1] : far[0];
  const bool at_last = ends[1].IsSame(vertex);
  double first = 0.0, last = 0.0;
  const Handle(Geom_Curve) curve = BRep_Tool::Curve(kept, first, last);
  const double old_middle = 0.5 * (first + last);
  // The other edge must lie on the continuation of this curve.
  const BRepAdaptor_Curve rest(gone);
  const std::optional<double> middle = continued_parameter(
      kept, at_last,
      rest.Value(0.5 * (rest.FirstParameter() + rest.LastParameter())));
  const std::optional<double> end =
      continued_parameter(kept, at_last, BRep_Tool::Pnt(other));
  if (!middle || !end || (at_last ? *middle > *end : *middle < *end)) {
    return;
  }
  (at_last ? last : first) = *end;
  BRep_Builder builder;
  TopoDS_Edge joined;
  builder.MakeEdge(joined, curve,
                   std::max(BRep_Tool::Tolerance(kept), BRep_Tool::Tolerance(gone)));
  builder.Add(joined, (at_last ? ends[0] : other).Oriented(TopAbs_FORWARD));
  builder.Add(joined, (at_last ? other : ends[1]).Oriented(TopAbs_REVERSED));
  for (int i = 1; i <= 2; ++i) {
    const TopoDS_Face face = TopoDS::Face(faces(i));
    const GeomAbs_SurfaceType type =
        BRepAdaptor_Surface(face, Standard_False).GetType();
    if (type != GeomAbs_Plane && type != GeomAbs_Cylinder &&
        type != GeomAbs_Cone) {
      return;
    }
    double from = 0.0, to = 0.0;
    const Handle(Geom2d_Curve) old =
        BRep_Tool::CurveOnSurface(kept, face, from, to);
    TopLoc_Location place;
    const Handle(Geom_Surface) surface = BRep_Tool::Surface(face, place);
    const Handle(Geom2d_Curve) on_face = GeomProjLib::Curve2d(
        Handle(Geom_Curve)::DownCast(
            curve->Transformed(place.Inverted().Transformation())),
        first, last, surface);
    if (old.IsNull() || on_face.IsNull()) {
      return;
    }
    const gp_Vec2d miss(on_face->Value(old_middle), old->Value(old_middle));
    const double turn = 2.0 * M_PI;
    const double shift =
        type == GeomAbs_Plane ? 0.0 : turn * std::round(miss.X() / turn);
    if (gp_Vec2d(miss.X() - shift, miss.Y()).Magnitude() > 1e-5) {
      return;
    }
    on_face->Translate(gp_Vec2d(shift, 0.0));
    builder.UpdateEdge(joined, on_face, face, BRep_Tool::Tolerance(joined));
  }
  builder.Range(joined, first, last);
  // A conic on a cone has an approximated curve in (u, v).
  const double deviation =
      std::max(pcurve_deviation(joined, TopoDS::Face(faces(1))),
               pcurve_deviation(joined, TopoDS::Face(faces(2))));
  if (deviation > 1e-5) {
    return;
  }
  builder.UpdateEdge(joined, 1.1 * deviation);
  BRepTools_ReShape reshape;
  Handle(BRepTools_History) history = new BRepTools_History;
  reshape.Replace(kept, joined);
  reshape.Remove(gone);
  history->AddModified(kept, joined);
  history->AddModified(gone, joined);
  in = reshaped(in, reshape, history);
}

// `in` with new vertices at `crossings`; `face` becomes its image.
PickedPart with_cut_edges(const PickedPart &in,
                          const std::vector<Crossing> &crossings,
                          TopoDS_Face &face) {
  BRepTools_ReShape reshape;
  Handle(BRepTools_History) history = new BRepTools_History;
  for (const Crossing &crossing : crossings) {
    if (const auto wire = cut_edge(crossing.edge, crossing.at)) {
      reshape.Replace(crossing.edge, *wire);
      for (TopoDS_Iterator part(*wire); part.More(); part.Next()) {
        history->AddModified(crossing.edge, part.Value());
      }
    }
  }
  PickedPart out = reshaped(in, reshape, history);
  face = TopoDS::Face(reshape.Value(face));
  return out;
}

// The faces of `wall` as one face whose surface has its angle 0 at `angle` of
// the wall's surface. `seam` are the ends of the seam in v, if the wall closes
// around the axis at that angle; vertices of the border lie there.
TopoDS_Face one_face(const RoundWall &wall, double angle,
                     const std::optional<std::pair<double, double>> &seam) {
  const RoundSurface surface = wall.surface.turned(angle);
  BRep_Builder builder;
  TopoDS_Face face;
  builder.MakeFace(face, surface.geometry(), Precision::Confusion());
  std::optional<bool> reversed;
  TopTools_ListOfShape edges;
  for (const RoundWall::Border &b : wall.border) {
    // Both surfaces are the same up to signs and shifts of u and v, so the
    // curve in (u, v) moves without a change of shape.
    const RoundSurface own = *round_surface_of(b.face);
    const UvBox box = uv_box(b.face);
    const double u = 0.5 * (box.umin + box.umax);
    const double v = 0.5 * (box.vmin + box.vmax);
    const gp_Pnt2d at = surface.parameters(own.value(u, v));
    const double du = std::remainder(
        surface.parameters(own.value(u + 0.1, v)).X() - at.X(), 2.0 * M_PI);
    const double dv =
        surface.parameters(own.value(u, box.vmax)).Y() - at.Y();
    const bool away =
        (own.normal(u, v).Dot(surface.normal(at.X(), at.Y())) < 0.0) !=
        (b.face.Orientation() == TopAbs_REVERSED);
    if (reversed && *reversed != away) {
      throw std::runtime_error("the faces of a round wall look to both sides");
    }
    reversed = away;
    double first = 0.0, last = 0.0;
    const Handle(Geom2d_Curve) old =
        BRep_Tool::CurveOnSurface(b.edge, b.face, first, last);
    if (old.IsNull()) {
      throw std::runtime_error("an edge of a round wall has no curve on it");
    }
    Handle(Geom2d_Curve) curve = Handle(Geom2d_Curve)::DownCast(old->Copy());
    curve->Translate(gp_Vec2d(-u, -v));
    if (du < 0.0) {
      curve->Mirror(gp::OY2d());
    }
    if (dv < 0.0) {
      curve->Mirror(gp::OX2d());
    }
    curve->Translate(gp_Vec2d(at.X(), at.Y()));
    const double middle = curve->Value(0.5 * (first + last)).X();
    curve->Translate(
        gp_Vec2d(-2.0 * M_PI * std::floor(middle / (2.0 * M_PI)), 0.0));
    builder.UpdateEdge(b.edge, curve, face, BRep_Tool::Tolerance(b.edge));
    edges.Append(away ? b.edge.Reversed() : TopoDS_Shape(b.edge));
  }
  if (seam) {
    TopoDS_Vertex ends[2];
    for (const RoundWall::Border &b : wall.border) {
      for (TopExp_Explorer e(b.edge, TopAbs_VERTEX); e.More(); e.Next()) {
        const TopoDS_Vertex vertex = TopoDS::Vertex(e.Current());
        const gp_Pnt p = BRep_Tool::Pnt(vertex);
        if (p.Distance(surface.value(0.0, seam->first)) <= 1e-5) {
          ends[0] = vertex;
        }
        if (p.Distance(surface.value(0.0, seam->second)) <= 1e-5) {
          ends[1] = vertex;
        }
      }
    }
    if (ends[0].IsNull() || ends[1].IsNull() || ends[0].IsSame(ends[1])) {
      throw std::runtime_error("the seam of a round wall has no end vertices");
    }
    const gp_Pnt from = surface.value(0.0, seam->first);
    const double length = from.Distance(surface.value(0.0, seam->second));
    TopoDS_Edge line;
    builder.MakeEdge(line,
                     new Geom_Line(from, gp_Dir(gp_Vec(
                                             from, surface.value(0.0, seam->second)))),
                     Precision::Confusion());
    builder.Add(line, ends[0].Oriented(TopAbs_FORWARD));
    builder.Add(line, ends[1].Oriented(TopAbs_REVERSED));
    builder.Range(line, 0.0, length);
    // The wall is on the left of its border, so the seam runs up at 2 pi and
    // down at 0.
    builder.UpdateEdge(
        line, new Geom2d_Line(gp_Pnt2d(2.0 * M_PI, seam->first), gp_Dir2d(0, 1)),
        new Geom2d_Line(gp_Pnt2d(0.0, seam->first), gp_Dir2d(0, 1)), face,
        Precision::Confusion());
    builder.Continuity(line, face, face, GeomAbs_CN);
    edges.Append(line.Oriented(TopAbs_FORWARD));
    edges.Append(line.Oriented(TopAbs_REVERSED));
  }
  BOPAlgo_BuilderFace area;
  area.SetFace(face);
  area.SetShapes(edges);
  area.Perform();
  if (area.HasErrors() || area.Areas().Extent() != 1) {
    throw std::runtime_error("the border of a round wall bounds no single face");
  }
  const TopoDS_Face out = TopoDS::Face(area.Areas().First());
  return TopoDS::Face(*reversed ? out.Reversed() : TopoDS_Shape(out));
}

// `in` with the wall of `start` as one face, whose seam (if it closes around
// its axis) is clear of the wall's corners. False, with `in` unchanged, when
// the wall is so already or cannot be rebuilt.
bool rebuild_wall(PickedPart &in, const TopoDS_Face &start,
                  const RoundSurface &surface) {
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndAncestors(in.part.shape, TopAbs_EDGE, TopAbs_FACE,
                                faces_of_edge);
  const std::optional<RoundWall> found =
      round_wall(in.part.shape, start, surface, faces_of_edge);
  if (!found) {
    return false;
  }
  if (found->faces.size() == 1 && !found->seam) {
    return false;
  }
  const std::vector<SeamPlace> places =
      seam_places(*found, clear_ranges(*found, faces_of_edge), in.picked);
  if (found->faces.size() == 1 &&
      (places.empty() ||
       std::abs(std::remainder(*found->seam - places[0].range.middle,
                               2.0 * M_PI)) < 0.4 * places[0].range.width)) {
    return false;
  }
  for (const SeamPlace &place : places) {
    const double angle = place.range.middle;
    const std::vector<Crossing> &crossings = place.crossings;
    PickedPart out = in;
    RoundWall wall = *found;
    std::optional<std::pair<double, double>> seam;
    if (!crossings.empty()) {
      seam = {crossings[0].v, crossings[1].v};
      TopoDS_Face image = start;
      out = with_cut_edges(in, crossings, image);
      TopTools_IndexedDataMapOfShapeListOfShape cut_faces;
      TopExp::MapShapesAndAncestors(out.part.shape, TopAbs_EDGE, TopAbs_FACE,
                                    cut_faces);
      wall = round_wall(out.part.shape, image, surface, cut_faces).value();
    }
    const TopoDS_Face face = one_face(wall, angle, seam);
    BRepTools_ReShape reshape;
    std::vector<std::string> tags;
    for (std::size_t i = 0; i < wall.faces.size(); ++i) {
      if (const auto *own = out.part.tags.Seek(wall.faces[i])) {
        tags.insert(tags.end(), own->begin(), own->end());
      }
      if (i == 0) {
        reshape.Replace(wall.faces[i], face);
      } else {
        reshape.Remove(wall.faces[i]);
      }
    }
    Shape whole{reshape.Apply(out.part.shape), out.part.tags};
    add_tags(whole.tags, face, tags);
    out.part = std::move(whole);
    TopTools_IndexedMapOfShape vertices;
    for (const RoundWall::Border &b : wall.border) {
      TopExp::MapShapes(b.edge, TopAbs_VERTEX, vertices);
    }
    for (int i = 1; i <= vertices.Extent(); ++i) {
      join_edges_at(out, TopoDS::Vertex(vertices(i)));
    }
    in = std::move(out);
    return true;
  }
  return false;
}

// A copy of `s` for picked edges that run along a cylinder or cone wall (the
// corners of a pocket that a hub closes): every such wall at the ends of these
// edges is one face, with its seam away from its corners. A boolean leaves such
// a wall in pieces or with a seam between two corners, and OCCT cannot round
// the edges there. Points and curves keep their place. Nothing when no wall
// changes or the copy is not the same solid.
std::optional<PickedPart>
with_whole_walls(const Shape &s, const std::vector<TopoDS_Edge> &picked) {
  BRepBuilderAPI_Copy copy(s.shape, Standard_True, Standard_False);
  PickedPart out{Shape{copy.Shape(), TagMap()}, {}};
  for (TagMap::Iterator it(s.tags); it.More(); it.Next()) {
    out.part.tags.Bind(copy.ModifiedShape(it.Key()), it.Value());
  }
  for (const TopoDS_Edge &edge : picked) {
    out.picked.push_back(TopoDS::Edge(copy.ModifiedShape(edge)));
  }
  // Each wall is tried once per end of an edge; one that is whole costs little.
  std::vector<std::pair<gp_Pnt, RoundSurface>> done;
  bool changed = false;
  for (bool more = true; more;) {
    more = false;
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndAncestors(out.part.shape, TopAbs_EDGE, TopAbs_FACE,
                                  faces_of_edge);
    TopTools_IndexedMapOfShape ends;
    for (const TopoDS_Edge &edge : out.picked) {
      const TopTools_ListOfShape &faces = faces_of_edge.FindFromKey(edge);
      if (BRepAdaptor_Curve(edge).GetType() == GeomAbs_Line &&
          std::any_of(faces.begin(), faces.end(), [](const TopoDS_Shape &f) {
            return round_surface_of(TopoDS::Face(f)).has_value();
          })) {
        TopExp::MapShapes(edge, TopAbs_VERTEX, ends);
      }
    }
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_vertex;
    TopExp::MapShapesAndAncestors(out.part.shape, TopAbs_VERTEX, TopAbs_FACE,
                                  faces_of_vertex);
    for (int i = 1; i <= ends.Extent() && !more; ++i) {
      const gp_Pnt end = BRep_Tool::Pnt(TopoDS::Vertex(ends(i)));
      for (const TopoDS_Shape &f : faces_of_vertex.FindFromKey(ends(i))) {
        const TopoDS_Face face = TopoDS::Face(f);
        const std::optional<RoundSurface> surface = round_surface_of(face);
        if (!surface ||
            std::any_of(done.begin(), done.end(), [&](const auto &d) {
              return d.first.Distance(end) <= 1e-7 && lies_on(face, d.second);
            })) {
          continue;
        }
        done.push_back({end, *surface});
        try {
          changed = rebuild_wall(out, face, *surface) || changed;
        } catch (...) {
          // This wall stays as it is.
        }
        more = true;
        break;
      }
    }
  }
  if (!changed || !shape_valid(out.part)) {
    return std::nullopt;
  }
  const double volume = precise_volume_default(s.shape);
  if (std::abs(precise_volume_default(out.part.shape) - volume) >
      1e-7 * std::max(1.0, std::abs(volume))) {
    return std::nullopt;
  }
  return out;
}

} // namespace

double shape_max_tolerance(const Shape &s) {
  return guarded([&] { return max_tolerance(s.shape); });
}

// OCCT's fillet and chamfer code keeps state between calls that is not
// thread-local: two at once in one process can give different results on a
// close case. One at a time keeps the result the same as in a single thread.
// Fillet, chamfer and shell (whose fallbacks build fillets) take this lock.
static std::mutex edge_feature_mutex;

// The test hook testing::hold_shell_fillet: 1 armed, 2 a shell fallback waits
// before its first fillet, 3 released; 0 none.
static std::atomic<int> shell_fillet_hold{0};

// Where a shell fallback builds its first fillet: waits while the test hook
// holds it.
static void shell_fillet_checkpoint() {
  int armed = 1;
  if (!shell_fillet_hold.compare_exchange_strong(armed, 2)) {
    return;
  }
  while (shell_fillet_hold.load() == 2) {
    std::this_thread::yield();
  }
  shell_fillet_hold.store(0);
}

std::unique_ptr<Shape> fillet_relieved(const Shape &s,
                                       rust::Slice<const std::size_t> edges,
                                       double radius,
                                       rust::Slice<const std::size_t> relieved,
                                       double relief, rust::Str tag,
                                       rust::Vec<double> &corner,
                                       rust::Vec<std::size_t> &meeting) {
  const std::lock_guard<std::mutex> lock(edge_feature_mutex);
  const auto build = [&]() -> std::unique_ptr<Shape> {
    const std::vector<TopoDS_Edge> all = listed_edges(s.shape);
    std::vector<TopoDS_Edge> picked;
    // Read before the build, which can raise the tolerances of `s`.
    const double limit = std::max(1e-3, max_tolerance(s.shape));
    BRepFilletAPI_MakeFillet mk(s.shape);
    for (std::size_t index : edges) {
      if (index >= all.size()) {
        throw std::runtime_error("edge index out of range");
      }
      picked.push_back(all[index]);
      mk.Add(radius, picked.back());
    }
    // The edges of the rounds (the picked ones and their tangent
    // continuations) with their vertices.
    struct Along {
      std::size_t index;
      int contour;
      int place; // in the contour, from 1
      TopTools_IndexedMapOfShape vertices;
    };
    std::vector<Along> along;
    for (int c = 1; c <= mk.NbContours(); ++c) {
      for (int e = 1; e <= mk.NbEdges(c); ++e) {
        const TopoDS_Edge edge = mk.Edge(c, e);
        for (std::size_t i = 0; i < all.size(); ++i) {
          if (all[i].IsSame(edge)) {
            along.push_back({i, c, e, {}});
            TopExp::MapShapes(edge, TopAbs_VERTEX, along.back().vertices);
          }
        }
      }
    }
    // OCCT keeps one radius per joint of a contour, the last one set. The
    // relieved edges come first, so a joint with another edge gets `radius`:
    // the relieved edge changes from `relief` to `radius` along its length, and
    // the other edge keeps `radius` everywhere.
    for (const bool less : {true, false}) {
      for (const Along &edge : along) {
        const bool listed = std::find(relieved.begin(), relieved.end(),
                                      edge.index) != relieved.end();
        if (listed == less) {
          mk.SetRadius(less ? relief : radius, edge.contour, edge.place);
        }
      }
    }
    const auto blocked_at = [&](const TopoDS_Vertex &vertex) {
      const gp_Pnt at = BRep_Tool::Pnt(vertex);
      for (int axis = 1; axis <= 3; ++axis) {
        corner.push_back(at.Coord(axis));
      }
      for (const Along &edge : along) {
        if (edge.vertices.Contains(vertex)) {
          meeting.push_back(edge.index);
        }
      }
      return nullptr;
    };
    mk.Build();
    if (!mk.IsDone()) {
      if (mk.NbFaultyVertices() == 0) {
        throw std::runtime_error("BRepFilletAPI_MakeFillet did not finish");
      }
      return blocked_at(mk.FaultyVertex(1));
    }
    std::unique_ptr<Shape> out = tagged_edge_feature(mk, s, picked, tag);
    const double worst = max_tolerance(out->shape);
    // OCCT can also close a corner badly instead of reporting it: the vertices
    // of the rounds there are then loose by a part of the radius.
    if (worst > limit && worst <= radius / 4.0) {
      TopoDS_Vertex loosest;
      for (TopExp_Explorer v(out->shape, TopAbs_VERTEX); v.More(); v.Next()) {
        const TopoDS_Vertex &vertex = TopoDS::Vertex(v.Current());
        if (loosest.IsNull() ||
            BRep_Tool::Tolerance(vertex) > BRep_Tool::Tolerance(loosest)) {
          loosest = vertex;
        }
      }
      TopoDS_Vertex nearest;
      double distance = std::numeric_limits<double>::infinity();
      for (const Along &edge : along) {
        for (int i = 1; i <= edge.vertices.Extent(); ++i) {
          const TopoDS_Vertex &vertex = TopoDS::Vertex(edge.vertices(i));
          const auto meets = std::count_if(
              along.begin(), along.end(),
              [&](const Along &e) { return e.vertices.Contains(vertex); });
          const double d = BRep_Tool::Pnt(vertex).Distance(BRep_Tool::Pnt(loosest));
          if (meets >= 3 && d < distance) {
            distance = d;
            nearest = vertex;
          }
        }
      }
      if (!nearest.IsNull()) {
        return blocked_at(nearest);
      }
    }
    if (worst > limit) {
      std::ostringstream message;
      message << "the result has a tolerance of " << worst << ", above " << limit;
      throw std::runtime_error(message.str());
    }
    if (!shape_valid(*out)) {
      throw std::runtime_error("the result fails BRepCheck_Analyzer");
    }
    return checked_faces(std::move(out), s.shape, std::string(tag));
  };
  return keeping_input(s, [&] { return guarded_op("fillet", build); });
}

namespace {

// Fillet or chamfer of the edges `picked` of `s`, with the fallbacks that work
// on the faces of `s` as they are. The caller checks the validity of the result.
std::unique_ptr<Shape> edge_feature_on(const Shape &s,
                                       const std::vector<TopoDS_Edge> &picked,
                                       double size, bool chamfer, rust::Str tag) {
    const auto meshable = [&](std::unique_ptr<Shape> result) {
      return checked_faces(std::move(result), s.shape, std::string(tag));
    };
    if (chamfer) {
      BRepFilletAPI_MakeChamfer mk(s.shape);
      for (const TopoDS_Edge &edge : picked) {
        mk.Add(size, edge);
      }
      std::unique_ptr<Shape> cut =
          finish_edge_feature(mk, s, picked, tag, "BRepFilletAPI_MakeChamfer");
      // The caller reports an invalid result.
      return shape_valid(*cut) ? meshable(std::move(cut)) : std::move(cut);
    }
    std::unique_ptr<Shape> out;
    std::exception_ptr failure;
    try {
      BRepFilletAPI_MakeFillet mk(s.shape);
      for (const TopoDS_Edge &edge : picked) {
        mk.Add(size, edge);
      }
      out = finish_fillet(mk, s, picked, tag);
    } catch (...) {
      failure = std::current_exception();
    }
    // A fillet that blends faces meeting at a small angle can come back with
    // edges whose tolerance is as large as the round: BRepCheck_Analyzer accepts
    // it, but its faces do not close up (wrong volume, broken booleans later).
    // Good fillets stay below 5% of the radius. A loose edge whose only fault
    // is a wrong pcurve is repaired first.
    double out_tolerance = out ? face_gap(out->shape) : 0.0;
    // A repair that throws keeps the result loose, so the fallbacks below run.
    try {
      if (out_tolerance > size / 4.0 &&
          repair_loose_pcurves(out->shape, s.shape, size / 4.0)) {
        out_tolerance = face_gap(out->shape);
      }
    } catch (...) {
    }
    // The repair changes edges of `out` in place: no earlier verdict holds.
    if (out) {
      out->checked.Nullify();
    }
    const bool loose = out_tolerance > size / 4.0;
    if (out && !loose && shape_valid(*out)) {
      return meshable(std::move(out));
    }
    // A failure of the fallback keeps the fillet's own error.
    std::unique_ptr<Shape> corner;
    try {
      corner = corner_fillet(s, picked, size, tag);
    } catch (...) {
    }
    if (corner) {
      return meshable(std::move(corner));
    }
    std::unique_ptr<Shape> walled;
    try {
      walled = wall_fillet(s, picked, size, tag);
    } catch (...) {
    }
    if (walled) {
      return meshable(std::move(walled));
    }
    std::unique_ptr<Shape> junction;
    try {
      junction = junction_fillet(s, picked, size, tag);
    } catch (...) {
    }
    if (junction) {
      return meshable(std::move(junction));
    }
    if (failure) {
      std::rethrow_exception(failure);
    }
    if (loose) {
      std::ostringstream message;
      message << "BRepFilletAPI_MakeFillet returned a broken solid: the faces of the "
                 "result fail to close up by up to "
              << out_tolerance << " (an edge off its faces, or edge ends apart at a "
                 "vertex), more than a quarter of the radius " << size;
      throw std::runtime_error(message.str());
    }
    return out;
}

} // namespace

// Defined with the other self-intersection checks below.
static bool reject_self_intersection(const TopoDS_Shape &s,
                                     const std::string &what,
                                     const std::string &cause, double seconds);
// CPU-time budget of the self-intersection check of a retried fillet.
constexpr double RETRY_CHECK_S = 1.0;

namespace {

// `feature` of `part`, or nothing when a face of `part` is missing in the
// result: a round that covers the foot of a small pin removes the pin, and the
// analyzer accepts that solid. Each face carries a mark among its tags through
// the feature.
std::unique_ptr<Shape>
all_faces_kept(const Shape &part,
               const std::function<std::unique_ptr<Shape>(const Shape &)> &feature) {
  // No tag of a model starts with this character.
  constexpr char MARK = '\x01';
  Shape marked{part.shape, part.tags};
  TopTools_IndexedMapOfShape faces;
  TopExp::MapShapes(part.shape, TopAbs_FACE, faces);
  for (int i = 1; i <= faces.Extent(); ++i) {
    add_tags(marked.tags, faces(i), {MARK + std::to_string(i)});
  }
  std::unique_ptr<Shape> out = feature(marked);
  if (!out) {
    return out;
  }
  std::set<std::string> found;
  TagMap tags;
  for (TagMap::Iterator it(out->tags); it.More(); it.Next()) {
    std::vector<std::string> own;
    for (const std::string &tag : it.Value()) {
      if (tag.empty() || tag.front() != MARK) {
        own.push_back(tag);
      } else if (it.Key().ShapeType() == TopAbs_FACE) {
        found.insert(tag);
      }
    }
    if (!own.empty()) {
      tags.Bind(it.Key(), own);
    }
  }
  if (found.size() != static_cast<std::size_t>(faces.Extent())) {
    return nullptr;
  }
  out->tags = tags;
  return out;
}

} // namespace

std::unique_ptr<Shape> edge_feature(const Shape &input,
                                    rust::Slice<const std::size_t> edges,
                                    double size, bool chamfer, rust::Str tag) {
  const std::lock_guard<std::mutex> lock(edge_feature_mutex);
  const auto build = [&]() -> std::unique_ptr<Shape> {
    const std::vector<TopoDS_Edge> all = listed_edges(input.shape);
    for (std::size_t index : edges) {
      if (index >= all.size()) {
        throw std::runtime_error("edge index out of range");
      }
    }
    // OCCT's fillet and chamfer change the edges and vertices of their input
    // (tolerances, curve representations), whether they work or not, and a
    // later call on the same input then gives another result (a trial of a
    // diagnosis changes the next one). They run on a private copy of its
    // topology, with the tags of the input. The copy shares the curves and
    // surfaces: faces that lay on one surface still do.
    BRepBuilderAPI_Copy copy(input.shape, Standard_False, Standard_False);
    Shape s{copy.Shape(), TagMap()};
    for (TagMap::Iterator it(input.tags); it.More(); it.Next()) {
      s.tags.Bind(copy.ModifiedShape(it.Key()), it.Value());
    }
    std::vector<TopoDS_Edge> picked;
    for (std::size_t index : edges) {
      picked.push_back(TopoDS::Edge(copy.ModifiedShape(all[index])));
    }
    const Tolerances tolerances(s.shape);
    std::unique_ptr<Shape> out;
    std::exception_ptr failure;
    try {
      OCC_CATCH_SIGNALS
      out = edge_feature_on(s, picked, size, chamfer, tag);
    } catch (...) {
      failure = std::current_exception();
    }
    if (out && shape_valid(*out)) {
      return out;
    }
    // A failure on the copy keeps the error of the part as it came.
    try {
      OCC_CATCH_SIGNALS
      if (with_whole_walls(s, picked)) {
        // The copy that counts comes from the part with its own tolerances.
        tolerances.restore();
        std::optional<PickedPart> whole = with_whole_walls(s, picked);
        if (whole) {
          std::unique_ptr<Shape> retried =
              all_faces_kept(whole->part, [&](const Shape &part) {
                return edge_feature_on(part, whole->picked, size, chamfer, tag);
              });
          if (retried && shape_valid(*retried)) {
            // A round can run into a face that is not next to its edge; the
            // analyzer accepts that solid.
            retried->self_check_skipped = reject_self_intersection(
                retried->shape, "result", "a round meets another face.",
                RETRY_CHECK_S);
            return retried;
          }
        }
      }
    } catch (...) {
    }
    if (failure) {
      std::rethrow_exception(failure);
    }
    return out;
  };
  return guarded_op(chamfer ? "chamfer" : "fillet", build);
}

namespace {

gp_Ax3 axes_of(const RawPlane &p) {
  return gp_Ax3(gp_Pnt(p.origin[0], p.origin[1], p.origin[2]),
                gp_Dir(p.normal[0], p.normal[1], p.normal[2]),
                gp_Dir(p.x_dir[0], p.x_dir[1], p.x_dir[2]));
}

gp_Pnt point_on(const gp_Ax3 &ax, const std::array<double, 2> &uv) {
  return ElSLib::PlaneValue(uv[0], uv[1], ax);
}

// Unit 3D direction of the plane direction (u, v).
gp_Vec direction_on(const gp_Ax3 &ax, double u, double v) {
  gp_Vec d = gp_Vec(ax.XDirection()) * u + gp_Vec(ax.YDirection()) * v;
  if (d.Magnitude() <= 1e-12) {
    throw UserError("a spline tangent has zero length, so it has no direction.");
  }
  return d.Normalized();
}

// Interpolating B-spline from `from_uv` through the inner points of `seg` to
// `seg.to`, like build123d Edge.make_spline (tolerance 1e-6, tangents
// normalized and scaled to the curve).
Handle(Geom_BSplineCurve) spline_of(const gp_Ax3 &ax,
                                    const std::array<double, 2> &from_uv,
                                    const RawSegment &seg) {
  const std::size_t inner = seg.through.size() / 2;
  const int n = static_cast<int>(inner) + 2;
  Handle(TColgp_HArray1OfPnt) pts = new TColgp_HArray1OfPnt(1, n);
  pts->SetValue(1, point_on(ax, from_uv));
  for (std::size_t i = 0; i < inner; ++i) {
    pts->SetValue(static_cast<int>(i) + 2,
                  point_on(ax, {seg.through[2 * i], seg.through[2 * i + 1]}));
  }
  pts->SetValue(n, point_on(ax, seg.to));
  GeomAPI_Interpolate interp(pts, Standard_False, 1e-6);
  if (seg.has_tangents) {
    const gp_Vec t0 = direction_on(ax, seg.tangents[0], seg.tangents[1]);
    const gp_Vec t1 = direction_on(ax, seg.tangents[2], seg.tangents[3]);
    if (n == 2) {
      TColgp_Array1OfVec tangents(1, 2);
      tangents.SetValue(1, t0);
      tangents.SetValue(2, t1);
      Handle(TColStd_HArray1OfBoolean) flags = new TColStd_HArray1OfBoolean(1, 2);
      flags->Init(Standard_True);
      interp.Load(tangents, flags, Standard_True);
    } else {
      interp.Load(t0, t1, Standard_True);
    }
  }
  interp.Perform();
  if (!interp.IsDone()) {
    throw UserError("the spline could not be interpolated through its points; "
                    "check that no two neighbouring points are equal.");
  }
  return interp.Curve();
}

double face_area(const TopoDS_Face &face) {
  GProp_GProps props;
  BRepGProp::SurfaceProperties(face, props);
  return props.Mass();
}

// Face on `ax` bounded by `wire`, oriented so that its area is positive.
// Rejects self-intersecting wires and zero area.
std::unique_ptr<Shape> face_of(const gp_Ax3 &ax, const TopoDS_Wire &wire) {
  const gp_Pln pln(ax);
  TopoDS_Face face = BRepBuilderAPI_MakeFace(pln, wire, Standard_True).Face();
  TopoDS_Edge e1, e2;
  BRepCheck_Wire check(wire);
  if (check.SelfIntersect(face, e1, e2) != BRepCheck_NoError) {
    throw UserError(
        "the profile path crosses itself (self-intersecting), so it bounds no "
        "single region. Reorder the points so that the sides do not cross.");
  }
  double area = face_area(face);
  if (area < 0) {
    face = BRepBuilderAPI_MakeFace(pln, TopoDS::Wire(wire.Reversed()),
                                   Standard_True)
               .Face();
    area = face_area(face);
  }
  if (std::abs(area) <= 1e-9) {
    throw UserError("the profile has zero area. Give points that enclose a "
                    "region, not points on one line.");
  }
  return std::make_unique<Shape>(Shape{face, TagMap()});
}

// Wire on `ax` from `start` through `segments` (plane coordinates). `closed`:
// the last segment ends on the first vertex.
TopoDS_Wire path_wire(const gp_Ax3 &ax, std::array<double, 2> start,
                      rust::Slice<const RawSegment> segments, bool closed) {
    const TopoDS_Vertex first = BRepBuilderAPI_MakeVertex(point_on(ax, start));
    TopoDS_Vertex from = first;
    std::array<double, 2> from_uv = start;
    BRepBuilderAPI_MakeWire wire;
    for (std::size_t i = 0; i < segments.size(); ++i) {
      const RawSegment &seg = segments[i];
      const bool last = closed && i + 1 == segments.size();
      const TopoDS_Vertex to =
          last ? first : BRepBuilderAPI_MakeVertex(point_on(ax, seg.to)).Vertex();
      TopoDS_Edge edge;
      if (seg.kind == 2) {
        edge = BRepBuilderAPI_MakeEdge(spline_of(ax, from_uv, seg), from, to).Edge();
      } else if (seg.kind == 1) {
        GC_MakeArcOfCircle arc(point_on(ax, from_uv),
                               point_on(ax, {seg.through[0], seg.through[1]}),
                               point_on(ax, seg.to));
        if (!arc.IsDone()) {
          throw UserError("an arc of the profile could not be built from its "
                          "three points; they must not lie on a line.");
        }
        edge = BRepBuilderAPI_MakeEdge(arc.Value(), from, to).Edge();
      } else {
        edge = BRepBuilderAPI_MakeEdge(from, to).Edge();
      }
      wire.Add(edge);
      if (!wire.IsDone()) {
        throw UserError("the profile pieces do not connect into one path.");
      }
      from = to;
      from_uv = seg.to;
    }
    return wire.Wire();
}

TopoDS_Wire moved_wire(const TopoDS_Wire &w, const gp_Vec &v) {
  gp_Trsf t;
  t.SetTranslation(v);
  return TopoDS::Wire(BRepBuilderAPI_Transform(w, t, Standard_True).Shape());
}

} // namespace

std::unique_ptr<Shape> make_profile(const RawPlane &plane,
                                    std::array<double, 2> start,
                                    rust::Slice<const RawSegment> segments) {
  return guarded([&] {
    const gp_Ax3 ax = axes_of(plane);
    return face_of(ax, path_wire(ax, start, segments, true));
  });
}

rust::Vec<double> spline_end_direction(std::array<double, 2> start,
                                       const RawSegment &seg) {
  return guarded([&] {
    const gp_Ax3 ax;
    const Handle(Geom_BSplineCurve) c = spline_of(ax, start, seg);
    gp_Pnt p;
    gp_Vec d;
    c->D1(c->LastParameter(), p, d);
    if (d.Magnitude() <= 1e-12) {
      throw UserError("the spline has no direction at its end.");
    }
    d.Normalize();
    rust::Vec<double> out;
    out.push_back(d.X());
    out.push_back(d.Y());
    return out;
  });
}

rust::Vec<double> spline_samples(std::array<double, 2> start,
                                 const RawSegment &seg, std::uint32_t n) {
  return guarded([&] {
    const gp_Ax3 ax;
    const Handle(Geom_BSplineCurve) c = spline_of(ax, start, seg);
    const double t0 = c->FirstParameter();
    const double t1 = c->LastParameter();
    rust::Vec<double> out;
    for (std::uint32_t i = 1; i < n; ++i) {
      const gp_Pnt p = c->Value(t0 + (t1 - t0) * i / n);
      out.push_back(p.X());
      out.push_back(p.Y());
    }
    return out;
  });
}

std::unique_ptr<Shape> rib_body(const RawPlane &plane,
                                std::array<double, 2> start,
                                rust::Slice<const RawSegment> segments,
                                std::array<double, 2> dir, double depth,
                                double thickness, double tan_draft) {
  return guarded_op("rib", [&] {
    const gp_Ax3 ax = axes_of(plane);
    const gp_Vec n(ax.Direction());
    const gp_Vec m = direction_on(ax, dir[0], dir[1]) * depth;
    const double h = thickness / 2.0;
    const double big_h = h + depth * tan_draft;
    const TopoDS_Wire path = path_wire(ax, start, segments, false);
    const TopoDS_Wire lo = moved_wire(path, -h * n);
    if (tan_draft <= 0.0) {
      // Region between the path and its copy moved by `m`, extruded across.
      const TopoDS_Wire far = moved_wire(lo, m);
      BRepBuilderAPI_MakeWire region;
      region.Add(lo);
      TopoDS_Vertex a, b, fa, fb;
      TopExp::Vertices(lo, a, b);
      TopExp::Vertices(far, fa, fb);
      region.Add(BRepBuilderAPI_MakeEdge(b, fb).Edge());
      std::vector<TopoDS_Edge> back;
      for (BRepTools_WireExplorer ex(far); ex.More(); ex.Next()) {
        back.push_back(ex.Current());
      }
      for (auto e = back.rbegin(); e != back.rend(); ++e) {
        region.Add(TopoDS::Edge(e->Reversed()));
      }
      region.Add(BRepBuilderAPI_MakeEdge(fa, a).Edge());
      if (!region.IsDone()) {
        throw UserError("the rib region does not close; check the path.");
      }
      gp_Ax3 lo_ax = ax;
      lo_ax.Translate(-h * n);
      const std::unique_ptr<Shape> face = face_of(lo_ax, region.Wire());
      BRepPrimAPI_MakePrism prism(face->shape, thickness * n);
      return build(prism, "BRepPrimAPI_MakePrism");
    }
    const TopoDS_Wire hi = moved_wire(path, h * n);
    const gp_Vec rise = (big_h - h) * n;
    BRepBuilderAPI_Sewing sew(1e-6);
    sew.Add(BRepPrimAPI_MakePrism(lo, 2.0 * h * n).Shape());
    sew.Add(BRepPrimAPI_MakePrism(hi, m + rise).Shape());
    sew.Add(BRepPrimAPI_MakePrism(lo, m - rise).Shape());
    sew.Add(BRepPrimAPI_MakePrism(moved_wire(path, m - big_h * n),
                                  2.0 * big_h * n)
                .Shape());
    TopoDS_Vertex a, b;
    TopExp::Vertices(path, a, b);
    for (const TopoDS_Vertex &v : {a, b}) {
      const gp_Pnt p = BRep_Tool::Pnt(v);
      BRepBuilderAPI_MakePolygon poly(
          p.Translated(-h * n), p.Translated(h * n),
          p.Translated(m + big_h * n), p.Translated(m - big_h * n), Standard_True);
      sew.Add(BRepBuilderAPI_MakeFace(poly.Wire(), Standard_True).Face());
    }
    sew.Perform();
    TopoDS_Shell shell;
    int shells = 0;
    for (TopExp_Explorer ex(sew.SewedShape(), TopAbs_SHELL); ex.More(); ex.Next()) {
      shell = TopoDS::Shell(ex.Current());
      ++shells;
    }
    if (shells != 1 || !BRep_Tool::IsClosed(shell)) {
      throw UserError("the drafted rib body does not close into one solid; "
                      "check that the path does not turn back on itself.");
    }
    TopoDS_Solid solid = BRepBuilderAPI_MakeSolid(shell).Solid();
    BRepLib::OrientClosedSolid(solid);
    return std::make_unique<Shape>(Shape{solid, TagMap()});
  });
}

std::unique_ptr<Shape> solid_at(const Shape &s, std::size_t index) {
  return guarded([&] {
    std::size_t i = 0;
    for (TopExp_Explorer ex(s.shape, TopAbs_SOLID); ex.More(); ex.Next(), ++i) {
      if (i == index) {
        return std::make_unique<Shape>(Shape{ex.Current(), TagMap()});
      }
    }
    throw UserError("solid index out of range.");
  });
}

std::unique_ptr<Shape> make_circle_profile(const RawPlane &plane,
                                           std::array<double, 2> center,
                                           double radius) {
  return guarded([&] {
    const gp_Ax3 ax = axes_of(plane);
    const gp_Ax2 circle_ax(point_on(ax, center), ax.Direction(),
                           ax.XDirection());
    const TopoDS_Edge edge =
        BRepBuilderAPI_MakeEdge(gp_Circ(circle_ax, radius)).Edge();
    return face_of(ax, BRepBuilderAPI_MakeWire(edge).Wire());
  });
}

std::unique_ptr<Shape> make_ellipse_profile(const RawPlane &plane,
                                            std::array<double, 2> center,
                                            double rx, double ry,
                                            double angle_deg) {
  return guarded([&] {
    const gp_Ax3 ax = axes_of(plane);
    // gp_Elips puts the major radius on its x direction: turn it 90° further
    // when the semi-axis across (`ry`) is the longer one.
    const double turn = (angle_deg + (ry > rx ? 90.0 : 0.0)) * M_PI / 180.0;
    const gp_Dir major_dir(ax.XDirection().XYZ() * std::cos(turn) +
                           ax.YDirection().XYZ() * std::sin(turn));
    const gp_Ax2 ellipse_ax(point_on(ax, center), ax.Direction(), major_dir);
    const double major = std::max(rx, ry);
    const double minor = std::min(rx, ry);
    const TopoDS_Edge edge =
        major == minor
            ? BRepBuilderAPI_MakeEdge(gp_Circ(ellipse_ax, major)).Edge()
            : BRepBuilderAPI_MakeEdge(gp_Elips(ellipse_ax, major, minor))
                  .Edge();
    return face_of(ax, BRepBuilderAPI_MakeWire(edge).Wire());
  });
}

namespace {
const char *surface_name(GeomAbs_SurfaceType t);
} // namespace

std::unique_ptr<Shape> face_profile(const Shape &s, std::size_t index) {
  return guarded([&] {
    TopTools_IndexedMapOfShape all;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all);
    if (index >= static_cast<std::size_t>(all.Extent())) {
      throw std::runtime_error("face index out of range");
    }
    const TopoDS_Face &face = TopoDS::Face(all(static_cast<int>(index) + 1));
    BRepAdaptor_Surface surf(face);
    if (surf.GetType() != GeomAbs_Plane) {
      throw UserError(std::string("the face is a ") +
                      surface_name(surf.GetType()) +
                      " face, not planar; a profile must be a planar face.");
    }
    // The copy keeps the orientation the face has in the solid, so its normal
    // is the outward normal of the solid.
    BRepBuilderAPI_Copy copy(face);
    return std::make_unique<Shape>(Shape{copy.Shape(), TagMap()});
  });
}

namespace {

// Seconds this thread's self-intersection checks sleep at their first progress
// poll (test hook `set_self_check_stall`); 0: none.
thread_local double self_check_stall = 0.0;
// Seconds of CPU time this thread's self-intersection checks spin at their
// first progress poll (test hook `set_self_check_burn`); 0: none.
thread_local double self_check_burn = 0.0;

// CPU time in seconds used by this thread.
double thread_cpu_seconds() {
  struct timespec t {};
  clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t);
  return static_cast<double>(t.tv_sec) + static_cast<double>(t.tv_nsec) * 1e-9;
}

// Stops a progress-aware OCCT algorithm once it has used `seconds` of CPU time
// on this thread. CPU time, not wall time: a thread that waits for a CPU on a
// loaded machine uses none, so the outcome does not depend on the load.
class TimeBudget : public Message_ProgressIndicator {
public:
  explicit TimeBudget(double seconds) : end_(thread_cpu_seconds() + seconds) {}
  Standard_Boolean UserBreak() override {
    if (!stalled_ && self_check_stall > 0) {
      stalled_ = true;
      std::this_thread::sleep_for(
          std::chrono::duration<double>(self_check_stall));
    }
    if (!burned_ && self_check_burn > 0) {
      burned_ = true;
      const double until = thread_cpu_seconds() + self_check_burn;
      volatile unsigned long n = 0;
      while (thread_cpu_seconds() < until) {
        n = n + 1;
      }
    }
    if (thread_cpu_seconds() >= end_) {
      spent_ = true;
    }
    return spent_;
  }
  void Show(const Message_ProgressScope &, const Standard_Boolean) override {}
  bool spent() const { return spent_; }

private:
  double end_;
  bool spent_ = false;
  bool stalled_ = false;
  bool burned_ = false;
};

// True when `a` and `b` share a vertex and touch only at shared vertices: a
// blend edge that ends tangent to a face at their common corner. The
// self-interference check reports such pairs, but the solid is sound there.
bool touch_only_at_shared_vertices(const TopoDS_Shape &a,
                                   const TopoDS_Shape &b) {
  TopTools_IndexedMapOfShape va;
  TopTools_IndexedMapOfShape vb;
  TopExp::MapShapes(a, TopAbs_VERTEX, va);
  TopExp::MapShapes(b, TopAbs_VERTEX, vb);
  std::vector<std::pair<gp_Pnt, double>> shared;
  for (int i = 1; i <= va.Extent(); ++i) {
    if (vb.Contains(va(i))) {
      const TopoDS_Vertex &v = TopoDS::Vertex(va(i));
      shared.emplace_back(BRep_Tool::Pnt(v),
                          BRep_Tool::Tolerance(v) + Precision::Confusion());
    }
  }
  if (shared.empty()) {
    return false;
  }
  BRepExtrema_DistShapeShape dist(a, b);
  if (!dist.IsDone()) {
    return false;
  }
  for (int k = 1; k <= dist.NbSolution(); ++k) {
    const gp_Pnt p = dist.PointOnShape1(k);
    const bool at_shared =
        std::any_of(shared.begin(), shared.end(),
                    [&](const auto &v) { return p.Distance(v.first) <= v.second; });
    if (!at_shared) {
      return false;
    }
  }
  return true;
}

} // namespace

// Budget of this thread's self-intersection checks set by the test hook
// `set_self_check_budget`; negative: each op's own budget.
static thread_local double self_check_budget_override = -1.0;

void set_self_check_budget(double seconds) {
  self_check_budget_override = seconds;
}

void set_self_check_stall(double seconds) { self_check_stall = seconds; }

void set_self_check_burn(double seconds) { self_check_burn = seconds; }

bool shape_self_check_skipped(const Shape &s) { return s.self_check_skipped; }

// Throws a UserError "the <what> intersects itself: <cause>" when faces or
// edges of `s` cross or touch each other away from their shared boundaries.
// BRepCheck_Analyzer does not see this on solids; BOPAlgo_ArgumentAnalyzer
// does. The check stops after `seconds` of CPU time on this thread (wall time
// would depend on the machine's load); an unfinished check rejects nothing
// and returns true (skipped).
static bool reject_self_intersection(const TopoDS_Shape &s,
                                     const std::string &what,
                                     const std::string &cause,
                                     double seconds) {
  if (self_check_budget_override >= 0) {
    seconds = self_check_budget_override;
  } else if (limits_lifted()) {
    seconds = LIFTED_S;
  }
  BOPAlgo_ArgumentAnalyzer check;
  check.SetShape1(s);
  check.SelfInterMode() = Standard_True;
  check.SetRunParallel(Standard_False);
  Handle(TimeBudget) budget = new TimeBudget(seconds);
  check.Perform(budget->Start());
  if (budget->spent()) {
    return true;
  }
  for (const BOPAlgo_CheckResult &r : check.GetCheckResult()) {
    if (r.GetCheckStatus() != BOPAlgo_SelfIntersect) {
      continue;
    }
    const TopTools_ListOfShape &pair = r.GetFaultyShapes1();
    if (pair.Extent() == 2 &&
        touch_only_at_shared_vertices(pair.First(), pair.Last())) {
      continue;
    }
    throw UserError("the " + what + " intersects itself: " + cause);
  }
  return false;
}

// CPU-time budgets of the self-intersection check. Sweep and loft results are
// where it finds faults; shell and offset results are checked more briefly,
// since a large shell takes seconds to check.
constexpr double SWEEP_LOFT_CHECK_S = 4.0;
constexpr double SHELL_OFFSET_CHECK_S = 0.5;

std::unique_ptr<Shape> offset_profile(const Shape &profile, double distance,
                                      bool round) {
  return guarded_op("offset2d", [&]() -> std::unique_ptr<Shape> {
    if (profile.shape.IsNull() || profile.shape.ShapeType() != TopAbs_FACE) {
      throw UserError("the shape is not a profile (a planar face).");
    }
    const TopoDS_Face &face = TopoDS::Face(profile.shape);
    BRepAdaptor_Surface surf(face);
    if (surf.GetType() != GeomAbs_Plane) {
      throw UserError("the profile is not planar.");
    }
    const gp_Pln pln = surf.Plane();
    std::ostringstream by;
    by << "the offset by " << distance;
    const std::string vanish =
        by.str() +
        " leaves no area: the profile is too narrow for this inward offset. "
        "Use a smaller inward distance (less than half the narrowest width).";
    const GeomAbs_JoinType join = round ? GeomAbs_Arc : GeomAbs_Intersection;
    // Face on `pln` bounded by `wire`, with positive area.
    auto region_of = [&](const TopoDS_Wire &wire) {
      TopoDS_Face region =
          BRepBuilderAPI_MakeFace(pln, wire, Standard_True).Face();
      if (face_area(region) < 0) {
        region = BRepBuilderAPI_MakeFace(pln, TopoDS::Wire(wire.Reversed()),
                                         Standard_True)
                     .Face();
      }
      return region;
    };
    // Smallest bounding-box width of a region in plane coordinates. An inward
    // offset of at least half of it leaves nothing (the inscribed circle fits
    // in the box).
    gp_Trsf to_plane;
    to_plane.SetTransformation(pln.Position());
    auto min_width = [&](const TopoDS_Face &region) {
      const TopoDS_Shape local =
          BRepBuilderAPI_Transform(region, to_plane, Standard_True).Shape();
      Bnd_Box box;
      BRepBndLib::AddOptimal(local, box, Standard_False, Standard_False);
      double x0, y0, z0, x1, y1, z1;
      box.Get(x0, y0, z0, x1, y1, z1);
      return std::min(x1 - x0, y1 - y0);
    };
    // Regions bounded by the offset of the one-wire `region` by `d`; empty when
    // nothing remains. OCCT is never given an offset that closes a wire.
    auto offset_regions = [&](const TopoDS_Face &region, double d) {
      std::vector<TopoDS_Face> out;
      if (d < 0 && -2 * d >= min_width(region) - 1e-9) {
        return out;
      }
      TopoDS_Shape wires;
      try {
        BRepOffsetAPI_MakeOffset mk(region, join);
        mk.Perform(d);
        if (!mk.IsDone()) {
          return out;
        }
        wires = mk.Shape();
      } catch (const Standard_Failure &) {
        return out;
      }
      for (TopExp_Explorer ex(wires, TopAbs_WIRE); ex.More(); ex.Next()) {
        const TopoDS_Wire wire = TopoDS::Wire(ex.Current());
        if (!BRep_Tool::IsClosed(wire)) {
          continue;
        }
        const TopoDS_Face piece = region_of(wire);
        if (std::abs(face_area(piece)) > 1e-9) {
          out.push_back(piece);
        }
      }
      return out;
    };
    // Each boundary on its own: the outer wire moves by `distance`, each hole
    // (as a region) by -distance; a hole that closes is dropped.
    const TopoDS_Face forward = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
    const TopoDS_Wire outer_wire = BRepTools::OuterWire(forward);
    const std::vector<TopoDS_Face> outer =
        offset_regions(region_of(outer_wire), distance);
    if (outer.empty()) {
      throw UserError(vanish);
    }
    if (outer.size() != 1) {
      throw UserError(by.str() + " splits the profile into " +
                      std::to_string(outer.size()) +
                      " separate regions; a profile must be one region. Use a "
                      "smaller inward distance, or offset each region on its "
                      "own.");
    }
    TopoDS_Shape result = outer[0];
    for (TopExp_Explorer ex(forward, TopAbs_WIRE); ex.More(); ex.Next()) {
      const TopoDS_Wire hole_wire = TopoDS::Wire(ex.Current());
      if (hole_wire.IsSame(outer_wire)) {
        continue;
      }
      for (const TopoDS_Face &hole :
           offset_regions(region_of(hole_wire), -distance)) {
        BRepAlgoAPI_Cut cut(result, hole);
        if (!cut.IsDone()) {
          throw std::runtime_error("BRepAlgoAPI_Cut of an offset hole failed");
        }
        result = cut.Shape();
      }
    }
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(result, TopAbs_FACE, faces);
    if (faces.Extent() == 0) {
      throw UserError(by.str() +
                      " leaves no area: a grown hole covers the whole profile. "
                      "Use a smaller inward distance.");
    }
    if (faces.Extent() != 1) {
      throw UserError(by.str() + " gives " + std::to_string(faces.Extent()) +
                      " separate regions; a profile must be one region.");
    }
    TopoDS_Face out = TopoDS::Face(faces(1));
    if (face.Orientation() == TopAbs_REVERSED) {
      out.Reverse();
    }
    auto grown = std::make_unique<Shape>(Shape{out, TagMap()});
    grown->self_check_skipped = reject_self_intersection(
        out, "offset profile",
        "its boundary crosses itself. Use a smaller distance, or the other "
        "corner join.",
        SHELL_OFFSET_CHECK_S);
    return grown;
  });
}

namespace {
// The planar face of a profile; rejects other shapes.
TopoDS_Face planar_face(const Shape &profile) {
  if (profile.shape.IsNull() || profile.shape.ShapeType() != TopAbs_FACE) {
    throw UserError("the shape is not a profile (a planar face).");
  }
  const TopoDS_Face face = TopoDS::Face(profile.shape);
  if (BRepAdaptor_Surface(face).GetType() != GeomAbs_Plane) {
    throw UserError("the profile is not planar.");
  }
  return face;
}

// Normal of a planar face, with its orientation. The surface normal is
// XDirection × YDirection; a left-handed plane (the image of a mirror) has it
// opposite to the axis direction.
gp_Dir face_normal(const TopoDS_Face &face) {
  const gp_Ax3 pos = BRepAdaptor_Surface(face).Plane().Position();
  gp_Dir n = pos.Direction();
  if (!pos.Direct()) {
    n.Reverse();
  }
  if (face.Orientation() == TopAbs_REVERSED) {
    n.Reverse();
  }
  return n;
}

// Vertices of a planar face where exactly two edges meet with a break in
// direction, in TopExp map order. The seam vertex of a closed edge and a
// tangent joint are no corners.
std::vector<TopoDS_Vertex> corners_of(const TopoDS_Face &face) {
  std::vector<TopoDS_Vertex> out;
  TopTools_IndexedDataMapOfShapeListOfShape map;
  TopExp::MapShapesAndAncestors(face, TopAbs_VERTEX, TopAbs_EDGE, map);
  for (int i = 1; i <= map.Extent(); ++i) {
    const TopoDS_Vertex v = TopoDS::Vertex(map.FindKey(i));
    std::vector<TopoDS_Edge> edges;
    for (TopTools_ListOfShape::Iterator it(map(i)); it.More(); it.Next()) {
      const TopoDS_Edge e = TopoDS::Edge(it.Value());
      if (std::none_of(edges.begin(), edges.end(),
                       [&](const TopoDS_Edge &x) { return x.IsSame(e); })) {
        edges.push_back(e);
      }
    }
    if (edges.size() != 2) {
      continue;
    }
    gp_Vec t[2];
    bool ok = true;
    for (int k = 0; k < 2; ++k) {
      BRepAdaptor_Curve c(edges[k]);
      gp_Pnt p;
      c.D1(BRep_Tool::Parameter(v, edges[k]), p, t[k]);
      ok = ok && t[k].Magnitude() > 1e-12;
    }
    if (!ok) {
      continue;
    }
    const double angle = t[0].Angle(t[1]);
    if (angle > 1e-6 && angle < M_PI - 1e-6) {
      out.push_back(v);
    }
  }
  return out;
}

// The regions of a profile: its face, or the faces of a compound of planar faces
// (a profile of several separate regions).
std::vector<TopoDS_Face> profile_regions(const Shape &profile) {
  if (!profile.shape.IsNull() && profile.shape.ShapeType() == TopAbs_COMPOUND) {
    std::vector<TopoDS_Face> out;
    for (TopoDS_Iterator it(profile.shape); it.More(); it.Next()) {
      if (it.Value().ShapeType() != TopAbs_FACE) {
        throw UserError("the shape is not a profile (planar faces).");
      }
      out.push_back(planar_face(Shape{it.Value(), TagMap()}));
    }
    if (out.empty()) {
      throw UserError("the profile has no region.");
    }
    return out;
  }
  return {planar_face(profile)};
}

// One face, or a compound of the faces when there are several.
TopoDS_Shape regions_shape(const std::vector<TopoDS_Face> &faces) {
  if (faces.size() == 1) {
    return faces[0];
  }
  BRep_Builder builder;
  TopoDS_Compound c;
  builder.MakeCompound(c);
  for (const TopoDS_Face &f : faces) {
    builder.Add(c, f);
  }
  return c;
}

// Sum of the face areas of `s`, each taken positive.
double total_face_area(const TopoDS_Shape &s) {
  double total = 0.0;
  for (TopExp_Explorer e(s, TopAbs_FACE); e.More(); e.Next()) {
    total += std::abs(face_area(TopoDS::Face(e.Current())));
  }
  return total;
}

// True when the faces of `merged` have the area of the faces of `raw`. The
// fixed-order area is checked first; where it differs, the Gauss-Kronrod area
// decides, because the fixed-order rule can be off by ~1e-4 on splines. A
// throw of that integrator leaves the fixed-order area with the bound 1e-5.
bool same_profile_area(const TopoDS_Shape &merged, const TopoDS_Shape &raw) {
  auto close = [](double v, double ref, double bound) {
    return std::abs(v - ref) <= bound * std::max(1.0, std::abs(ref));
  };
  const double fast = total_face_area(raw);
  const double fast_merged = total_face_area(merged);
  if (close(fast_merged, fast, 1e-9)) {
    return true;
  }
  try {
    return close(precise_area(merged), precise_area(raw), 1e-8);
  } catch (...) {
    return close(fast_merged, fast, 1e-5);
  }
}

// The faces of the profile boolean result `raw`, built again on the plane of
// its first piece from the edges that only one piece has, with collinear edges
// merged when that keeps the area. Null when a piece lies on another plane or
// a built face is invalid.
TopoDS_Shape rebuilt_profile(const TopoDS_Shape &raw) {
  TopExp_Explorer first(raw, TopAbs_FACE);
  if (!first.More()) {
    return TopoDS_Shape();
  }
  const TopoDS_Face base =
      TopoDS::Face(first.Current().Oriented(TopAbs_FORWARD));
  if (BRepAdaptor_Surface(base).GetType() != GeomAbs_Plane) {
    return TopoDS_Shape();
  }
  const gp_Pln plane = BRepAdaptor_Surface(base).Plane();
  const gp_Dir normal = face_normal(base);
  TopTools_IndexedDataMapOfShapeListOfShape edge_faces;
  TopExp::MapShapesAndAncestors(raw, TopAbs_EDGE, TopAbs_FACE, edge_faces);
  TopTools_ListOfShape edges;
  for (TopExp_Explorer f(raw, TopAbs_FACE); f.More(); f.Next()) {
    const TopoDS_Face piece = TopoDS::Face(f.Current());
    const BRepAdaptor_Surface surf(piece);
    if (surf.GetType() != GeomAbs_Plane ||
        !surf.Plane().Axis().IsParallel(plane.Axis(), Precision::Angular()) ||
        plane.Distance(surf.Plane().Location()) > Precision::Confusion()) {
      return TopoDS_Shape();
    }
    // An edge has the orientation of its piece; on the base face it needs the
    // orientation for the normal of that face.
    const bool flip = face_normal(piece).Dot(normal) < 0;
    for (TopExp_Explorer e(piece, TopAbs_EDGE); e.More(); e.Next()) {
      if (edge_faces.FindFromKey(e.Current()).Extent() == 1) {
        edges.Append(flip ? e.Current().Reversed() : e.Current());
      }
    }
  }
  BOPAlgo_BuilderFace builder;
  builder.SetFace(base);
  builder.SetShapes(edges);
  builder.Perform();
  if (builder.HasErrors() || builder.Areas().IsEmpty()) {
    return TopoDS_Shape();
  }
  BRep_Builder b;
  TopoDS_Compound faces;
  b.MakeCompound(faces);
  for (const TopoDS_Shape &s : builder.Areas()) {
    if (!analyzed_valid(s)) {
      return TopoDS_Shape();
    }
    b.Add(faces, s);
  }
  ShapeUpgrade_UnifySameDomain unify(faces, Standard_True, Standard_False,
                                     Standard_True);
  unify.Build();
  const TopoDS_Shape joined = unify.Shape();
  for (TopExp_Explorer f(joined, TopAbs_FACE); f.More(); f.Next()) {
    if (!analyzed_valid(f.Current())) {
      return faces;
    }
  }
  return same_profile_area(joined, faces) ? joined : faces;
}

std::string point_text(const gp_Pnt &p) {
  std::ostringstream s;
  auto num = [](double x) { return std::abs(x) < 5e-10 ? 0.0 : x; };
  s << "(" << num(p.X()) << ", " << num(p.Y()) << ", " << num(p.Z()) << ")";
  return s.str();
}

// True when a wire of `face` passes a vertex more than once.
bool has_self_touching_wire(const TopoDS_Face &face) {
  for (TopExp_Explorer w(face, TopAbs_WIRE); w.More(); w.Next()) {
    TopTools_IndexedMapOfShape vertices;
    std::vector<int> ends;
    for (TopExp_Explorer e(w.Current(), TopAbs_EDGE); e.More(); e.Next()) {
      TopoDS_Vertex v[2];
      TopExp::Vertices(TopoDS::Edge(e.Current()), v[0], v[1]);
      for (const TopoDS_Vertex &x : v) {
        if (x.IsNull()) {
          continue;
        }
        const std::size_t i = vertices.Add(x);
        ends.resize(std::max(ends.size(), i));
        if (++ends[i - 1] > 2) {
          return true;
        }
      }
    }
  }
  return false;
}

// The planar `face` with its boundary split into wires that pass each vertex once.
// ShapeUpgrade_UnifySameDomain can join a hole to the outline where the two touch in
// one vertex. When the edges are tangent there, BRepCheck_Analyzer cannot orient
// such a wire and rejects the face; it accepts the hole as a wire of its own.
// A valid face, and a face that the split does not make valid with the same area,
// come back as they are.
std::vector<TopoDS_Face> split_self_touching(const TopoDS_Face &face) {
  if (!has_self_touching_wire(face) || analyzed_valid(face)) {
    return {face};
  }
  if (injected_unsplit_profile > 0) {
    --injected_unsplit_profile;
    return {face};
  }
  const TopoDS_Face forward = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  TopTools_ListOfShape edges;
  for (TopExp_Explorer e(forward, TopAbs_EDGE); e.More(); e.Next()) {
    edges.Append(e.Current());
  }
  BOPAlgo_BuilderFace builder;
  builder.SetFace(forward);
  builder.SetShapes(edges);
  builder.Perform();
  if (builder.HasErrors()) {
    return {face};
  }
  std::vector<TopoDS_Face> out;
  double area = 0;
  for (const TopoDS_Shape &s : builder.Areas()) {
    if (!analyzed_valid(s)) {
      return {face};
    }
    out.push_back(TopoDS::Face(s.Oriented(face.Orientation())));
    area += std::abs(face_area(out.back()));
  }
  const double want = std::abs(face_area(face));
  if (std::abs(area - want) > 1e-9 * want) {
    return {face};
  }
  return out;
}
} // namespace

std::unique_ptr<Shape> profile_boolean(const Shape &a, const Shape &b,
                                       std::uint8_t op) {
  return guarded_op("profile boolean", [&]() -> std::unique_ptr<Shape> {
    std::vector<TopoDS_Face> ra = profile_regions(a);
    std::vector<TopoDS_Face> rb = profile_regions(b);
    const gp_Dir na = face_normal(ra[0]);
    // Faces with opposite normals do not merge; turn every region to the normal of the
    // first region of `a`.
    for (std::vector<TopoDS_Face> *regions : {&ra, &rb}) {
      for (TopoDS_Face &f : *regions) {
        if (face_normal(f).Dot(na) < 0) {
          f.Reverse();
        }
      }
    }
    const TopoDS_Shape fa = regions_shape(ra);
    const TopoDS_Shape fb = regions_shape(rb);
    TopoDS_Shape raw;
    if (op == 0) {
      BRepAlgoAPI_Fuse mk(fa, fb);
      if (!mk.IsDone()) {
        throw std::runtime_error("BRepAlgoAPI_Fuse of two profiles failed");
      }
      raw = mk.Shape();
    } else if (op == 1) {
      BRepAlgoAPI_Cut mk(fa, fb);
      if (!mk.IsDone()) {
        throw std::runtime_error("BRepAlgoAPI_Cut of two profiles failed");
      }
      raw = mk.Shape();
    } else {
      BRepAlgoAPI_Common mk(fa, fb);
      if (!mk.IsDone()) {
        throw std::runtime_error("BRepAlgoAPI_Common of two profiles failed");
      }
      raw = mk.Shape();
    }
    // The boolean keeps the pieces split along the shared edges; merge the
    // coplanar pieces and the collinear edges. UnifySameDomain can drop a hole
    // that touches the outline in one point: then the faces are built again
    // from the outer edges of the pieces.
    ShapeUpgrade_UnifySameDomain unify(raw, Standard_True, Standard_True,
                                       Standard_True);
    unify.Build();
    TopoDS_Shape merged = unify.Shape();
    const bool forced = injected_profile_area_change > 0;
    if (forced) {
      --injected_profile_area_change;
    }
    if (forced || !same_profile_area(merged, raw)) {
      const TopoDS_Shape rebuilt = rebuilt_profile(raw);
      if (forced || rebuilt.IsNull() || !same_profile_area(rebuilt, raw)) {
        std::ostringstream m;
        m << "the profile boolean could not merge the pieces of its result "
             "without a change of the area (from "
          << total_face_area(raw) << " to " << total_face_area(merged);
        if (!rebuilt.IsNull()) {
          m << "; a rebuild from the outer edges gives "
            << total_face_area(rebuilt);
        }
        m << "). This happens where a hole touches the outline in one point. "
             "Move the hole a little, or cut it after the unions.";
        throw UserError(m.str());
      }
      merged = rebuilt;
    }
    std::vector<TopoDS_Face> faces;
    TopTools_IndexedMapOfShape map;
    TopExp::MapShapes(merged, TopAbs_FACE, map);
    for (int i = 1; i <= map.Extent(); ++i) {
      const TopoDS_Face f = TopoDS::Face(map(i));
      if (std::abs(face_area(f)) > 1e-9) {
        for (const TopoDS_Face &part : split_self_touching(f)) {
          faces.push_back(part);
        }
      }
    }
    if (faces.empty()) {
      throw UserError(op == 1 ? "the result has no area: the second profile "
                                "covers the whole first profile."
                              : "the result has no area: the profiles do not "
                                "overlap.");
    }
    for (TopoDS_Face &f : faces) {
      if (face_normal(f).Dot(na) < 0) {
        f.Reverse();
      }
    }
    return std::make_unique<Shape>(Shape{regions_shape(faces), TagMap()});
  });
}

rust::Vec<double> profile_corners(const Shape &profile) {
  return guarded([&] {
    rust::Vec<double> out;
    for (const TopoDS_Vertex &v : corners_of(planar_face(profile))) {
      const gp_Pnt p = BRep_Tool::Pnt(v);
      out.push_back(p.X());
      out.push_back(p.Y());
      out.push_back(p.Z());
    }
    return out;
  });
}

// Why a 2D fillet of `radius` does not fit at the corner `v` of the planar face
// `region`. Next to a curved edge, the text names the largest radius that fits
// at this corner alone, found by bisection with OCCT's own fillet test.
static std::string corner_fillet_failure(const TopoDS_Face &region,
                                         const TopoDS_Vertex &v, double radius) {
  std::ostringstream r;
  r << radius;
  const std::string where = point_text(BRep_Tool::Pnt(v));
  TopTools_IndexedDataMapOfShapeListOfShape edges_at;
  TopExp::MapShapesAndAncestors(region, TopAbs_VERTEX, TopAbs_EDGE, edges_at);
  bool curved = false;
  if (edges_at.Contains(v)) {
    for (const TopoDS_Shape &e : edges_at.FindFromKey(v)) {
      if (BRepAdaptor_Curve(TopoDS::Edge(e)).GetType() != GeomAbs_Line) {
        curved = true;
      }
    }
  }
  if (!curved) {
    return "the fillet radius " + r.str() + " does not fit at the corner " +
           where +
           ": an edge next to it is too short for the radius (or for the "
           "fillets at both of its ends). Use a smaller radius.";
  }
  auto fits = [&](double rr) {
    try {
      BRepFilletAPI_MakeFillet2d probe(region);
      probe.AddFillet(v, rr);
      return probe.Status() == ChFi2d_IsDone;
    } catch (const Standard_Failure &) {
      return false;
    }
  };
  if (fits(radius)) {
    return "the fillet radius " + r.str() + " fits at the corner " + where +
           " alone, but not together with the fillet at the other end of an "
           "edge next to it: the two fillets share that edge. Use a smaller "
           "radius.";
  }
  double lo = 0.0;
  double hi = radius;
  for (int k = 0; k < 50; ++k) {
    const double mid = 0.5 * (lo + hi);
    if (fits(mid)) {
      lo = mid;
    } else {
      hi = mid;
    }
  }
  const double shown = std::floor(lo * 100.0) / 100.0;
  if (!(shown > 0.0) || !fits(shown)) {
    return "the fillet radius " + r.str() + " does not fit at the corner " +
           where +
           " next to a curved edge, and no radius of 0.01 or more fits "
           "there. Leave this corner sharp (`at=` picks the corners to "
           "round) or change the profile.";
  }
  std::ostringstream best;
  best << std::fixed << std::setprecision(2) << shown;
  return "the fillet radius " + r.str() + " does not fit at the corner " +
         where +
         " next to a curved edge: no circle of this radius touches both "
         "edges within their ends (the fillet's contact point moves along "
         "the curve as the radius grows). The largest radius that fits at "
         "this corner is " +
         best.str() + ". Use radius " + best.str() +
         " or less here (`at=` rounds only the corners you pick), or change "
         "the profile.";
}

std::unique_ptr<Shape> fillet_profile(const Shape &profile, double radius,
                                      rust::Slice<const std::size_t> corners) {
  return guarded_op("fillet2d", [&]() -> std::unique_ptr<Shape> {
    const TopoDS_Face face = planar_face(profile);
    const std::vector<TopoDS_Vertex> all = corners_of(face);
    for (std::size_t i : corners) {
      if (i >= all.size()) {
        throw std::runtime_error("corner index out of range");
      }
    }
    const gp_Pln pln = BRepAdaptor_Surface(face).Plane();
    std::ostringstream r;
    r << radius;
    // The region bounded by `wire` with the picked corners on it rounded.
    // MakeFillet2d gives an invalid face when the face has holes, so each
    // boundary is rounded as its own region and the holes are cut afterwards.
    auto rounded = [&](const TopoDS_Wire &wire) {
      TopoDS_Face region = BRepBuilderAPI_MakeFace(pln, wire, Standard_True).Face();
      if (face_area(region) < 0) {
        region = BRepBuilderAPI_MakeFace(pln, TopoDS::Wire(wire.Reversed()),
                                         Standard_True)
                     .Face();
      }
      TopTools_IndexedMapOfShape on_wire;
      TopExp::MapShapes(wire, TopAbs_VERTEX, on_wire);
      BRepFilletAPI_MakeFillet2d mk(region);
      bool any = false;
      for (std::size_t i : corners) {
        if (!on_wire.Contains(all[i])) {
          continue;
        }
        any = true;
        mk.AddFillet(all[i], radius);
        if (mk.Status() != ChFi2d_IsDone) {
          throw UserError(corner_fillet_failure(region, all[i], radius));
        }
      }
      if (!any) {
        return region;
      }
      mk.Build();
      if (!mk.IsDone()) {
        throw UserError("the fillets with radius " + r.str() +
                        " do not fit together. Use a smaller radius.");
      }
      return TopoDS::Face(mk.Shape());
    };
    const TopoDS_Face forward = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
    const TopoDS_Wire outer_wire = BRepTools::OuterWire(forward);
    TopoDS_Shape result = rounded(outer_wire);
    for (TopExp_Explorer ex(forward, TopAbs_WIRE); ex.More(); ex.Next()) {
      const TopoDS_Wire hole = TopoDS::Wire(ex.Current());
      if (hole.IsSame(outer_wire)) {
        continue;
      }
      BRepAlgoAPI_Cut cut(result, rounded(hole));
      if (!cut.IsDone()) {
        throw std::runtime_error("BRepAlgoAPI_Cut of a rounded hole failed");
      }
      result = cut.Shape();
    }
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(result, TopAbs_FACE, faces);
    if (faces.Extent() != 1) {
      throw UserError("the rounded profile is " + std::to_string(faces.Extent()) +
                      " regions instead of one. Use a smaller radius.");
    }
    TopoDS_Face out = TopoDS::Face(faces(1));
    if (face_normal(out).Dot(face_normal(face)) < 0) {
      out.Reverse();
    }
    return std::make_unique<Shape>(Shape{out, TagMap()});
  });
}

std::unique_ptr<Shape> extrude(const Shape &profile, double dx, double dy,
                               double dz) {
  return guarded_op("extrude", [&] {
    const bool region_kind =
        !profile.shape.IsNull() &&
        (profile.shape.ShapeType() == TopAbs_FACE ||
         profile.shape.ShapeType() == TopAbs_COMPOUND);
    if (!region_kind) {
      throw UserError("the shape is not a profile (a planar face); extrude "
                      "takes a profile such as rect, circle or polygon.");
    }
    const std::vector<TopoDS_Face> regions = profile_regions(profile);
    const gp_Vec v(dx, dy, dz);
    for (const TopoDS_Face &face : regions) {
      const gp_Dir n = BRepAdaptor_Surface(face).Plane().Axis().Direction();
      if (std::abs(v.Normalized().Dot(gp_Vec(n))) <= 1e-9) {
        throw UserError("the extrude direction lies in the profile plane, so "
                        "the result has no volume. Extrude along the plane "
                        "normal.");
      }
    }
    BRepPrimAPI_MakePrism mk(regions_shape(regions), v);
    return build(mk, "BRepPrimAPI_MakePrism");
  });
}

std::unique_ptr<Shape> revolve(const Shape &profile,
                               std::array<double, 3> origin,
                               std::array<double, 3> axis, double angle_rad) {
  return guarded_op("revolve", [&] {
    if (profile.shape.IsNull() || profile.shape.ShapeType() != TopAbs_FACE) {
      throw UserError("the shape is not a profile (a planar face); revolve "
                      "takes a profile such as rect, circle or polygon.");
    }
    const TopoDS_Face &face = TopoDS::Face(profile.shape);
    BRepAdaptor_Surface surf(face);
    if (surf.GetType() != GeomAbs_Plane) {
      throw UserError("the profile is not planar; revolve takes a planar "
                      "profile.");
    }
    const gp_Pln pln = surf.Plane();
    const gp_Dir n = pln.Axis().Direction();
    const gp_Pnt o(origin[0], origin[1], origin[2]);
    const gp_Dir d(axis[0], axis[1], axis[2]);

    Bnd_Box box;
    BRepBndLib::Add(face, box);
    const double tol = 1e-7 * std::max(1.0, std::sqrt(box.SquareExtent()));

    if (std::abs(d.Dot(n)) > 1e-9) {
      std::ostringstream msg;
      msg << "the revolve axis direction (" << d.X() << ", " << d.Y() << ", "
          << d.Z() << ") is not parallel to the profile plane (normal ("
          << n.X() << ", " << n.Y() << ", " << n.Z()
          << ")). The axis must lie in the plane of the profile.";
      throw UserError(msg.str());
    }
    const double off = pln.Distance(o);
    if (off > tol) {
      // Projection of the origin onto the plane.
      const double h = gp_Vec(pln.Location(), o).Dot(gp_Vec(n));
      const gp_Pnt on = o.Translated(gp_Vec(n) * -h);
      std::ostringstream msg;
      msg << "the revolve axis origin (" << o.X() << ", " << o.Y() << ", "
          << o.Z() << ") is " << off
          << " from the profile plane, so the axis does not lie in it. Move "
             "the axis origin onto the plane, e.g. origin = ("
          << on.X() << ", " << on.Y() << ", " << on.Z() << ").";
      throw UserError(msg.str());
    }

    // Signed distances of the profile from the axis, measured in its plane:
    // the y range of the face in a frame with x = axis and z = plane normal.
    gp_Trsf to_axis;
    to_axis.SetTransformation(gp_Ax3(o, n, d));
    const TopoDS_Shape local =
        BRepBuilderAPI_Transform(face, to_axis, Standard_True).Shape();
    Bnd_Box tight;
    BRepBndLib::AddOptimal(local, tight, Standard_False, Standard_False);
    double xmin, ymin, zmin, xmax, ymax, zmax;
    tight.Get(xmin, ymin, zmin, xmax, ymax, zmax);
    if (ymin < -tol && ymax > tol) {
      std::ostringstream msg;
      msg << "the profile crosses the revolve axis: it reaches " << -ymin
          << " to one side of the axis and " << ymax
          << " to the other, so the revolved solid would pass through "
             "itself. Keep the profile on one side of the axis (touching it "
             "is fine).";
      throw UserError(msg.str());
    }

    BRepPrimAPI_MakeRevol mk(face, gp_Ax1(o, d), angle_rad);
    return build(mk, "BRepPrimAPI_MakeRevol");
  });
}

double farthest_distance(const Shape &s, std::array<double, 3> point) {
  return guarded([&] {
    const gp_Pnt p(point[0], point[1], point[2]);
    double best = 0.0;
    for (TopExp_Explorer ex(s.shape, TopAbs_EDGE); ex.More(); ex.Next()) {
      const TopoDS_Edge &e = TopoDS::Edge(ex.Current());
      if (BRep_Tool::Degenerated(e)) {
        continue;
      }
      const BRepAdaptor_Curve c(e);
      const double u0 = c.FirstParameter(), u1 = c.LastParameter();
      constexpr int n = 1024;
      for (int i = 0; i <= n; ++i) {
        best = std::max(best, p.Distance(c.Value(u0 + (u1 - u0) * i / n)));
      }
    }
    return best;
  });
}

namespace {

// The part of `s` that a distance query measures: kind 0 the whole shape,
// 1 the face, 2 the edge with this index into the sub_shapes list.
TopoDS_Shape dist_part(const Shape &s, std::uint8_t kind, std::size_t index) {
  if (s.shape.IsNull()) {
    throw UserError("the shape is empty.");
  }
  if (kind == 0) {
    return s.shape;
  }
  if (kind == 1) {
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, faces);
    if (index >= static_cast<std::size_t>(faces.Extent())) {
      throw UserError("face index " + std::to_string(index) +
                      " is out of range; the shape has " +
                      std::to_string(faces.Extent()) + " faces.");
    }
    return faces(static_cast<int>(index) + 1);
  }
  const std::vector<TopoDS_Edge> edges = listed_edges(s.shape);
  if (index >= edges.size()) {
    throw UserError("edge index " + std::to_string(index) +
                    " is out of range; the shape has " +
                    std::to_string(edges.size()) + " edges.");
  }
  return edges[index];
}

} // namespace

double min_distance(const Shape &a, std::uint8_t a_kind, std::size_t a_index,
                    const Shape &b, std::uint8_t b_kind, std::size_t b_index) {
  return guarded([&] {
    const TopoDS_Shape pa = dist_part(a, a_kind, a_index);
    const TopoDS_Shape pb = dist_part(b, b_kind, b_index);
    BRepExtrema_DistShapeShape dist(pa, pb);
    if (!dist.IsDone() || dist.NbSolution() == 0) {
      throw std::runtime_error("BRepExtrema_DistShapeShape found no solution");
    }
    return dist.Value();
  });
}

std::unique_ptr<Shape> make_vertex(std::array<double, 3> point) {
  return guarded([&] {
    const gp_Pnt p(point[0], point[1], point[2]);
    return std::make_unique<Shape>(
        Shape{BRepBuilderAPI_MakeVertex(p).Vertex(), TagMap()});
  });
}

// Helix about the +Z axis through `base`, as build123d `Edge.make_helix`: a
// line on the cylinder of `radius` in its (angle, height) parameter plane,
// starting at angle 0 (+X), with a 3D B-spline curve built from it.
static TopoDS_Edge helix_edge(const gp_Pnt &base, double pitch, double height,
                              double radius, bool left_hand) {
  const gp_Ax3 ax(base, gp::DZ(), gp::DX());
  Handle(Geom_CylindricalSurface) surf =
      new Geom_CylindricalSurface(ax, radius);
  const double turn = 2.0 * M_PI;
  const gp_Lin2d line(gp_Pnt2d(0.0, 0.0),
                      gp_Dir2d(left_hand ? -turn : turn, pitch));
  const double length = height / pitch * std::sqrt(turn * turn + pitch * pitch);
  Handle(Geom2d_TrimmedCurve) seg =
      GCE2d_MakeSegment(line, 0.0, length).Value();
  TopoDS_Edge edge = BRepBuilderAPI_MakeEdge(seg, surf).Edge();
  if (!BRepLib::BuildCurves3d(edge, 1e-9, GeomAbs_C1, 14, 2000)) {
    throw UserError("the 3D curve of the helix could not be built; try another "
                    "pitch, height or radius.");
  }
  return edge;
}

std::unique_ptr<Shape> sweep(const Shape &profile,
                             std::array<double, 3> start,
                             rust::Slice<const RawPathSegment> path) {
  return guarded_op("sweep", [&] {
    if (profile.shape.IsNull() || profile.shape.ShapeType() != TopAbs_FACE) {
      throw UserError("the shape is not a profile (a planar face); sweep "
                      "takes a profile such as rect, circle or polygon.");
    }
    if (path.empty()) {
      throw UserError("the path has no pieces; give at least two points.");
    }
    auto pnt = [](const std::array<double, 3> &p) {
      return gp_Pnt(p[0], p[1], p[2]);
    };
    BRepBuilderAPI_MakeWire mw;
    TopoDS_Vertex from = BRepBuilderAPI_MakeVertex(pnt(start));
    gp_Pnt from_p = pnt(start);
    bool frenet = false;
    for (const RawPathSegment &seg : path) {
      const TopoDS_Vertex to = BRepBuilderAPI_MakeVertex(pnt(seg.to));
      TopoDS_Edge edge;
      if (seg.kind == 2) {
        if (path.size() != 1) {
          throw UserError("a helix must be the only piece of its path.");
        }
        edge = helix_edge(pnt(seg.through), seg.helix[0], seg.helix[1],
                          seg.helix[2], seg.helix[3] < 0);
        frenet = true;
      } else if (seg.kind == 1) {
        GC_MakeArcOfCircle arc(from_p, pnt(seg.through), pnt(seg.to));
        if (!arc.IsDone()) {
          throw UserError("an arc of the path could not be built from its "
                          "three points; they must not lie on a line.");
        }
        edge = BRepBuilderAPI_MakeEdge(arc.Value(), from, to).Edge();
      } else {
        edge = BRepBuilderAPI_MakeEdge(from, to).Edge();
      }
      mw.Add(edge);
      if (!mw.IsDone()) {
        throw UserError("the path pieces do not connect into one path.");
      }
      from = to;
      from_p = pnt(seg.to);
    }
    const TopoDS_Wire spine = mw.Wire();

    // As build123d `Solid.sweep`: corrected Frenet frame (the exact Frenet
    // frame along a helix, as `is_frenet=True`: the profile keeps its angle to
    // the axis), transformed transitions, each boundary wire swept on its own.
    auto sweep_wire = [&](const TopoDS_Wire &w) {
      BRepOffsetAPI_MakePipeShell mk(spine);
      mk.SetMode(frenet ? Standard_True : Standard_False);
      mk.SetTransitionMode(BRepBuilderAPI_Transformed);
      mk.Add(w, Standard_False, Standard_False);
      mk.Build();
      if (!mk.IsDone() || !mk.MakeSolid()) {
        throw UserError("BRepOffsetAPI_MakePipeShell could not sweep the "
                        "profile along the path.");
      }
      return mk.Shape();
    };
    const TopoDS_Face face =
        TopoDS::Face(profile.shape.Oriented(TopAbs_FORWARD));
    const TopoDS_Wire outer = BRepTools::OuterWire(face);
    TopoDS_Shape result = sweep_wire(outer);
    for (TopExp_Explorer ex(face, TopAbs_WIRE); ex.More(); ex.Next()) {
      const TopoDS_Wire w = TopoDS::Wire(ex.Current());
      if (w.IsSame(outer)) {
        continue;
      }
      BRepAlgoAPI_Cut cut(result, sweep_wire(w));
      if (!cut.IsDone()) {
        throw UserError("cutting a swept hole of the profile failed.");
      }
      result = cut.Shape();
    }
    // A helix sweep is not checked: on its spline faces the analyzer does not
    // poll the time budget and runs for minutes (an M24 thread: about 3 min).
    auto swept = std::make_unique<Shape>(Shape{result, TagMap()});
    swept->self_check_skipped =
        frenet ||
        reject_self_intersection(
            result, "swept solid",
            "the path comes back through space the profile already filled (a "
            "loop, or legs closer than the profile width), or a bend is "
            "tighter than the profile. Keep the path legs apart by more than "
            "the profile width and every bend radius larger than the profile "
            "reach.",
            SWEEP_LOFT_CHECK_S);
    return swept;
  });
}

std::size_t profile_holes(const Shape &profile) {
  return guarded([&] {
    if (profile.shape.IsNull() || profile.shape.ShapeType() != TopAbs_FACE) {
      throw UserError("the shape is not a profile (a planar face).");
    }
    std::size_t wires = 0;
    for (TopExp_Explorer ex(profile.shape, TopAbs_WIRE); ex.More(); ex.Next()) {
      ++wires;
    }
    return wires == 0 ? std::size_t(0) : wires - 1;
  });
}

std::array<double, 2> extent(const Shape &s, std::array<double, 3> origin,
                             std::array<double, 3> dir) {
  return guarded([&] {
    const gp_Pnt o(origin[0], origin[1], origin[2]);
    const gp_Vec d(dir[0], dir[1], dir[2]);
    double lo = std::numeric_limits<double>::infinity();
    double hi = -lo;
    for (TopExp_Explorer ex(s.shape, TopAbs_EDGE); ex.More(); ex.Next()) {
      const TopoDS_Edge &e = TopoDS::Edge(ex.Current());
      if (BRep_Tool::Degenerated(e)) {
        continue;
      }
      const BRepAdaptor_Curve c(e);
      const double u0 = c.FirstParameter(), u1 = c.LastParameter();
      constexpr int n = 1024;
      for (int i = 0; i <= n; ++i) {
        const double t = gp_Vec(o, c.Value(u0 + (u1 - u0) * i / n)).Dot(d);
        lo = std::min(lo, t);
        hi = std::max(hi, t);
      }
    }
    if (lo > hi) {
      throw UserError("the shape has no edges.");
    }
    return std::array<double, 2>{lo, hi};
  });
}

std::unique_ptr<LoftSections> loft_new(bool ruled) {
  return std::make_unique<LoftSections>(LoftSections{ruled, {}});
}

void loft_push(LoftSections &l, const Shape &profile) {
  guarded([&] {
    if (profile.shape.IsNull() || profile.shape.ShapeType() != TopAbs_FACE) {
      throw UserError("a loft section is not a profile (a planar face).");
    }
    l.wires.push_back(BRepTools::OuterWire(TopoDS::Face(profile.shape)));
    return 0;
  });
}

std::unique_ptr<Shape> loft_build(const LoftSections &l) {
  return guarded_op("loft", [&] {
    if (l.wires.size() < 2) {
      throw UserError("a loft needs at least two sections.");
    }
    // As build123d `loft`: a solid, default compatibility check.
    BRepOffsetAPI_ThruSections mk(Standard_True, l.ruled ? Standard_True
                                                         : Standard_False);
    for (const TopoDS_Shape &w : l.wires) {
      mk.AddWire(TopoDS::Wire(w));
    }
    mk.Build();
    if (!mk.IsDone()) {
      throw UserError("BRepOffsetAPI_ThruSections could not build a solid "
                      "through the sections.");
    }
    auto lofted = std::make_unique<Shape>(Shape{mk.Shape(), TagMap()});
    lofted->self_check_skipped = reject_self_intersection(
        mk.Shape(), "lofted solid",
        "its side surfaces cross each other, usually because a section is "
        "turned against its neighbours (e.g. by about 180°) or a smooth loft "
        "overshoots between sections. Turn the sections so their corners line "
        "up (less than 90° between neighbours), add sections in between, or "
        "use `ruled=true`.",
        SWEEP_LOFT_CHECK_S);
    return lofted;
  });
}

namespace {

// The faces of `out` (made from `s` by `algo`) that come from no face of `s`,
// and their edges, get `tag`. Faces kept or modified from an input face
// (e.g. the rim left of an open face) are not new.
template <typename Algo>
void tag_new_faces(Algo &algo, const Shape &s, Shape &out, rust::Str tag) {
  if (tag.empty()) {
    return;
  }
  TopTools_IndexedMapOfShape all;
  TopExp::MapShapes(s.shape, TopAbs_FACE, all);
  TopTools_IndexedMapOfShape from_input;
  for (int i = 1; i <= all.Extent(); ++i) {
    from_input.Add(all(i));
    const TopTools_ListOfShape &modified = algo.Modified(all(i));
    for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
      from_input.Add(m.Value());
    }
  }
  const std::vector<std::string> tags{std::string(tag)};
  TopTools_IndexedMapOfShape result_faces;
  TopExp::MapShapes(out.shape, TopAbs_FACE, result_faces);
  for (int i = 1; i <= result_faces.Extent(); ++i) {
    const TopoDS_Shape &face = result_faces(i);
    if (from_input.Contains(face)) {
      continue;
    }
    add_tags(out.tags, face, tags);
    TopTools_IndexedMapOfShape face_edges;
    TopExp::MapShapes(face, TopAbs_EDGE, face_edges);
    for (int j = 1; j <= face_edges.Extent(); ++j) {
      add_tags(out.tags, face_edges(j), tags);
    }
  }
}

// `s` made hollow by BRepOffsetAPI_MakeThickSolid with the faces `open`
// removed, at the offset tolerance `tol`; the new inner faces and their edges
// carry `tag`. `intersection` makes OCCT intersect every pair of offset faces,
// not only the neighbours of an edge. `images`, if given, receives the faces
// of the result made from each face of `s` (its offset image).
std::unique_ptr<Shape> thick_solid(
    const Shape &s, const TopTools_ListOfShape &open, double thickness,
    rust::Str tag, double tol = 1e-6, bool intersection = false,
    TopTools_IndexedDataMapOfShapeListOfShape *images = nullptr) {
  BRepOffsetAPI_MakeThickSolid mk;
  mk.MakeThickSolidByJoin(s.shape, open, -thickness, tol, BRepOffset_Skin,
                          intersection ? Standard_True : Standard_False,
                          Standard_False, GeomAbs_Arc);
  mk.Build();
  if (!mk.IsDone()) {
    throw std::runtime_error("BRepOffsetAPI_MakeThickSolid did not finish");
  }
  if (images != nullptr) {
    images->Clear();
    for (TopExp_Explorer ex(s.shape, TopAbs_FACE); ex.More(); ex.Next()) {
      if (!images->Contains(ex.Current())) {
        TopTools_ListOfShape made = mk.Modified(ex.Current());
        for (TopTools_ListOfShape::Iterator g(mk.Generated(ex.Current()));
             g.More(); g.Next()) {
          made.Append(g.Value());
        }
        images->Add(ex.Current(), made);
      }
    }
  }
  auto out = std::make_unique<Shape>(Shape{mk.Shape(), TagMap()});
  out->tags = propagate(mk, {&s}, out->shape);
  tag_new_faces(mk, s, *out, tag);
  return out;
}

// Radius of `face` if it is a convex round (a cylinder, the tube of a torus
// or a sphere with the material inside), else 0.
double convex_round_radius(const TopoDS_Face &face) {
  BRepAdaptor_Surface surf(face);
  const double u = 0.5 * (surf.FirstUParameter() + surf.LastUParameter());
  const double v = 0.5 * (surf.FirstVParameter() + surf.LastVParameter());
  BRepLProp_SLProps props(surf, u, v, 1, 1e-9);
  if (!props.IsNormalDefined()) {
    return 0.0;
  }
  gp_Dir n = props.Normal();
  if (face.Orientation() == TopAbs_REVERSED) {
    n.Reverse();
  }
  const gp_Pnt p = props.Value();
  gp_Vec out;
  double radius = 0.0;
  switch (surf.GetType()) {
  case GeomAbs_Cylinder: {
    const gp_Cylinder c = surf.Cylinder();
    const gp_Ax1 axis = c.Axis();
    const gp_Vec along(axis.Direction());
    const gp_Vec to_p(axis.Location(), p);
    out = to_p - along * to_p.Dot(along);
    radius = c.Radius();
    break;
  }
  case GeomAbs_Torus: {
    const gp_Torus t = surf.Torus();
    const gp_Ax1 axis = t.Axis();
    const gp_Vec along(axis.Direction());
    const gp_Vec to_p(axis.Location(), p);
    gp_Vec in_plane = to_p - along * to_p.Dot(along);
    if (in_plane.Magnitude() < 1e-12) {
      return 0.0;
    }
    in_plane.Normalize();
    const gp_Pnt centre =
        axis.Location().Translated(in_plane * t.MajorRadius());
    out = gp_Vec(centre, p);
    radius = t.MinorRadius();
    break;
  }
  case GeomAbs_Sphere: {
    const gp_Sphere sp = surf.Sphere();
    out = gp_Vec(sp.Location(), p);
    radius = sp.Radius();
    break;
  }
  default:
    return 0.0;
  }
  if (out.Magnitude() < 1e-12 || gp_Vec(n).Dot(out) <= 0.0) {
    return 0.0;
  }
  return radius;
}

bool is_analytic(const TopoDS_Face &face) {
  switch (BRepAdaptor_Surface(face).GetType()) {
  case GeomAbs_Plane:
  case GeomAbs_Cylinder:
  case GeomAbs_Cone:
  case GeomAbs_Sphere:
  case GeomAbs_Torus:
    return true;
  default:
    return false;
  }
}

// Approximate radius of `face` if it is a convex rolling-ball round made as a
// spline (a fillet between two curved faces), else 0: its larger principal
// curvature is nearly the same at every sampled point, with the centre inside
// the material, and it meets two different analytic faces (its supports)
// tangentially. The spline only approximates the round, and a tangent contact
// line is ill-conditioned, so the geometry gives the radius to about 1e-3
// only (`solve_blend_radius` finds it exactly). `faces_of_edge` maps the
// edges of the part to their faces.
double spline_round_radius(
    const TopoDS_Face &face,
    const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_edge) {
  BRepAdaptor_Surface surf(face);
  if (surf.GetType() != GeomAbs_BSplineSurface &&
      surf.GetType() != GeomAbs_BezierSurface) {
    return 0.0;
  }
  double u0, u1, v0, v1;
  BRepTools::UVBounds(face, u0, u1, v0, v1);
  std::vector<double> radii;
  for (double fu : {0.2, 0.5, 0.8}) {
    for (double fv : {0.2, 0.5, 0.8}) {
      const double u = u0 + fu * (u1 - u0);
      const double v = v0 + fv * (v1 - v0);
      BRepLProp_SLProps props(surf, u, v, 2, 1e-9);
      if (!props.IsCurvatureDefined() || !props.IsNormalDefined()) {
        return 0.0;
      }
      const double kmax = props.MaxCurvature();
      const double kmin = props.MinCurvature();
      const double k = std::abs(kmax) >= std::abs(kmin) ? kmax : kmin;
      if (std::abs(k) < 1e-9) {
        return 0.0;
      }
      // The centre of curvature lies at p + N / k (N the surface normal).
      gp_Vec to_centre = gp_Vec(props.Normal()) / k;
      gp_Dir n = props.Normal();
      if (face.Orientation() == TopAbs_REVERSED) {
        n.Reverse();
      }
      if (to_centre.Dot(gp_Vec(n)) >= 0.0) {
        return 0.0;
      }
      radii.push_back(1.0 / std::abs(k));
    }
  }
  const auto [lo, hi] = std::minmax_element(radii.begin(), radii.end());
  if (*hi - *lo > 1e-2 * *hi) {
    return 0.0;
  }
  const double guess = 0.5 * (*lo + *hi);
  // The support faces: analytic neighbours across smooth edges.
  std::vector<TopoDS_Face> supports;
  for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
    const TopoDS_Edge edge = TopoDS::Edge(ex.Current());
    if (BRep_Tool::Degenerated(edge) || !faces_of_edge.Contains(edge)) {
      continue;
    }
    const TopTools_ListOfShape &faces = faces_of_edge.FindFromKey(edge);
    if (faces.Extent() != 2) {
      continue;
    }
    const TopoDS_Face other = TopoDS::Face(
        faces.First().IsSame(face) ? faces.Last() : faces.First());
    if (other.IsSame(face) || !is_analytic(other)) {
      continue;
    }
    // The spline meets its support only nearly tangent (BRepLib's
    // continuity test calls it C0).
    double t0, t1;
    BRep_Tool::Range(edge, t0, t1);
    gp_Dir n_round, n_other;
    if (!normal_on_edge(edge, face, 0.5 * (t0 + t1), n_round) ||
        !normal_on_edge(edge, other, 0.5 * (t0 + t1), n_other) ||
        n_round.Angle(n_other) > 1e-3) {
      continue;
    }
    supports.push_back(other);
  }
  for (const TopoDS_Face &support : supports) {
    if (!support.IsSame(supports.front())) {
      return guess;
    }
  }
  return 0.0;
}

// True if `hollow` is one valid solid with less volume than `part`. An
// offset that left the part unchanged differs from it only by noise.
bool is_hollow_of(const TopoDS_Shape &hollow, const TopoDS_Shape &part) {
  TopTools_IndexedMapOfShape solids;
  TopExp::MapShapes(hollow, TopAbs_SOLID, solids);
  if (solids.Extent() != 1 || !analyzed_valid(hollow)) {
    return false;
  }
  GProp_GProps a;
  GProp_GProps b;
  BRepGProp::VolumeProperties(hollow, a);
  BRepGProp::VolumeProperties(part, b);
  return a.Mass() > 0.0 && a.Mass() < b.Mass() * (1.0 - 1e-6);
}

// How far a spline round may lie off the true round it stands for (5e-4 for
// an R3 blend between two cylinders).
constexpr double kSplineRoundOff = 1e-3;

// True if a face of `hollow` that does not touch a kept face of `part` (an
// inner face of the shell) comes closer to a kept face than `thickness`. The
// offset without the full intersection can drop the step of the cavity under
// a recess floor and leave a wall thinner than asked. `slack` is how far a
// kept face may lie off the surface it stands for (a spline round off the
// true round).
bool has_thin_wall(const TopoDS_Shape &hollow, const TopoDS_Shape &part,
                   const TopTools_ListOfShape &open, double thickness,
                   double slack = 0.0) {
  TopTools_IndexedMapOfShape open_map;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    open_map.Add(it.Value());
  }
  TopTools_IndexedMapOfShape part_faces;
  TopExp::MapShapes(part, TopAbs_FACE, part_faces);
  BRep_Builder builder;
  TopoDS_Compound kept;
  builder.MakeCompound(kept);
  for (int i = 1; i <= part_faces.Extent(); ++i) {
    if (!open_map.Contains(part_faces(i))) {
      builder.Add(kept, part_faces(i));
    }
  }
  const double t = std::abs(thickness);
  TopTools_IndexedMapOfShape hollow_faces;
  TopExp::MapShapes(hollow, TopAbs_FACE, hollow_faces);
  for (int i = 1; i <= hollow_faces.Extent(); ++i) {
    const TopoDS_Shape &face = hollow_faces(i);
    if (part_faces.Contains(face)) {
      continue;
    }
    BRepExtrema_DistShapeShape dist(face, kept);
    if (!dist.IsDone()) {
      continue;
    }
    const double d = dist.Value();
    if (d > 1e-4 * t + slack && d < t * (1.0 - 1e-4) - slack) {
      return true;
    }
  }
  return false;
}

// True if no two faces of `s` touch with the same normal. The full offset
// intersection builds a shell through such a contact only approximately (a
// round tangent to a rim from inside comes out off by 3e-5 of its volume).
bool without_tangent_contact(const Shape &s) {
  try {
    return tangent_contacts(s, true).empty();
  } catch (...) {
    return false;
  }
}

double edge_length(const TopoDS_Edge &edge) {
  GProp_GProps props;
  BRepGProp::LinearProperties(edge, props);
  return props.Mass();
}

gp_Pnt edge_middle(const TopoDS_Edge &edge) {
  BRepAdaptor_Curve curve(edge);
  return curve.Value(0.5 * (curve.FirstParameter() + curve.LastParameter()));
}

// The radius R of the spline rounds of `part`, removed in `sharp`: the R at
// which rounding the sharp edges again gives back the volume of `part`. Each
// sharp edge has its radius (a first guess for a blend) and whether it is a
// blend. All blends must have one radius (their guesses agree to 2%); the
// other rounds keep theirs. Throws when no R reproduces the part.
double solve_blend_radius(
    const Shape &part, const Shape &sharp,
    const std::vector<std::tuple<TopoDS_Edge, double, bool>> &edges) {
  double lo = std::numeric_limits<double>::max();
  double hi = 0.0;
  for (const auto &[edge, radius, blend] : edges) {
    if (blend) {
      lo = std::min(lo, radius);
      hi = std::max(hi, radius);
    }
  }
  if (hi == 0.0 || hi - lo > 2e-2 * hi) {
    throw std::runtime_error("the spline rounds have different radii");
  }
  const double target = precise_volume(part.shape);
  auto f = [&](double r) {
    shell_fillet_checkpoint();
    BRepFilletAPI_MakeFillet mk(sharp.shape);
    for (const auto &[edge, radius, blend] : edges) {
      mk.Add(blend ? r : radius, edge);
    }
    mk.Build();
    if (!mk.IsDone()) {
      throw std::runtime_error("the sharp part could not be rounded again");
    }
    return precise_volume(mk.Shape()) - target;
  };
  const double guess = 0.5 * (lo + hi);
  double r0 = guess;
  double r1 = guess * (1.0 + 1e-3);
  double f0 = f(r0);
  double f1 = f(r1);
  for (int i = 0; i < 30 && std::abs(r1 - r0) > 1e-12 * guess; ++i) {
    if (f1 == f0) {
      break;
    }
    const double r2 = r1 - f1 * (r1 - r0) / (f1 - f0);
    r0 = r1;
    f0 = f1;
    r1 = r2;
    f1 = f(r1);
  }
  if (std::abs(f1) > 1e-9 * target || std::abs(r1 - guess) > 2e-2 * guess) {
    throw std::runtime_error("no radius rounds the sharp part back to the part");
  }
  return r1;
}

// The shell of a part whose convex rounds are not larger than the wall: the
// inward offset of such a round collapses, so BRepOffsetAPI_MakeThickSolid
// fails. The rounds (cylinders, tori, spheres and spline blends) are removed
// (their neighbours extended to sharp edges), the sharp part is shelled
// (sharp inner corners, as a CAD system makes them) and the outer sharp
// edges are rounded again with the same radii. With `larger`, the spline
// rounds larger than the wall are removed too, and the inner sharp edge under such
// a round R gets the round R − t, the offset of the outer round.
// `blended`, if given, is set when spline rounds were removed and remade.
// Returns null when the part has no such round; throws when a step fails.
std::unique_ptr<Shape> shell_without_small_rounds(
    const Shape &s, const TopTools_ListOfShape &open, double thickness,
    rust::Str tag, bool larger = false, bool *blended = nullptr) {
  TopTools_IndexedMapOfShape open_map;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    open_map.Add(it.Value());
  }
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                      faces_of_edge);
  TopTools_IndexedMapOfShape all_faces;
  TopExp::MapShapes(s.shape, TopAbs_FACE, all_faces);
  struct Round {
    TopoDS_Face face;
    double radius; // approximate for a blend
    bool blend;
  };
  std::vector<Round> rounds;
  bool has_blend = false;
  for (int i = 1; i <= all_faces.Extent(); ++i) {
    const TopoDS_Face face = TopoDS::Face(all_faces(i));
    if (open_map.Contains(face)) {
      continue;
    }
    // A cylinder, torus or sphere larger than the wall may be a plain face
    // of the part, not a round; a spline round is a blend by its supports.
    double r = convex_round_radius(face);
    if (r > 0.0) {
      if (r <= thickness + 1e-7) {
        rounds.push_back({face, r, false});
      }
      continue;
    }
    r = spline_round_radius(face, faces_of_edge);
    if (r > 0.0 && (larger || r <= thickness * (1.0 + 1e-2))) {
      rounds.push_back({face, r, true});
      has_blend = true;
    }
  }
  if (rounds.empty() || (larger && !has_blend)) {
    return nullptr;
  }
  if (blended != nullptr) {
    *blended = has_blend;
  }
  BRepAlgoAPI_Defeaturing defeat;
  defeat.SetShape(s.shape);
  for (const Round &round : rounds) {
    defeat.AddFaceToRemove(round.face);
  }
  defeat.SetRunParallel(Standard_False);
  defeat.SetToFillHistory(Standard_True);
  defeat.Build();
  if (!defeat.IsDone() || defeat.HasWarnings()) {
    throw std::runtime_error("BRepAlgoAPI_Defeaturing did not remove the rounds");
  }
  Shape sharp{defeat.Shape(), TagMap()};
  sharp.tags = propagate(defeat, {&s}, sharp.shape);
  // The sharp edges where the rounds were: edges that are no image of an
  // edge of the part.
  TopTools_IndexedMapOfShape images;
  TopTools_IndexedMapOfShape old_edges;
  TopExp::MapShapes(s.shape, TopAbs_EDGE, old_edges);
  for (int i = 1; i <= old_edges.Extent(); ++i) {
    const TopTools_ListOfShape &modified = defeat.Modified(old_edges(i));
    if (!modified.IsEmpty()) {
      for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
        images.Add(m.Value());
      }
    } else if (!defeat.IsDeleted(old_edges(i))) {
      images.Add(old_edges(i));
    }
  }
  struct Sharp {
    TopoDS_Edge edge; // on the sharp part
    gp_Pnt middle;
    double length;
    double radius;
    bool blend;
    std::vector<std::string> tags;
    TopoDS_Shape faces[2];
  };
  std::vector<Sharp> sharp_edges;
  TopTools_IndexedMapOfShape new_edges;
  TopExp::MapShapes(sharp.shape, TopAbs_EDGE, new_edges);
  TopTools_IndexedDataMapOfShapeListOfShape sharp_faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(sharp.shape, TopAbs_EDGE, TopAbs_FACE,
                                      sharp_faces_of_edge);
  for (int i = 1; i <= new_edges.Extent(); ++i) {
    const TopoDS_Edge edge = TopoDS::Edge(new_edges(i));
    if (images.Contains(edge) || BRep_Tool::Degenerated(edge)) {
      continue;
    }
    // The radius and tags of the nearest removed round.
    double best = std::numeric_limits<double>::max();
    const Round *nearest = nullptr;
    for (const Round &round : rounds) {
      BRepExtrema_DistShapeShape dist(edge, round.face);
      if (dist.IsDone() && dist.Value() < best) {
        best = dist.Value();
        nearest = &round;
      }
    }
    if (nearest == nullptr) {
      throw std::runtime_error("no round found for a sharp edge");
    }
    std::vector<std::string> tags;
    if (const std::vector<std::string> *t = s.tags.Seek(nearest->face)) {
      tags = *t;
    }
    const TopTools_ListOfShape &faces = sharp_faces_of_edge.FindFromKey(edge);
    if (faces.Extent() != 2) {
      throw std::runtime_error("a sharp edge has not two faces");
    }
    sharp_edges.push_back({edge,
                           edge_middle(edge),
                           edge_length(edge),
                           nearest->radius,
                           nearest->blend,
                           tags,
                           {faces.First(), faces.Last()}});
  }
  if (sharp_edges.empty()) {
    throw std::runtime_error("the rounds left no sharp edge");
  }
  if (has_blend) {
    const double blend_radius = solve_blend_radius(s, sharp, [&] {
      std::vector<std::tuple<TopoDS_Edge, double, bool>> edges;
      for (const Sharp &e : sharp_edges) {
        edges.emplace_back(e.edge, e.radius, e.blend);
      }
      return edges;
    }());
    for (Sharp &e : sharp_edges) {
      if (e.blend) {
        e.radius = blend_radius;
      }
    }
    // A blend larger than the wall waits for the pass with `larger`.
    if (!larger && blend_radius > thickness * (1.0 + 1e-6)) {
      return nullptr;
    }
  }
  TopTools_ListOfShape sharp_open;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    const TopTools_ListOfShape &modified = defeat.Modified(it.Value());
    if (!modified.IsEmpty()) {
      for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
        sharp_open.Append(m.Value());
      }
    } else if (!defeat.IsDeleted(it.Value())) {
      sharp_open.Append(it.Value());
    }
  }
  if (sharp_open.IsEmpty()) {
    throw std::runtime_error("the open faces were removed with the rounds");
  }
  TopTools_IndexedDataMapOfShapeListOfShape offset_images;
  std::unique_ptr<Shape> hollow = thick_solid(sharp, sharp_open, thickness, tag,
                                              1e-6, false, &offset_images);
  if (!is_hollow_of(hollow->shape, sharp.shape) &&
      without_tangent_contact(sharp)) {
    // A face flush across two steps (see `shell`).
    hollow = thick_solid(sharp, sharp_open, thickness, tag, 1e-6, true,
                         &offset_images);
  }
  // The inner edge under a sharp edge whose round is larger than the wall:
  // the edge that the offset images of its two faces share.
  auto inner_edges = [&](const Sharp &want) {
    std::vector<TopoDS_Edge> out;
    if (want.radius <= thickness * (1.0 + 1e-6)) {
      return out;
    }
    TopTools_IndexedMapOfShape first;
    for (TopTools_ListOfShape::Iterator m(
             offset_images.FindFromKey(want.faces[0]));
         m.More(); m.Next()) {
      TopExp::MapShapes(m.Value(), TopAbs_EDGE, first);
    }
    TopTools_IndexedMapOfShape second;
    for (TopTools_ListOfShape::Iterator m(
             offset_images.FindFromKey(want.faces[1]));
         m.More(); m.Next()) {
      TopExp::MapShapes(m.Value(), TopAbs_EDGE, second);
    }
    for (int i = 1; i <= first.Extent(); ++i) {
      if (second.Contains(first(i)) &&
          !BRep_Tool::Degenerated(TopoDS::Edge(first(i)))) {
        out.push_back(TopoDS::Edge(first(i)));
      }
    }
    if (out.empty()) {
      throw std::runtime_error("no inner edge under a round larger than the wall");
    }
    return out;
  };
  // The same sharp edges on the outside of the hollow part (outer faces keep
  // their place, so their edges keep middle and length).
  TopTools_IndexedMapOfShape hollow_edges;
  TopExp::MapShapes(hollow->shape, TopAbs_EDGE, hollow_edges);
  BRepFilletAPI_MakeFillet mk(hollow->shape);
  std::vector<std::pair<TopoDS_Edge, const Sharp *>> picked;
  for (const Sharp &want : sharp_edges) {
    const double tol = 1e-6 * std::max(1.0, want.length);
    const TopoDS_Edge *found = nullptr;
    for (int i = 1; i <= hollow_edges.Extent(); ++i) {
      const TopoDS_Edge &edge = TopoDS::Edge(hollow_edges(i));
      if (BRep_Tool::Degenerated(edge) ||
          std::abs(edge_length(edge) - want.length) > tol ||
          edge_middle(edge).Distance(want.middle) > tol) {
        continue;
      }
      found = &edge;
      break;
    }
    if (found == nullptr) {
      throw std::runtime_error("a sharp edge is gone after the shell");
    }
    mk.Add(want.radius, *found);
    picked.emplace_back(*found, &want);
  }
  std::vector<TopoDS_Edge> inner;
  for (const Sharp &want : sharp_edges) {
    for (const TopoDS_Edge &edge : inner_edges(want)) {
      mk.Add(want.radius - thickness, edge);
      inner.push_back(edge);
    }
  }
  mk.Build();
  if (!mk.IsDone()) {
    throw std::runtime_error("the rounds could not be made again on the shell");
  }
  auto out = std::make_unique<Shape>(Shape{mk.Shape(), TagMap()});
  out->tags = propagate(mk, {hollow.get()}, out->shape);
  TopTools_IndexedMapOfShape present;
  TopExp::MapShapes(out->shape, TopAbs_FACE, present);
  auto tag_generated = [&](const TopoDS_Shape &from,
                           const std::vector<std::string> &tags) {
    const TopTools_ListOfShape &generated = mk.Generated(from);
    for (TopTools_ListOfShape::Iterator g(generated); g.More(); g.Next()) {
      const TopoDS_Shape &face = g.Value();
      if (face.ShapeType() != TopAbs_FACE || !present.Contains(face)) {
        continue;
      }
      add_tags(out->tags, face, tags);
      TopTools_IndexedMapOfShape face_edges;
      TopExp::MapShapes(face, TopAbs_EDGE, face_edges);
      for (int i = 1; i <= face_edges.Extent(); ++i) {
        add_tags(out->tags, face_edges(i), tags);
      }
    }
  };
  for (const auto &pick : picked) {
    if (pick.second->tags.empty()) {
      continue;
    }
    tag_generated(pick.first, pick.second->tags);
    TopTools_IndexedMapOfShape vertices;
    TopExp::MapShapes(pick.first, TopAbs_VERTEX, vertices);
    for (int i = 1; i <= vertices.Extent(); ++i) {
      tag_generated(vertices(i), pick.second->tags);
    }
  }
  if (!tag.empty()) {
    const std::vector<std::string> inner_tags{std::string(tag)};
    for (const TopoDS_Edge &edge : inner) {
      tag_generated(edge, inner_tags);
      TopTools_IndexedMapOfShape vertices;
      TopExp::MapShapes(edge, TopAbs_VERTEX, vertices);
      for (int i = 1; i <= vertices.Extent(); ++i) {
        tag_generated(vertices(i), inner_tags);
      }
    }
  }
  return out;
}

// True if an open face joins a kept face along a smooth (tangent) edge.
bool has_smooth_open_edge(const Shape &s, const TopTools_ListOfShape &open) {
  TopTools_IndexedMapOfShape open_map;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    open_map.Add(it.Value());
  }
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                      faces_of_edge);
  for (int i = 1; i <= faces_of_edge.Extent(); ++i) {
    const TopTools_ListOfShape &faces = faces_of_edge(i);
    if (faces.Extent() != 2) {
      continue;
    }
    const TopoDS_Face a = TopoDS::Face(faces.First());
    const TopoDS_Face b = TopoDS::Face(faces.Last());
    if (open_map.Contains(a) == open_map.Contains(b)) {
      continue;
    }
    if (BRepLib::ContinuityOfFaces(TopoDS::Edge(faces_of_edge.FindKey(i)), a,
                                   b, 1e-5) != GeomAbs_C0) {
      return true;
    }
  }
  return false;
}

// The shell of a part whose open faces are planar and join a kept face
// smoothly: BRepOffsetAPI_MakeThickSolid cannot open such a face. The
// cavity is the inward offset of the closed part, united with a prism of the
// image of each open face run out through the open side; the shell is the
// part minus the cavity. The faces of the cavity carry `tag`.
std::unique_ptr<Shape> shell_by_cavity(const Shape &s,
                                       const TopTools_ListOfShape &open,
                                       double thickness, rust::Str tag) {
  // The inward offset of a convex round r <= t is the sharp corner of its
  // neighbours' offsets, so the offset is taken of the part without them.
  TopTools_IndexedMapOfShape open_map;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    open_map.Add(it.Value());
  }
  TopTools_IndexedMapOfShape all_faces;
  TopExp::MapShapes(s.shape, TopAbs_FACE, all_faces);
  BRepAlgoAPI_Defeaturing defeat;
  defeat.SetShape(s.shape);
  bool small_rounds = false;
  for (int i = 1; i <= all_faces.Extent(); ++i) {
    const TopoDS_Face face = TopoDS::Face(all_faces(i));
    const double r = convex_round_radius(face);
    if (!open_map.Contains(face) && r > 0.0 && r <= thickness + 1e-7) {
      defeat.AddFaceToRemove(face);
      small_rounds = true;
    }
  }
  TopoDS_Shape base = s.shape;
  if (small_rounds) {
    defeat.SetRunParallel(Standard_False);
    defeat.Build();
    if (!defeat.IsDone() || defeat.HasWarnings()) {
      throw std::runtime_error(
          "BRepAlgoAPI_Defeaturing did not remove the rounds");
    }
    base = defeat.Shape();
  }
  BRepOffsetAPI_MakeOffsetShape off;
  off.PerformByJoin(base, -thickness, 1e-6, BRepOffset_Skin, Standard_False,
                    Standard_False, GeomAbs_Arc);
  if (!off.IsDone()) {
    throw std::runtime_error("the inward offset of the part failed");
  }
  // The offset of a solid comes as a solid or as its closed shell.
  TopoDS_Shape inner = off.Shape();
  if (inner.ShapeType() == TopAbs_SHELL) {
    BRepBuilderAPI_MakeSolid solid(TopoDS::Shell(inner));
    if (!solid.IsDone()) {
      throw std::runtime_error("the inward offset is not a closed shell");
    }
    TopoDS_Solid made = solid.Solid();
    BRepLib::OrientClosedSolid(made);
    inner = made;
  }
  TopTools_IndexedMapOfShape inner_solids;
  TopExp::MapShapes(inner, TopAbs_SOLID, inner_solids);
  if (inner_solids.Extent() != 1) {
    throw std::runtime_error("the inward offset is not one solid");
  }
  TopTools_ListOfShape tools;
  tools.Append(inner);
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    const TopoDS_Face face = TopoDS::Face(it.Value());
    BRepAdaptor_Surface surf(face);
    if (surf.GetType() != GeomAbs_Plane) {
      throw std::runtime_error("an open face is not planar");
    }
    gp_Dir n = surf.Plane().Axis().Direction();
    if (face.Orientation() == TopAbs_REVERSED) {
      n.Reverse();
    }
    // The image of the open face: the faces of the offset on its plane moved
    // inward by the thickness, facing the same way, that overlap the open face
    // when moved back (a kept face on the same plane has its own image).
    const gp_Pln plane = surf.Plane();
    const gp_Pnt on_image =
        plane.Location().Translated(gp_Vec(n) * -thickness);
    TopTools_IndexedMapOfShape inner_faces;
    TopExp::MapShapes(inner, TopAbs_FACE, inner_faces);
    int images = 0;
    for (int i = 1; i <= inner_faces.Extent(); ++i) {
      const TopoDS_Face image = TopoDS::Face(inner_faces(i));
      BRepAdaptor_Surface isurf(image);
      if (isurf.GetType() != GeomAbs_Plane) {
        continue;
      }
      gp_Dir in = isurf.Plane().Axis().Direction();
      if (image.Orientation() == TopAbs_REVERSED) {
        in.Reverse();
      }
      if (in.Angle(n) > 1e-7 ||
          isurf.Plane().Distance(on_image) > 1e-6 * std::max(1.0, thickness)) {
        continue;
      }
      gp_Trsf back;
      back.SetTranslation(gp_Vec(n) * thickness);
      BRepAlgoAPI_Common overlap(
          BRepBuilderAPI_Transform(image, back, Standard_True).Shape(), face);
      if (!overlap.IsDone() || overlap.HasErrors()) {
        throw std::runtime_error("the overlap of an open face failed");
      }
      GProp_GProps common_area;
      BRepGProp::SurfaceProperties(overlap.Shape(), common_area);
      GProp_GProps open_area;
      BRepGProp::SurfaceProperties(face, open_area);
      if (common_area.Mass() <= 1e-6 * open_area.Mass()) {
        continue;
      }
      ++images;
      BRepPrimAPI_MakePrism prism(image, gp_Vec(n) * (2.0 * thickness));
      if (!prism.IsDone()) {
        throw std::runtime_error("the prism of an open face failed");
      }
      tools.Append(prism.Shape());
    }
    if (images == 0) {
      throw std::runtime_error("an open face has no inward offset");
    }
  }
  TopTools_ListOfShape args;
  args.Append(s.shape);
  BRepAlgoAPI_Cut cut;
  cut.SetArguments(args);
  cut.SetTools(tools);
  cut.SetRunParallel(Standard_False);
  cut.Build();
  if (!cut.IsDone() || cut.HasErrors()) {
    throw std::runtime_error("the cavity cut failed");
  }
  auto out = std::make_unique<Shape>(Shape{cut.Shape(), TagMap()});
  out->tags = propagate(cut, {&s}, out->shape);
  tag_new_faces(cut, s, *out, tag);
  return out;
}

// Outward normal of a planar face, or false if the face is not planar.
bool plane_normal(const TopoDS_Face &face, gp_Pln &plane, gp_Dir &normal) {
  BRepAdaptor_Surface surf(face);
  if (surf.GetType() != GeomAbs_Plane) {
    return false;
  }
  plane = surf.Plane();
  normal = plane.Axis().Direction();
  if (face.Orientation() == TopAbs_REVERSED) {
    normal.Reverse();
  }
  return true;
}

// The faces of every recess of `s` whose planar floor lies exactly
// `thickness` under a kept planar face facing the same way: the floor and
// the walls that rise from it at a concave edge and join it to that face.
TopTools_IndexedMapOfShape wall_deep_recesses(
    const Shape &s, const TopTools_IndexedMapOfShape &open_map,
    double thickness) {
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                      faces_of_edge);
  // The faces next to `face`; with `concave_only`, only those that meet it at
  // a concave edge (a recess wall meets its floor so, an outer wall does not).
  auto neighbours = [&](const TopoDS_Shape &face, bool concave_only) {
    TopTools_IndexedMapOfShape out;
    TopTools_IndexedMapOfShape edges;
    TopExp::MapShapes(face, TopAbs_EDGE, edges);
    for (int i = 1; i <= edges.Extent(); ++i) {
      const TopTools_ListOfShape *faces = faces_of_edge.Seek(edges(i));
      if (faces == nullptr) {
        continue;
      }
      for (TopTools_ListOfShape::Iterator it(*faces); it.More(); it.Next()) {
        if (it.Value().IsSame(face)) {
          continue;
        }
        if (concave_only) {
          if (faces->Extent() != 2 ||
              BRep_Tool::Degenerated(TopoDS::Edge(edges(i)))) {
            continue;
          }
          try {
            if (ChFi3d::DefineConnectType(
                    TopoDS::Edge(edges(i)), TopoDS::Face(faces->First()),
                    TopoDS::Face(faces->Last()), 1e-6,
                    Standard_True) != ChFiDS_Concave) {
              continue;
            }
          } catch (const Standard_Failure &) {
            continue;
          }
        }
        out.Add(it.Value());
      }
    }
    return out;
  };
  TopTools_IndexedMapOfShape all;
  TopExp::MapShapes(s.shape, TopAbs_FACE, all);
  TopTools_IndexedMapOfShape recess;
  const double tol = 1e-7 * std::max(1.0, thickness);
  for (int i = 1; i <= all.Extent(); ++i) {
    gp_Pln floor_plane;
    gp_Dir floor_n;
    if (open_map.Contains(all(i)) ||
        !plane_normal(TopoDS::Face(all(i)), floor_plane, floor_n)) {
      continue;
    }
    const TopTools_IndexedMapOfShape walls = neighbours(all(i), true);
    for (int j = 1; j <= all.Extent(); ++j) {
      gp_Pln top_plane;
      gp_Dir top_n;
      if (j == i || open_map.Contains(all(j)) ||
          !plane_normal(TopoDS::Face(all(j)), top_plane, top_n) ||
          top_n.Angle(floor_n) > 1e-9) {
        continue;
      }
      // The top lies `thickness` above the floor along their normal.
      const gp_Vec rise(floor_plane.Location(), top_plane.Location());
      if (std::abs(rise.Dot(gp_Vec(floor_n)) - thickness) > tol) {
        continue;
      }
      TopTools_IndexedMapOfShape joining;
      for (int k = 1; k <= walls.Extent(); ++k) {
        if (neighbours(walls(k), false).Contains(all(j))) {
          joining.Add(walls(k));
        }
      }
      if (joining.IsEmpty()) {
        continue;
      }
      recess.Add(all(i));
      for (int k = 1; k <= joining.Extent(); ++k) {
        recess.Add(joining(k));
      }
    }
  }
  return recess;
}

// The shell of a part with a recess as deep as the wall: the recess floor
// lies on the cavity top, and the offset drops the floor's image (a wall of
// zero). With F the part without the recesses, R = F - part and D = R grown
// by the thickness, the cavity of the part is the cavity of F minus D, so
// the shell is (shell of F - R) + (part ∩ D). Returns null when the part has
// no such recess; throws when a step fails.
std::unique_ptr<Shape> shell_past_deep_recesses(const Shape &s,
                                                const TopTools_ListOfShape &open,
                                                double thickness,
                                                rust::Str tag) {
  TopTools_IndexedMapOfShape open_map;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    open_map.Add(it.Value());
  }
  const TopTools_IndexedMapOfShape recess =
      wall_deep_recesses(s, open_map, thickness);
  if (recess.IsEmpty()) {
    return nullptr;
  }
  BRepAlgoAPI_Defeaturing defeat;
  defeat.SetShape(s.shape);
  for (int i = 1; i <= recess.Extent(); ++i) {
    defeat.AddFaceToRemove(recess(i));
  }
  defeat.SetRunParallel(Standard_False);
  defeat.SetToFillHistory(Standard_True);
  defeat.Build();
  if (!defeat.IsDone() || defeat.HasWarnings()) {
    throw std::runtime_error("BRepAlgoAPI_Defeaturing did not fill the recesses");
  }
  Shape filled{defeat.Shape(), TagMap()};
  filled.tags = propagate(defeat, {&s}, filled.shape);
  TopTools_ListOfShape filled_open;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    const TopTools_ListOfShape &modified = defeat.Modified(it.Value());
    if (!modified.IsEmpty()) {
      for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
        filled_open.Append(m.Value());
      }
    } else if (!defeat.IsDeleted(it.Value())) {
      filled_open.Append(it.Value());
    }
  }
  if (filled_open.IsEmpty()) {
    throw std::runtime_error("the open faces were removed with the recesses");
  }
  std::unique_ptr<Shape> hollow = thick_solid(filled, filled_open, thickness, tag);
  if (!is_hollow_of(hollow->shape, filled.shape)) {
    throw std::runtime_error("the part without the recesses did not shell");
  }
  BRepAlgoAPI_Cut removed(filled.shape, s.shape);
  if (!removed.IsDone() || removed.HasErrors()) {
    throw std::runtime_error("the recess volume could not be found");
  }
  // Each recess grown on its own: the offset takes one solid.
  TopTools_ListOfShape grown;
  TopTools_IndexedMapOfShape recess_solids;
  TopExp::MapShapes(removed.Shape(), TopAbs_SOLID, recess_solids);
  for (int i = 1; i <= recess_solids.Extent(); ++i) {
    BRepOffsetAPI_MakeOffsetShape grow;
    grow.PerformByJoin(recess_solids(i), thickness, 1e-6, BRepOffset_Skin,
                       Standard_False, Standard_False, GeomAbs_Arc);
    if (!grow.IsDone()) {
      throw std::runtime_error("the grown recess volume failed");
    }
    TopoDS_Shape one = grow.Shape();
    if (one.ShapeType() == TopAbs_SHELL) {
      BRepBuilderAPI_MakeSolid solid(TopoDS::Shell(one));
      if (!solid.IsDone()) {
        throw std::runtime_error("the grown recess volume is not closed");
      }
      TopoDS_Solid made = solid.Solid();
      BRepLib::OrientClosedSolid(made);
      one = made;
    }
    grown.Append(one);
  }
  if (grown.IsEmpty()) {
    throw std::runtime_error("the recesses hold no volume");
  }
  BRepAlgoAPI_Cut opened(hollow->shape, removed.Shape());
  if (!opened.IsDone() || opened.HasErrors()) {
    throw std::runtime_error("the recesses could not be cut from the shell");
  }
  Shape cut{opened.Shape(), TagMap()};
  cut.tags = propagate(opened, {hollow.get()}, cut.shape);
  // The tools act as one group: the part inside any grown recess.
  TopTools_ListOfShape part_arg;
  part_arg.Append(s.shape);
  BRepAlgoAPI_Common close_by;
  close_by.SetArguments(part_arg);
  close_by.SetTools(grown);
  close_by.SetRunParallel(Standard_False);
  close_by.Build();
  if (!close_by.IsDone() || close_by.HasErrors()) {
    throw std::runtime_error("the walls around the recesses failed");
  }
  Shape around{close_by.Shape(), TagMap()};
  around.tags = propagate(close_by, {&s}, around.shape);
  TopTools_ListOfShape args;
  args.Append(cut.shape);
  TopTools_ListOfShape tools;
  tools.Append(around.shape);
  BRepAlgoAPI_Fuse fuse;
  fuse.SetArguments(args);
  fuse.SetTools(tools);
  fuse.SetRunParallel(Standard_False);
  fuse.Build();
  if (!fuse.IsDone() || fuse.HasErrors()) {
    throw std::runtime_error("the walls around the recesses did not fuse");
  }
  fuse.SimplifyResult();
  auto out = std::make_unique<Shape>(Shape{fuse.Shape(), TagMap()});
  out->tags = propagate(fuse, {&cut, &around}, out->shape);
  // A face off the kept faces of the part is a face of the cavity.
  if (!tag.empty()) {
    BRep_Builder builder;
    TopoDS_Compound kept;
    builder.MakeCompound(kept);
    TopTools_IndexedMapOfShape part_faces;
    TopExp::MapShapes(s.shape, TopAbs_FACE, part_faces);
    for (int i = 1; i <= part_faces.Extent(); ++i) {
      if (!open_map.Contains(part_faces(i))) {
        builder.Add(kept, part_faces(i));
      }
    }
    const std::vector<std::string> tags{std::string(tag)};
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(out->shape, TopAbs_FACE, faces);
    for (int i = 1; i <= faces.Extent(); ++i) {
      BRepExtrema_DistShapeShape dist(faces(i), kept);
      if (!dist.IsDone() || dist.Value() < 0.5 * thickness) {
        continue;
      }
      add_tags(out->tags, faces(i), tags);
      TopTools_IndexedMapOfShape face_edges;
      TopExp::MapShapes(faces(i), TopAbs_EDGE, face_edges);
      for (int j = 1; j <= face_edges.Extent(); ++j) {
        add_tags(out->tags, face_edges(j), tags);
      }
    }
  }
  return out;
}

// The images of `x` in the result of `algo` (`x` itself if the algorithm
// left it unchanged), added to `out`.
template <typename Algo>
void add_images(Algo &algo, const TopoDS_Shape &x,
                TopTools_IndexedMapOfShape &out) {
  if (algo.IsDeleted(x)) {
    return;
  }
  const TopTools_ListOfShape &modified = algo.Modified(x);
  if (modified.IsEmpty()) {
    out.Add(x);
    return;
  }
  for (TopTools_ListOfShape::Iterator m(modified); m.More(); m.Next()) {
    out.Add(m.Value());
  }
}

// True if a kept face of `s` meets the open face `face` at an angle other
// than 90° (a slope that runs down to it).
bool has_slanted_kept_neighbour(const Shape &s, const TopoDS_Face &face,
                                const TopTools_IndexedMapOfShape &open_map) {
  BRepAdaptor_Surface surf(face);
  if (surf.GetType() != GeomAbs_Plane) {
    return false;
  }
  const gp_Dir n = face_normal(face);
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                      faces_of_edge);
  TopTools_IndexedMapOfShape edges;
  TopExp::MapShapes(face, TopAbs_EDGE, edges);
  for (int i = 1; i <= edges.Extent(); ++i) {
    const TopoDS_Edge edge = TopoDS::Edge(edges(i));
    const TopTools_ListOfShape *faces = faces_of_edge.Seek(edge);
    if (faces == nullptr || BRep_Tool::Degenerated(edge)) {
      continue;
    }
    const gp_Pnt middle = edge_middle(edge);
    for (TopTools_ListOfShape::Iterator f(*faces); f.More(); f.Next()) {
      if (f.Value().IsSame(face) || open_map.Contains(f.Value())) {
        continue;
      }
      const TopoDS_Face other = TopoDS::Face(f.Value());
      GeomAPI_ProjectPointOnSurf proj(middle, BRep_Tool::Surface(other));
      if (!proj.IsDone() || proj.NbPoints() == 0) {
        continue;
      }
      double u = 0.0;
      double v = 0.0;
      proj.LowerDistanceParameters(u, v);
      BRepLProp_SLProps props(BRepAdaptor_Surface(other), u, v, 1, 1e-9);
      if (props.IsNormalDefined() &&
          std::abs(gp_Vec(props.Normal()).Dot(gp_Vec(n))) > 1e-6) {
        return true;
      }
    }
  }
  return false;
}

// The shell of `s` with the planar open face `face` run out: the part is
// extended by a prism of the face along its outward normal, the extended
// part is shelled with the prism's end open, and the material in front of
// the face's plane is cut off again. The prism's side faces stand at right
// angles on the face, so inside the part they are never nearer than the
// kept faces at the face's edges: the cavity in the part is the cavity of
// the part itself. A slope that runs down to the open face then meets the
// prism's side at an edge the offset can follow. Returns null when the part
// does not lie behind the face's plane or the prism touches it elsewhere;
// throws when a step fails.
std::unique_ptr<Shape> shell_by_extended_face(const Shape &s,
                                              const TopTools_ListOfShape &open,
                                              const TopoDS_Face &face,
                                              double thickness, rust::Str tag) {
  BRepAdaptor_Surface surf(face);
  if (surf.GetType() != GeomAbs_Plane) {
    return nullptr;
  }
  const gp_Dir n = face_normal(face);
  const gp_Pln plane = surf.Plane();
  const gp_Pnt on_plane = plane.Location();
  Bnd_Box bounds;
  BRepBndLib::Add(s.shape, bounds);
  if (bounds.IsVoid()) {
    return nullptr;
  }
  double x0, y0, z0, x1, y1, z1;
  bounds.Get(x0, y0, z0, x1, y1, z1);
  const gp_Pnt lo(x0, y0, z0);
  const gp_Pnt hi(x1, y1, z1);
  const double size = std::max(1.0, lo.Distance(hi));
  GProp_GProps part_props;
  BRepGProp::VolumeProperties(s.shape, part_props);
  const double part_volume = part_props.Mass();
  // A box that holds everything in front of the plane near the part.
  const gp_Pnt centre((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2);
  const double ahead = gp_Vec(on_plane, centre).Dot(gp_Vec(n));
  const gp_Pnt foot = centre.Translated(gp_Vec(n) * -ahead);
  const gp_Dir xd = plane.Position().XDirection();
  const gp_Dir yd = gp_Vec(n).Crossed(gp_Vec(xd));
  const double reach = 2.0 * size + 4.0 * thickness;
  const gp_Pnt corner = foot.Translated(gp_Vec(xd) * -reach)
                            .Translated(gp_Vec(yd) * -reach);
  BRepPrimAPI_MakeBox front_box(gp_Ax2(corner, n, xd), 2.0 * reach,
                                2.0 * reach, reach);
  const TopoDS_Shape front = front_box.Shape();
  BRepAlgoAPI_Common in_front(s.shape, front);
  if (!in_front.IsDone() || in_front.HasErrors()) {
    throw std::runtime_error("the material in front of an open face is unknown");
  }
  GProp_GProps front_props;
  BRepGProp::VolumeProperties(in_front.Shape(), front_props);
  if (front_props.Mass() > 1e-9 * part_volume) {
    return nullptr;
  }
  const double length = 2.0 * thickness;
  BRepPrimAPI_MakePrism prism(face, gp_Vec(n) * length);
  if (!prism.IsDone()) {
    throw std::runtime_error("the prism of an open face failed");
  }
  TopTools_ListOfShape args;
  args.Append(s.shape);
  TopTools_ListOfShape tools;
  tools.Append(prism.Shape());
  BRepAlgoAPI_Fuse fuse;
  fuse.SetArguments(args);
  fuse.SetTools(tools);
  fuse.SetRunParallel(Standard_False);
  fuse.Build();
  if (!fuse.IsDone() || fuse.HasErrors()) {
    throw std::runtime_error("the extension of an open face did not fuse");
  }
  fuse.SimplifyResult();
  Shape extended{fuse.Shape(), TagMap()};
  extended.tags = propagate(fuse, {&s}, extended.shape);
  GProp_GProps extended_props;
  BRepGProp::VolumeProperties(extended.shape, extended_props);
  GProp_GProps face_props;
  BRepGProp::SurfaceProperties(face, face_props);
  const double want = part_volume + face_props.Mass() * length;
  if (std::abs(extended_props.Mass() - want) > 1e-7 * want) {
    return nullptr;
  }
  // Open: the prism's end, the other open faces, and the prism's sides on
  // edges of the face that border only open faces. An image of a kept face
  // stays closed.
  TopTools_IndexedMapOfShape open_map;
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    open_map.Add(it.Value());
  }
  TopTools_IndexedMapOfShape kept_images;
  TopTools_IndexedMapOfShape open_images;
  TopTools_IndexedMapOfShape part_faces;
  TopExp::MapShapes(s.shape, TopAbs_FACE, part_faces);
  for (int i = 1; i <= part_faces.Extent(); ++i) {
    if (part_faces(i).IsSame(face)) {
      continue;
    }
    add_images(fuse, part_faces(i),
               open_map.Contains(part_faces(i)) ? open_images : kept_images);
  }
  add_images(fuse, prism.LastShape(), open_images);
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                      faces_of_edge);
  TopTools_IndexedMapOfShape face_edges;
  TopExp::MapShapes(face, TopAbs_EDGE, face_edges);
  for (int i = 1; i <= face_edges.Extent(); ++i) {
    bool kept_side = false;
    if (const TopTools_ListOfShape *faces = faces_of_edge.Seek(face_edges(i))) {
      for (TopTools_ListOfShape::Iterator f(*faces); f.More(); f.Next()) {
        if (!f.Value().IsSame(face) && !open_map.Contains(f.Value())) {
          kept_side = true;
        }
      }
    }
    const TopTools_ListOfShape &sides = prism.Generated(face_edges(i));
    for (TopTools_ListOfShape::Iterator g(sides); g.More(); g.Next()) {
      if (g.Value().ShapeType() == TopAbs_FACE) {
        add_images(fuse, g.Value(), kept_side ? kept_images : open_images);
      }
    }
  }
  TopTools_ListOfShape extended_open;
  TopTools_IndexedMapOfShape extended_faces;
  TopExp::MapShapes(extended.shape, TopAbs_FACE, extended_faces);
  for (int i = 1; i <= extended_faces.Extent(); ++i) {
    if (open_images.Contains(extended_faces(i)) &&
        !kept_images.Contains(extended_faces(i))) {
      extended_open.Append(extended_faces(i));
    }
  }
  if (extended_open.IsEmpty()) {
    throw std::runtime_error("the extended part has no open face");
  }
  std::unique_ptr<Shape> hollow =
      thick_solid(extended, extended_open, thickness, tag);
  if (!is_hollow_of(hollow->shape, extended.shape)) {
    throw std::runtime_error("the extended part did not shell");
  }
  BRepAlgoAPI_Cut back(hollow->shape, front);
  if (!back.IsDone() || back.HasErrors()) {
    throw std::runtime_error("the extension could not be cut off the shell");
  }
  auto out = std::make_unique<Shape>(Shape{back.Shape(), TagMap()});
  out->tags = propagate(back, {hollow.get()}, out->shape);
  return out;
}

// `face` (on a sphere, holding a pole) on the same sphere with its axis
// turned at right angles to the face's mean direction, so that both poles
// and the seam lie off the face. The boundary edges are kept (they get a
// pcurve on the new surface); the seam and the pole's degenerated edge go.
// A null face when the face spans too much of the sphere for that.
TopoDS_Face face_off_the_poles(const TopoDS_Face &face) {
  BRepAdaptor_Surface surf(face);
  const gp_Sphere sphere = surf.Sphere();
  const gp_Pnt centre = sphere.Location();
  const double radius = sphere.Radius();
  GProp_GProps props;
  BRepGProp::SurfaceProperties(face, props);
  const gp_Vec to_middle(centre, props.CentreOfMass());
  if (to_middle.Magnitude() < 1e-6 * radius) {
    return TopoDS_Face();
  }
  const gp_Dir mean(to_middle);
  // The face's boundary (sampled along each edge) lies within 80° of its mean
  // direction: no pole comes near it.
  for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
    const TopoDS_Edge edge = TopoDS::Edge(e.Current());
    if (BRep_Tool::Degenerated(edge)) {
      continue;
    }
    const BRepAdaptor_Curve curve(edge);
    const double a = curve.FirstParameter();
    const double b = curve.LastParameter();
    for (int k = 0; k <= 16; ++k) {
      const gp_Vec to(centre, curve.Value(a + (b - a) * k / 16.0));
      if (to.Magnitude() < 1e-9 ||
          to.Angle(gp_Vec(mean)) > 80.0 * M_PI / 180.0) {
        return TopoDS_Face();
      }
    }
  }
  gp_Vec side = gp_Vec(mean).Crossed(gp_Vec(gp::DZ()));
  if (side.Magnitude() < 0.5) {
    side = gp_Vec(mean).Crossed(gp_Vec(gp::DX()));
  }
  // Seam (u = 0) opposite the face: the face lies around u = π.
  gp_Ax3 axes(centre, gp_Dir(side), mean.Reversed());
  if (!sphere.Position().Direct()) {
    axes.YReverse();
  }
  Handle(Geom_SphericalSurface) turned = new Geom_SphericalSurface(axes, radius);
  BRep_Builder builder;
  TopoDS_Face out;
  builder.MakeFace(out, turned, Precision::Confusion());
  const TopoDS_Face forward = TopoDS::Face(face.Oriented(TopAbs_FORWARD));
  std::vector<TopoDS_Edge> kept;
  for (TopoDS_Iterator w(forward); w.More(); w.Next()) {
    if (w.Value().ShapeType() != TopAbs_WIRE) {
      continue;
    }
    TopoDS_Wire wire;
    builder.MakeWire(wire);
    int edges = 0;
    for (TopoDS_Iterator e(w.Value()); e.More(); e.Next()) {
      const TopoDS_Edge edge = TopoDS::Edge(e.Value());
      if (BRep_Tool::Degenerated(edge) || BRep_Tool::IsClosed(edge, forward)) {
        continue;
      }
      builder.Add(wire, edge);
      kept.push_back(edge);
      ++edges;
    }
    if (edges > 0) {
      wire.Closed(Standard_True);
      builder.Add(out, wire);
    }
  }
  if (kept.empty()) {
    return TopoDS_Face();
  }
  ShapeFix_Edge fix;
  for (const TopoDS_Edge &edge : kept) {
    fix.FixAddPCurve(edge, out, Standard_False, Precision::Confusion());
    if (fix.Status(ShapeExtend_FAIL)) {
      return TopoDS_Face();
    }
    fix.FixSameParameter(edge);
  }
  out.Orientation(face.Orientation());
  return out;
}

// `s` with every sphere face that holds a pole of its sphere rebuilt by
// face_off_the_poles (the same solid; the offset cannot follow a sphere
// around its pole), and `open` mapped into it. Null when no face holds a pole
// or a rebuilt face does not give back a valid solid of the same volume.
std::unique_ptr<Shape> without_sphere_poles(const Shape &s,
                                            const TopTools_ListOfShape &open,
                                            TopTools_ListOfShape &open_out) {
  BRepBuilderAPI_Copy copy(s.shape, Standard_True);
  Shape copied{copy.Shape(), TagMap()};
  copied.tags = propagate(copy, {&s}, copied.shape);
  BRepTools_ReShape reshape;
  bool changed = false;
  for (TopExp_Explorer ex(copied.shape, TopAbs_FACE); ex.More(); ex.Next()) {
    const TopoDS_Face face = TopoDS::Face(ex.Current());
    if (BRepAdaptor_Surface(face).GetType() != GeomAbs_Sphere) {
      continue;
    }
    bool pole = false;
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
      pole = pole || BRep_Tool::Degenerated(TopoDS::Edge(e.Current()));
    }
    if (!pole) {
      continue;
    }
    const TopoDS_Face turned = face_off_the_poles(face);
    if (turned.IsNull()) {
      return nullptr;
    }
    reshape.Replace(face, turned);
    changed = true;
  }
  if (!changed) {
    return nullptr;
  }
  Handle(BRepTools_History) history = new BRepTools_History;
  auto out = std::make_unique<Shape>(
      Shape{reshape.Apply(copied.shape), TagMap()});
  TopTools_IndexedMapOfShape faces;
  TopExp::MapShapes(copied.shape, TopAbs_FACE, faces);
  for (int i = 1; i <= faces.Extent(); ++i) {
    const TopoDS_Shape image = reshape.Value(faces(i));
    if (!image.IsSame(faces(i))) {
      history->AddModified(faces(i), image);
    }
  }
  ReShapeHistory images{history};
  out->tags = propagate(images, {&copied}, out->shape);
  if (!analyzed_valid(out->shape)) {
    return nullptr;
  }
  GProp_GProps a;
  GProp_GProps b;
  BRepGProp::VolumeProperties(out->shape, a);
  BRepGProp::VolumeProperties(s.shape, b);
  if (std::abs(a.Mass() - b.Mass()) > 1e-7 * std::abs(b.Mass())) {
    return nullptr;
  }
  open_out.Clear();
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    for (TopTools_ListOfShape::Iterator m(copy.Modified(it.Value())); m.More();
         m.Next()) {
      open_out.Append(reshape.Value(m.Value()));
    }
  }
  return out;
}

// `s` with every edge on a periodic curve (a circle) whose parameter range
// starts a whole period or more off [0, period) moved back by those periods,
// its curves on the faces reparametrised to match: the same solid. A boolean
// can leave such an edge, and the offset then cannot build the round along it
// ("Geom_BSplineSurface: Weights values too small"). `open` is mapped into it.
// Null when no edge moved or the result is not a valid solid of the same
// volume.
std::unique_ptr<Shape>
with_edges_in_first_period(const Shape &s, const TopTools_ListOfShape &open,
                           TopTools_ListOfShape &open_out) {
  BRepBuilderAPI_Copy copy(s.shape, Standard_True);
  auto out = std::make_unique<Shape>(Shape{copy.Shape(), TagMap()});
  out->tags = propagate(copy, {&s}, out->shape);
  TopTools_IndexedDataMapOfShapeListOfShape edge_faces;
  TopExp::MapShapesAndAncestors(out->shape, TopAbs_EDGE, TopAbs_FACE,
                                edge_faces);
  BRep_Builder builder;
  bool moved = false;
  for (int i = 1; i <= edge_faces.Extent(); ++i) {
    const TopoDS_Edge edge =
        TopoDS::Edge(edge_faces.FindKey(i).Oriented(TopAbs_FORWARD));
    if (BRep_Tool::Degenerated(edge)) {
      continue;
    }
    double first = 0.0;
    double last = 0.0;
    const Handle(Geom_Curve) curve = BRep_Tool::Curve(edge, first, last);
    if (curve.IsNull() || !curve->IsPeriodic()) {
      continue;
    }
    const double period = curve->Period();
    const double turns = std::floor((first + Precision::PConfusion()) / period);
    if (turns == 0.0) {
      continue;
    }
    const double new_first = first - turns * period;
    const double new_last = last - turns * period;
    const double tol = BRep_Tool::Tolerance(edge);
    // The curves on the faces first (the 3D range still holds), then the range.
    std::vector<std::pair<TopoDS_Face, std::array<Handle(Geom2d_Curve), 2>>>
        on_faces;
    for (TopTools_ListOfShape::Iterator it(edge_faces(i)); it.More();
         it.Next()) {
      const TopoDS_Face face = TopoDS::Face(it.Value());
      bool seen = false;
      for (const auto &entry : on_faces) {
        seen = seen || entry.first.IsSame(face);
      }
      if (seen) {
        continue;
      }
      std::array<Handle(Geom2d_Curve), 2> curves;
      const bool seam = BRep_Tool::IsClosed(edge, face);
      for (int k = 0; k < (seam ? 2 : 1); ++k) {
        const TopoDS_Edge side = TopoDS::Edge(
            edge.Oriented(k == 0 ? TopAbs_FORWARD : TopAbs_REVERSED));
        double a = 0.0;
        double b = 0.0;
        const Handle(Geom2d_Curve) on =
            BRep_Tool::CurveOnSurface(side, face, a, b);
        // Only an edge whose face curves share its 3D range.
        if (on.IsNull() || std::abs(a - first) > Precision::PConfusion() ||
            std::abs(b - last) > Precision::PConfusion()) {
          return nullptr;
        }
        GeomLib::SameRange(Precision::PConfusion(), on, first, last, new_first,
                           new_last, curves[k]);
        if (curves[k].IsNull()) {
          return nullptr;
        }
      }
      on_faces.emplace_back(face, curves);
    }
    for (const auto &entry : on_faces) {
      if (entry.second[1].IsNull()) {
        builder.UpdateEdge(edge, entry.second[0], entry.first, tol);
      } else {
        builder.UpdateEdge(edge, entry.second[0], entry.second[1], entry.first,
                           tol);
      }
    }
    builder.Range(edge, new_first, new_last);
    for (TopExp_Explorer v(edge, TopAbs_VERTEX); v.More(); v.Next()) {
      const TopoDS_Vertex vertex = TopoDS::Vertex(v.Current());
      // Only the end vertices; an inner vertex is not moved.
      if (vertex.Orientation() != TopAbs_FORWARD &&
          vertex.Orientation() != TopAbs_REVERSED) {
        return nullptr;
      }
      builder.UpdateVertex(
          vertex, vertex.Orientation() == TopAbs_FORWARD ? new_first : new_last,
          edge, BRep_Tool::Tolerance(vertex));
    }
    moved = true;
  }
  if (!moved || !analyzed_valid(out->shape)) {
    return nullptr;
  }
  GProp_GProps a;
  GProp_GProps b;
  BRepGProp::VolumeProperties(out->shape, a);
  BRepGProp::VolumeProperties(s.shape, b);
  if (std::abs(a.Mass() - b.Mass()) > 1e-7 * std::abs(b.Mass())) {
    return nullptr;
  }
  open_out.Clear();
  for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
    for (TopTools_ListOfShape::Iterator m(copy.Modified(it.Value())); m.More();
         m.Next()) {
      open_out.Append(m.Value());
    }
  }
  return out;
}

} // namespace

std::unique_ptr<Shape> shell(const Shape &s,
                             rust::Slice<const std::size_t> faces,
                             double thickness, rust::Str tag) {
  // The fallbacks build fillets (see edge_feature_mutex).
  const std::lock_guard<std::mutex> lock(edge_feature_mutex);
  return guarded_op("shell", [&]() -> std::unique_ptr<Shape> {
    TopTools_IndexedMapOfShape all;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all);
    TopTools_ListOfShape open;
    for (std::size_t index : faces) {
      if (index >= static_cast<std::size_t>(all.Extent())) {
        throw std::runtime_error("face index out of range");
      }
      open.Append(all(static_cast<int>(index) + 1));
    }
    auto plain_checked = [](std::unique_ptr<Shape> hollow) {
      hollow->self_check_skipped = reject_self_intersection(
          hollow->shape, "shelled solid",
          "inner walls of the offset cross each other. The thickness is "
          "likely larger than a local radius or the gap between two faces; "
          "use a smaller thickness.",
          SHELL_OFFSET_CHECK_S);
      return hollow;
    };
    // A recess as deep as the wall makes the offset drop the image of its
    // floor: a wall of zero that touches itself.
    auto checked = [&](std::unique_ptr<Shape> hollow) {
      try {
        return plain_checked(std::move(hollow));
      } catch (const UserError &) {
        const std::exception_ptr crossing = std::current_exception();
        std::unique_ptr<Shape> past;
        try {
          past = shell_past_deep_recesses(s, open, thickness, tag);
        } catch (...) {
        }
        if (past && is_hollow_of(past->shape, s.shape)) {
          return plain_checked(std::move(past));
        }
        std::rethrow_exception(crossing);
      }
    };
    std::unique_ptr<Shape> first;
    std::exception_ptr failure;
    try {
      first = thick_solid(s, open, thickness, tag);
    } catch (...) {
      failure = std::current_exception();
    }
    const bool first_hollow = first && is_hollow_of(first->shape, s.shape);
    if (first_hollow && !has_thin_wall(first->shape, s.shape, open, thickness)) {
      return checked(std::move(first));
    }
    // A looser offset tolerance joins faces that meet at a drafted corner (a drafted
    // plane and a drafted cone) where 1e-6 gives invalid walls.
    std::unique_ptr<Shape> loose;
    if (!first_hollow) {
      try {
        loose = thick_solid(s, open, thickness, tag, 1e-4);
      } catch (...) {
      }
    }
    if (loose && is_hollow_of(loose->shape, s.shape)) {
      return checked(std::move(loose));
    }
    // A face that is flush across two steps of a part (an L-shaped back face)
    // has offset neighbours that are not its neighbours on the part; without
    // the full intersection OCCT returns the part unchanged, or leaves a thin
    // wall under a recess floor.
    std::unique_ptr<Shape> crossed;
    if (without_tangent_contact(s)) {
      try {
        crossed = thick_solid(s, open, thickness, tag, 1e-6, true);
      } catch (...) {
      }
    }
    if (crossed && is_hollow_of(crossed->shape, s.shape) &&
        (!first_hollow ||
         !has_thin_wall(crossed->shape, s.shape, open, thickness))) {
      return checked(std::move(crossed));
    }
    if (first_hollow) {
      return checked(std::move(first));
    }
    // A failure of the fallback keeps the shell's own result or error.
    // A spline round lies only near the true round, so its result also gets
    // the thin-wall guard. Without a spline round it is left out: the sharp
    // inner corners under cylinder and torus rounds can come slightly nearer
    // a kept face where a round ends on it (3.91 at t = 4).
    std::unique_ptr<Shape> other;
    bool blended = false;
    try {
      other = shell_without_small_rounds(s, open, thickness, tag, false,
                                         &blended);
    } catch (...) {
    }
    if (other && is_hollow_of(other->shape, s.shape) &&
        (!blended || !has_thin_wall(other->shape, s.shape, open, thickness,
                                    kSplineRoundOff))) {
      return checked(std::move(other));
    }
    if (has_smooth_open_edge(s, open)) {
      std::unique_ptr<Shape> cavity;
      try {
        cavity = shell_by_cavity(s, open, thickness, tag);
      } catch (...) {
      }
      if (cavity && is_hollow_of(cavity->shape, s.shape)) {
        return checked(std::move(cavity));
      }
    }
    // A step or a recess as deep as the wall can also make the offset stop or
    // return the part unchanged.
    std::unique_ptr<Shape> past;
    try {
      past = shell_past_deep_recesses(s, open, thickness, tag);
    } catch (...) {
    }
    if (past && is_hollow_of(past->shape, s.shape)) {
      return plain_checked(std::move(past));
    }
    // An open face that a slope runs down to: the offset cannot end the slope
    // on it, so the face is run out first. Faces with such a slope go first.
    {
      TopTools_IndexedMapOfShape open_map;
      for (TopTools_ListOfShape::Iterator it(open); it.More(); it.Next()) {
        open_map.Add(it.Value());
      }
      std::vector<TopoDS_Face> order;
      for (int pass = 0; pass < 2; ++pass) {
        for (int i = 1; i <= open_map.Extent(); ++i) {
          const TopoDS_Face face = TopoDS::Face(open_map(i));
          if (has_slanted_kept_neighbour(s, face, open_map) == (pass == 0)) {
            order.push_back(face);
          }
        }
      }
      for (const TopoDS_Face &face : order) {
        std::unique_ptr<Shape> run_out;
        try {
          run_out = shell_by_extended_face(s, open, face, thickness, tag);
        } catch (...) {
        }
        if (run_out && is_hollow_of(run_out->shape, s.shape) &&
            !has_thin_wall(run_out->shape, s.shape, open, thickness)) {
          return checked(std::move(run_out));
        }
      }
    }
    // Rounds larger than the wall that the offset cannot follow (a spline
    // blend between two curved faces): remade with R on the outside and
    // R − t on the inside.
    std::unique_ptr<Shape> remade;
    try {
      remade = shell_without_small_rounds(s, open, thickness, tag, true);
    } catch (...) {
    }
    if (remade && is_hollow_of(remade->shape, s.shape) &&
        !has_thin_wall(remade->shape, s.shape, open, thickness,
                       kSplineRoundOff)) {
      return checked(std::move(remade));
    }
    // `part`, the same solid as `s` rebuilt, shelled with `part_open`: its open
    // faces run out first as above, then the plain offset. Null when neither
    // gives a hollow solid without a thin wall.
    auto shell_rebuilt =
        [&](const Shape &part,
            const TopTools_ListOfShape &part_open) -> std::unique_ptr<Shape> {
      TopTools_IndexedMapOfShape open_map;
      for (TopTools_ListOfShape::Iterator it(part_open); it.More(); it.Next()) {
        open_map.Add(it.Value());
      }
      for (int pass = 0; pass < 2; ++pass) {
        for (int i = 1; i <= open_map.Extent(); ++i) {
          const TopoDS_Face face = TopoDS::Face(open_map(i));
          if (has_slanted_kept_neighbour(part, face, open_map) != (pass == 0)) {
            continue;
          }
          std::unique_ptr<Shape> run_out;
          try {
            run_out =
                shell_by_extended_face(part, part_open, face, thickness, tag);
          } catch (...) {
          }
          if (run_out && is_hollow_of(run_out->shape, s.shape) &&
              !has_thin_wall(run_out->shape, s.shape, open, thickness)) {
            return run_out;
          }
        }
      }
      // The plain offset ends an inner sphere flat on an open face that the
      // sphere slopes down to: it keeps the wedge next to that edge as wall
      // (thicker than t there), not the cavity of the run-out above.
      std::unique_ptr<Shape> plain;
      try {
        plain = thick_solid(part, part_open, thickness, tag);
      } catch (...) {
      }
      if (plain && is_hollow_of(plain->shape, s.shape) &&
          !has_thin_wall(plain->shape, s.shape, open, thickness)) {
        return plain;
      }
      return nullptr;
    };
    // A sphere face that holds its pole: the same part with the sphere's axis
    // turned off the face.
    {
      TopTools_ListOfShape turned_open;
      std::unique_ptr<Shape> turned;
      try {
        turned = without_sphere_poles(s, open, turned_open);
      } catch (...) {
      }
      if (turned && turned_open.Extent() == open.Extent()) {
        std::unique_ptr<Shape> hollow = shell_rebuilt(*turned, turned_open);
        if (hollow) {
          return checked(std::move(hollow));
        }
      }
    }
    // An edge on a circle whose parameters lie a whole period past [0, 2π):
    // the offset cannot build the round along it. The same part with those
    // edges moved back into the first period.
    {
      TopTools_ListOfShape moved_open;
      std::unique_ptr<Shape> moved;
      try {
        moved = with_edges_in_first_period(s, open, moved_open);
      } catch (...) {
      }
      if (moved && moved_open.Extent() == open.Extent()) {
        std::unique_ptr<Shape> hollow;
        try {
          hollow = shell_rebuilt(*moved, moved_open);
        } catch (...) {
        }
        if (hollow) {
          return checked(std::move(hollow));
        }
      }
    }
    if (failure) {
      std::rethrow_exception(failure);
    }
    return first;
  });
}

namespace {

const char *surface_name(GeomAbs_SurfaceType t) {
  switch (t) {
  case GeomAbs_Plane:
    return "planar";
  case GeomAbs_Cylinder:
    return "cylindrical";
  case GeomAbs_Cone:
    return "conical";
  case GeomAbs_Sphere:
    return "sphere";
  case GeomAbs_Torus:
    return "torus";
  case GeomAbs_BezierSurface:
  case GeomAbs_BSplineSurface:
    return "spline";
  default:
    return "free-form";
  }
}

// "the <kind> face at (x, y, z)" with the centre of mass of the face, short numbers.
std::string face_label(const TopoDS_Face &face, const char *kind) {
  GProp_GProps props;
  BRepGProp::SurfaceProperties(face, props);
  const gp_Pnt c = props.CentreOfMass();
  auto num = [](double v) {
    double r = std::round(v * 1e4) / 1e4;
    if (r == 0.0) {
      r = 0.0;
    }
    std::ostringstream s;
    s << r;
    return s.str();
  };
  std::ostringstream out;
  out << "the " << kind << " face at (" << num(c.X()) << ", " << num(c.Y())
      << ", " << num(c.Z()) << ")";
  return out.str();
}

// A wall parallel to the pull direction: a plane whose normal is
// perpendicular to it, or a cylinder or cone whose axis is along it.
bool wall_along(const TopoDS_Face &face, const gp_Dir &pull) {
  BRepAdaptor_Surface surf(face);
  switch (surf.GetType()) {
  case GeomAbs_Plane:
    return std::abs(surf.Plane().Axis().Direction().Dot(pull)) < 1e-9;
  case GeomAbs_Cylinder:
    return surf.Cylinder().Axis().Direction().IsParallel(pull, 1e-9);
  case GeomAbs_Cone:
    return surf.Cone().Axis().Direction().IsParallel(pull, 1e-9);
  default:
    return false;
  }
}

// One draft build: the faces `ordered` of `s` tilted by `angle_rad` toward
// `pull` about `neutral`. `run` calls Build() under the caller's time limit.
// The images of `picked` and of the faces OCCT tilts with them get `tag` unless
// it is empty. The result is not checked.
std::unique_ptr<Shape>
draft_once(const Shape &s, const std::vector<TopoDS_Face> &picked,
           const std::vector<TopoDS_Face> &ordered, const gp_Dir &pull,
           double angle_rad, const gp_Pln &neutral, const std::string &tag,
           const std::function<void(BRepOffsetAPI_DraftAngle &)> &run) {
  BRepOffsetAPI_DraftAngle mk(s.shape);
  for (const TopoDS_Face &face : ordered) {
    mk.Add(face, pull, angle_rad, neutral, Standard_True);
    if (!mk.AddDone()) {
      throw UserError(
          "OCCT could not tilt " + face_label(face, "selected") +
          " about the neutral plane (the faces next to it cannot be "
          "extended to meet it). Try a smaller angle, a neutral plane that "
          "crosses the face, or draft before fillets and chamfers.");
    }
  }
  run(mk);
  if (!mk.IsDone()) {
    throw UserError(
        "OCCT could not rebuild the part after the draft (the tilted faces "
        "do not meet their neighbours). Try a smaller angle or draft before "
        "fillets and chamfers.");
  }
  auto out = std::make_unique<Shape>(Shape{mk.Shape(), TagMap()});
  out->tags = propagate(mk, {&s}, out->shape);
  // `Modified` misses the drafted faces (their images in the final shape
  // come from a later wire correction); `ModifiedShape` follows it.
  TopTools_IndexedMapOfShape present;
  TopExp::MapShapes(out->shape, TopAbs_FACE, present);
  TopExp::MapShapes(out->shape, TopAbs_EDGE, present);
  auto tag_face = [&](const TopoDS_Shape &face,
                      const std::vector<std::string> &tags) {
    add_tags(out->tags, face, tags);
    TopTools_IndexedMapOfShape face_edges;
    TopExp::MapShapes(face, TopAbs_EDGE, face_edges);
    for (int j = 1; j <= face_edges.Extent(); ++j) {
      add_tags(out->tags, face_edges(j), tags);
    }
  };
  for (TagMap::Iterator it(s.tags); it.More(); it.Next()) {
    const TopoDS_Shape image = mk.ModifiedShape(it.Key());
    if (!present.Contains(image)) {
      continue;
    }
    if (image.ShapeType() == TopAbs_FACE) {
      tag_face(image, it.Value());
    } else {
      add_tags(out->tags, image, it.Value());
    }
  }
  if (tag.empty()) {
    return out;
  }
  TopTools_IndexedMapOfShape drafted;
  for (const TopoDS_Face &face : picked) {
    drafted.Add(face);
    for (TopTools_ListOfShape::Iterator c(mk.ConnectedFaces(face)); c.More();
         c.Next()) {
      drafted.Add(c.Value());
    }
  }
  for (int i = 1; i <= drafted.Extent(); ++i) {
    const TopoDS_Shape image = mk.ModifiedShape(drafted(i));
    if (image.ShapeType() == TopAbs_FACE && present.Contains(image)) {
      tag_face(image, {tag});
    }
  }
  return out;
}

bool one_valid_solid(const Shape &s) {
  return shape_valid(s) && count(s.shape, TopAbs_SOLID) == 1;
}

// The seam of a cylinder or cone face that does not close around its axis can
// lie anywhere outside the face. `with_turned_seams` knows this many places.
constexpr int SEAM_PLACES = 2;

// The place number `place` for the seam of a face over the angles
// `umin`..`umax` (less than a full turn) of its surface, in
// `umax`..`umin + 2 pi`. The neighbours of the face can meet its surface again
// on the far side: opposite the face if they lie around the axis, else nearer
// to one of its sides. A quarter turn to one side or to the other is clear of
// both places.
double seam_place(double umin, double umax, int place) {
  const double middle = 0.5 * (umin + umax);
  const double gap = 2.0 * M_PI - (umax - umin);
  // At least an eighth of the gap clear of the face.
  const double side =
      std::max(0.5 * M_PI, 0.5 * (umax - umin) + 0.125 * gap);
  return place == 0 ? middle + side : middle - side + 2.0 * M_PI;
}

// A copy of a shape in which the surfaces of some cylinder and cone faces are
// turned about their own axis. Points, curves and surfaces keep their place;
// only the parameters of the turned surfaces change.
class TurnedSeams : public BRepTools_CopyModification {
public:
  TurnedSeams() : BRepTools_CopyModification(Standard_False, Standard_False) {}

  // The seam of `face` goes to the angle `seam` of its present surface; the
  // face must lie within `seam - 2 pi`..`seam`.
  void turn(const TopoDS_Face &face, double seam) {
    seams_.Bind(face, seam - 2.0 * M_PI);
  }
  bool empty() const { return seams_.IsEmpty(); }

  Standard_Boolean NewSurface(const TopoDS_Face &face,
                              Handle(Geom_Surface) & surface,
                              TopLoc_Location &location, Standard_Real &tol,
                              Standard_Boolean &reverse_wires,
                              Standard_Boolean &reverse_face) override {
    BRepTools_CopyModification::NewSurface(face, surface, location, tol,
                                           reverse_wires, reverse_face);
    if (const double *angle = seams_.Seek(face)) {
      surface = turned(surface, *angle);
    }
    return Standard_True;
  }

  Standard_Boolean NewCurve2d(const TopoDS_Edge &edge, const TopoDS_Face &face,
                              const TopoDS_Edge &new_edge,
                              const TopoDS_Face &new_face,
                              Handle(Geom2d_Curve) & curve,
                              Standard_Real &tol) override {
    BRepTools_CopyModification::NewCurve2d(edge, face, new_edge, new_face,
                                           curve, tol);
    if (const double *angle = seams_.Seek(face); angle && !curve.IsNull()) {
      curve = Handle(Geom2d_Curve)::DownCast(
          curve->Translated(gp_Vec2d(-*angle, 0.0)));
    }
    return Standard_True;
  }

  // The cylinder or cone below a trimmed surface; null for another surface.
  static Handle(Geom_ElementarySurface)
      round_surface(Handle(Geom_Surface) surface) {
    while (!surface.IsNull() &&
           surface->IsKind(STANDARD_TYPE(Geom_RectangularTrimmedSurface))) {
      surface = Handle(Geom_RectangularTrimmedSurface)::DownCast(surface)
                    ->BasisSurface();
    }
    if (surface.IsNull() ||
        !(surface->IsKind(STANDARD_TYPE(Geom_CylindricalSurface)) ||
          surface->IsKind(STANDARD_TYPE(Geom_ConicalSurface)))) {
      return Handle(Geom_ElementarySurface)();
    }
    return Handle(Geom_ElementarySurface)::DownCast(surface);
  }

private:
  // `surface` with its angle 0 at the present angle `angle`.
  static Handle(Geom_Surface)
      turned(const Handle(Geom_Surface) & surface, double angle) {
    Handle(Geom_ElementarySurface) out =
        Handle(Geom_ElementarySurface)::DownCast(round_surface(surface)->Copy());
    const gp_Ax3 old = out->Position();
    const gp_Vec x = gp_Vec(old.XDirection()) * std::cos(angle) +
                     gp_Vec(old.YDirection()) * std::sin(angle);
    gp_Ax3 frame(old.Location(), old.Direction(), gp_Dir(x));
    if (!old.Direct()) {
      frame.YReverse();
    }
    out->SetPosition(frame);
    return out;
  }

  // Per turned face: the present angle that becomes 0.
  NCollection_DataMap<TopoDS_Shape, double, TopTools_ShapeMapHasher> seams_;
};

// `s` with the seam place number `place` for the round faces among `ordered`
// and their neighbours; `picked` and `ordered` are replaced by their images.
// Null if no such face has a free seam (a face that closes around its axis has
// its seam as an edge).
std::unique_ptr<Shape> with_turned_seams(
    const Shape &s,
    const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_edge,
    std::vector<TopoDS_Face> &picked, std::vector<TopoDS_Face> &ordered,
    int place) {
  TopTools_IndexedMapOfShape near;
  for (const TopoDS_Face &face : ordered) {
    near.Add(face);
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
      if (const TopTools_ListOfShape *fs = faces_of_edge.Seek(e.Current())) {
        for (TopTools_ListOfShape::Iterator f(*fs); f.More(); f.Next()) {
          near.Add(f.Value());
        }
      }
    }
  }
  Handle(TurnedSeams) turn = new TurnedSeams();
  for (int i = 1; i <= near.Extent(); ++i) {
    const TopoDS_Face face = TopoDS::Face(near(i));
    if (TurnedSeams::round_surface(BRep_Tool::Surface(face)).IsNull()) {
      continue;
    }
    bool closed = false;
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More() && !closed; e.Next()) {
      closed = BRepTools::IsReallyClosed(TopoDS::Edge(e.Current()), face);
    }
    double umin = 0.0, umax = 0.0, vmin = 0.0, vmax = 0.0;
    BRepTools::UVBounds(face, umin, umax, vmin, vmax);
    if (closed || umax - umin > 2.0 * M_PI - 1e-3) {
      continue;
    }
    turn->turn(face, seam_place(umin, umax, place));
  }
  if (turn->empty()) {
    return nullptr;
  }
  BRepTools_Modifier mk(s.shape, turn);
  if (!mk.IsDone()) {
    return nullptr;
  }
  auto out =
      std::make_unique<Shape>(Shape{mk.ModifiedShape(s.shape), TagMap()});
  // OCCT computes a moved vertex on a smooth edge exactly, but it knows such an
  // edge only by its stored continuity, which some edges lack. Without it the
  // vertex comes from a curve that touches a face, 1e-4 off.
  BRepLib::EncodeRegularity(out->shape, 1e-5);
  for (TagMap::Iterator it(s.tags); it.More(); it.Next()) {
    out->tags.Bind(mk.ModifiedShape(it.Key()), it.Value());
  }
  for (std::vector<TopoDS_Face> *list : {&picked, &ordered}) {
    for (TopoDS_Face &face : *list) {
      face = TopoDS::Face(mk.ModifiedShape(face));
    }
  }
  return out;
}

// A component of a unit vector below this is rounding noise (a rotation by a
// right angle leaves cos 90° = 6e-17).
constexpr double AXIS_NOISE = 1e-12;

// `d` with its noise components set to zero; false if it has none.
bool snap_axis(gp_Dir &d) {
  double c[3] = {d.X(), d.Y(), d.Z()};
  bool changed = false;
  for (double &v : c) {
    if (v != 0.0 && std::abs(v) < AXIS_NOISE) {
      v = 0.0;
      changed = true;
    }
  }
  if (changed) {
    d = gp_Dir(c[0], c[1], c[2]);
  }
  return changed;
}

// The frame of `surface` (a plane, cylinder or cone) with its axis and x
// direction snapped (snap_axis); false if neither has noise.
bool snapped_frame(const Handle(Geom_ElementarySurface) & surface,
                   gp_Ax3 &frame) {
  const gp_Ax3 old = surface->Position();
  gp_Dir n = old.Direction();
  gp_Dir x = old.XDirection();
  const bool changed_n = snap_axis(n);
  const bool changed_x = snap_axis(x);
  if (!changed_n && !changed_x) {
    return false;
  }
  frame = gp_Ax3(old.Location(), n, x);
  if (!old.Direct()) {
    frame.YReverse();
  }
  return true;
}

// The plane, cylinder or cone of `face`; null for another surface.
Handle(Geom_ElementarySurface) frame_surface(const TopoDS_Face &face) {
  TopLoc_Location loc;
  const Handle(Geom_Surface) surface = BRep_Tool::Surface(face, loc);
  if (surface.IsNull() ||
      !(surface->IsKind(STANDARD_TYPE(Geom_Plane)) ||
        surface->IsKind(STANDARD_TYPE(Geom_CylindricalSurface)) ||
        surface->IsKind(STANDARD_TYPE(Geom_ConicalSurface)))) {
    return Handle(Geom_ElementarySurface)();
  }
  return Handle(Geom_ElementarySurface)::DownCast(surface);
}

// A copy of a shape in which the surfaces of some faces get their snapped
// frame (snapped_frame). A surface moves by less than AXIS_NOISE times the size
// of the face, far inside the tolerances, so the curves of the edges stay.
class SnappedFrames : public BRepTools_CopyModification {
public:
  SnappedFrames()
      : BRepTools_CopyModification(Standard_False, Standard_False) {}

  void snap(const TopoDS_Face &face, const gp_Ax3 &frame) {
    frames_.Bind(face, frame);
  }
  bool empty() const { return frames_.IsEmpty(); }

  Standard_Boolean NewSurface(const TopoDS_Face &face,
                              Handle(Geom_Surface) & surface,
                              TopLoc_Location &location, Standard_Real &tol,
                              Standard_Boolean &reverse_wires,
                              Standard_Boolean &reverse_face) override {
    BRepTools_CopyModification::NewSurface(face, surface, location, tol,
                                           reverse_wires, reverse_face);
    if (const gp_Ax3 *frame = frames_.Seek(face)) {
      Handle(Geom_ElementarySurface) out =
          Handle(Geom_ElementarySurface)::DownCast(surface->Copy());
      out->SetPosition(*frame);
      surface = out;
    }
    return Standard_True;
  }

private:
  NCollection_DataMap<TopoDS_Shape, gp_Ax3, TopTools_ShapeMapHasher> frames_;
};

// `s` with snapped frames (snapped_frame) for the planes, cylinders and cones
// among `ordered` and their neighbours; `picked` and `ordered` are replaced by
// their images. OCCT's draft can loop on surfaces whose axes are off an axis
// by rounding noise (the end plane of a rotated cylinder joined to a wall).
// Null if no surface has noise.
std::unique_ptr<Shape> with_snapped_frames(
    const Shape &s,
    const TopTools_IndexedDataMapOfShapeListOfShape &faces_of_edge,
    std::vector<TopoDS_Face> &picked, std::vector<TopoDS_Face> &ordered) {
  TopTools_IndexedMapOfShape near;
  for (const TopoDS_Face &face : ordered) {
    near.Add(face);
    for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
      if (const TopTools_ListOfShape *fs = faces_of_edge.Seek(e.Current())) {
        for (TopTools_ListOfShape::Iterator f(*fs); f.More(); f.Next()) {
          near.Add(f.Value());
        }
      }
    }
  }
  Handle(SnappedFrames) snap = new SnappedFrames();
  for (int i = 1; i <= near.Extent(); ++i) {
    const TopoDS_Face face = TopoDS::Face(near(i));
    const Handle(Geom_ElementarySurface) surface = frame_surface(face);
    gp_Ax3 frame;
    if (!surface.IsNull() && snapped_frame(surface, frame)) {
      snap->snap(face, frame);
    }
  }
  if (snap->empty()) {
    return nullptr;
  }
  BRepTools_Modifier mk(s.shape, snap);
  if (!mk.IsDone()) {
    return nullptr;
  }
  auto out =
      std::make_unique<Shape>(Shape{mk.ModifiedShape(s.shape), TagMap()});
  // The copy loses the stored continuity of smooth edges, which the draft
  // needs to place a moved vertex on such an edge exactly (with_turned_seams).
  BRepLib::EncodeRegularity(out->shape, 1e-5);
  for (TagMap::Iterator it(s.tags); it.More(); it.Next()) {
    out->tags.Bind(mk.ModifiedShape(it.Key()), it.Value());
  }
  for (std::vector<TopoDS_Face> *list : {&picked, &ordered}) {
    for (TopoDS_Face &face : *list) {
      face = TopoDS::Face(mk.ModifiedShape(face));
    }
  }
  return out;
}

} // namespace

rust::Vec<double> convex_round_radii(const Shape &s) {
  return guarded([&] {
    TopTools_IndexedMapOfShape all;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all);
    rust::Vec<double> out;
    for (int i = 1; i <= all.Extent(); ++i) {
      out.push_back(convex_round_radius(TopoDS::Face(all(i))));
    }
    return out;
  });
}

std::unique_ptr<Shape> draft(const Shape &s,
                             rust::Slice<const std::size_t> faces,
                             double angle_rad, std::array<double, 3> origin,
                             std::array<double, 3> normal,
                             std::array<double, 3> pull_dir, rust::Str tag) {
  return guarded([&]() -> std::unique_ptr<Shape> {
    TopTools_IndexedMapOfShape all;
    TopExp::MapShapes(s.shape, TopAbs_FACE, all);
    const gp_Dir pull(pull_dir[0], pull_dir[1], pull_dir[2]);
    const gp_Dir up(normal[0], normal[1], normal[2]);
    const gp_Pln neutral(gp_Pnt(origin[0], origin[1], origin[2]), up);
    auto num = [](double v) {
      double r = std::round(v * 1e4) / 1e4;
      if (r == 0.0) {
        r = 0.0;
      }
      std::ostringstream out;
      out << r;
      return out.str();
    };
    auto vec = [&](double x, double y, double z) {
      return "[" + num(x) + ", " + num(y) + ", " + num(z) + "]";
    };
    std::vector<TopoDS_Face> picked;
    for (std::size_t index : faces) {
      if (index >= static_cast<std::size_t>(all.Extent())) {
        throw std::runtime_error("face index out of range");
      }
      const TopoDS_Face &face = TopoDS::Face(all(static_cast<int>(index) + 1));
      BRepAdaptor_Surface surf(face);
      const GeomAbs_SurfaceType type = surf.GetType();
      if (type != GeomAbs_Plane && type != GeomAbs_Cylinder &&
          type != GeomAbs_Cone) {
        std::ostringstream msg;
        msg << face_label(face, surface_name(type))
            << " cannot be drafted; draft tilts only planar, cylindrical "
               "and conical faces. Select only such faces, e.g. the side "
               "walls `part.faces(\"#Z\")`.";
        throw UserError(msg.str());
      }
      if (type == GeomAbs_Plane) {
        const gp_Dir n = surf.Plane().Axis().Direction();
        if (std::abs(n.Dot(up)) > 1.0 - 1e-9) {
          throw UserError(
              face_label(face, "planar") +
              " is parallel to the neutral plane, so it has no hinge line to "
              "tilt about. Remove it from the selection; draft the faces that "
              "cross the neutral plane (side walls, e.g. `part.faces(\"#Z\")` "
              "for a pull along Z), not the top or bottom.");
        }
        if (std::abs(n.Dot(pull)) > 1.0 - 1e-9) {
          throw UserError(
              face_label(face, "planar") +
              " is perpendicular to the pull direction, so it cannot lean "
              "toward it. Remove it from the selection; draft the faces "
              "along the pull (side walls, e.g. `part.faces(\"#Z\")` for "
              "`pull=Z`).");
        }
      } else {
        const char *kind = type == GeomAbs_Cylinder ? "cylindrical" : "conical";
        const gp_Dir axis = type == GeomAbs_Cylinder
                                ? surf.Cylinder().Axis().Direction()
                                : surf.Cone().Axis().Direction();
        if (!axis.IsParallel(pull, 1e-9)) {
          throw UserError(
              face_label(face, kind) + " has its axis " +
              vec(axis.X(), axis.Y(), axis.Z()) +
              " off the pull direction " + vec(pull.X(), pull.Y(), pull.Z()) +
              "; OCCT tilts a round wall only toward its own axis. Give "
              "`pull=" + vec(axis.X(), axis.Y(), axis.Z()) +
              "` (or its negative) and a neutral plane perpendicular to it, "
              "or draft this face in its own `draft`.");
        }
        if (!up.IsParallel(pull, 1e-9)) {
          throw UserError(
              face_label(face, kind) +
              " meets the neutral plane in an ellipse, not a circle: the "
              "plane is not perpendicular to the pull, and OCCT tilts a round "
              "wall only about a circle. Draft this face in its own `draft` "
              "with a neutral plane perpendicular to the pull through the "
              "height where the wall keeps its size, e.g. `plane(origin=" +
              vec(origin[0], origin[1], origin[2]) +
              ", normal=" + vec(pull.X(), pull.Y(), pull.Z()) + ")`.");
        }
      }
      picked.push_back(face);
    }
    // OCCT extends each added face to its tangent chain (a side wall and the
    // rounded corners next to it), but the chain it builds on its own can
    // miss a face or give edges out of tolerance (a plate fused with a lug).
    // Adding the whole chain explicitly, curved faces first, gives a valid
    // result.
    TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
    TopExp::MapShapesAndUniqueAncestors(s.shape, TopAbs_EDGE, TopAbs_FACE,
                                        faces_of_edge);
    TopTools_IndexedMapOfShape chain;
    for (const TopoDS_Face &face : picked) {
      chain.Add(face);
    }
    for (int i = 1; i <= chain.Extent(); ++i) {
      const TopoDS_Face face = TopoDS::Face(chain(i));
      for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {
        const TopTools_ListOfShape *fs = faces_of_edge.Seek(e.Current());
        if (fs == nullptr || fs->Extent() != 2) {
          continue;
        }
        const TopoDS_Face other = TopoDS::Face(
            fs->First().IsSame(face) ? fs->Last() : fs->First());
        if (!chain.Contains(other) && wall_along(other, pull) &&
            BRepLib::ContinuityOfFaces(TopoDS::Edge(e.Current()), face, other,
                                       1e-5) != GeomAbs_C0) {
          chain.Add(other);
        }
      }
    }
    // A round face in the chain is tilted with its wall; like a selected one,
    // it needs a hinge circle (`wall_along` has checked its axis).
    if (!up.IsParallel(pull, 1e-9)) {
      for (int i = 1; i <= chain.Extent(); ++i) {
        const TopoDS_Face face = TopoDS::Face(chain(i));
        const GeomAbs_SurfaceType type = BRepAdaptor_Surface(face).GetType();
        if (type == GeomAbs_Plane) {
          continue;
        }
        throw UserError(
            face_label(face, type == GeomAbs_Cylinder ? "cylindrical"
                                                      : "conical") +
            " is next to a selected wall and smooth with it, so the draft "
            "tilts it too; it meets the neutral plane in an ellipse, not a "
            "circle (the plane is not perpendicular to the pull), and OCCT "
            "tilts a round wall only about a circle. Draft before the "
            "fillets and round the corners after the draft, or use a "
            "neutral plane perpendicular to the pull, e.g. `plane(origin=" +
            vec(origin[0], origin[1], origin[2]) +
            ", normal=" + vec(pull.X(), pull.Y(), pull.Z()) + ")`.");
      }
    }
    std::vector<TopoDS_Face> ordered;
    for (int pass = 0; pass < 2; ++pass) {
      for (int i = 1; i <= chain.Extent(); ++i) {
        const TopoDS_Face face = TopoDS::Face(chain(i));
        const bool planar =
            BRepAdaptor_Surface(face).GetType() == GeomAbs_Plane;
        if (planar == (pass == 1)) {
          ordered.push_back(face);
        }
      }
    }
    char deg[32];
    std::snprintf(deg, sizeof deg, "%g", std::abs(angle_rad) * 180.0 / M_PI);
    const std::string a(deg);
    const std::string cones =
        "build the drafted walls as solids and add or cut them. With base "
        "radius r on the neutral plane and height h, a round wall drafted "
        "inwards is `cone(r, r - h * tan(" + a + "), h)` and a round hole wall "
        "`cone(r, r + h * tan(" + a + "), h)`; cut the hole cones from the "
        "wall cones.";
    // The draft's own limit, or the end of the window if that comes first. All
    // builds of this draft share it.
    const Clock::time_point start = Clock::now();
    double limit = limits_lifted() ? LIFTED_S : DRAFT_DEADLINE_S;
    bool by_window = false;
    if (window.open && timed_depth == 0) {
      const double remaining = seconds_between(start, window.end);
      if (remaining <= 0.0) {
        throw window_error("draft", 0.0, cones.c_str());
      }
      if (remaining < limit) {
        limit = remaining;
        by_window = true;
      }
    }
    // Throws DeadlineHit at the end of the shared limit.
    auto run = [&](BRepOffsetAPI_DraftAngle &mk) {
      double left = limit - seconds_between(start, Clock::now());
      if (left <= 0.0) {
        throw DeadlineHit{};
      }
      ++draft_build_count;
      const bool spin = take_injected_hang("draft");
      if (spin && injected_window_end) {
        injected_window_end = false;
        // Not `now` itself: the watchdog must stop a build that runs.
        left = std::min(left, 0.05);
        by_window = true;
      }
      const double stall = take_injected_stall("draft");
      with_deadline(left, [&] {
        if (spin) {
          spin_forever();
        }
        stall_for(stall);
        mk.Build();
      });
    };
    auto window_spent = [&] {
      return window_error("draft", seconds_between(start, Clock::now()),
                          cones.c_str());
    };
    const std::string tag_text(tag);
    // The part with the noise taken out of the frames of its surfaces, before
    // the first build: a build that loops cannot be retried within the limit.
    std::unique_ptr<Shape> snapped;
    try {
      OCC_CATCH_SIGNALS
      std::vector<TopoDS_Face> snapped_picked = picked;
      std::vector<TopoDS_Face> snapped_ordered = ordered;
      snapped = with_snapped_frames(s, faces_of_edge, snapped_picked,
                                    snapped_ordered);
      if (snapped) {
        picked = std::move(snapped_picked);
        ordered = std::move(snapped_ordered);
      }
    } catch (...) {
      // The draft builds the part as it came.
      snapped.reset();
    }
    const Shape &base = snapped ? *snapped : s;
    if (snapped) {
      faces_of_edge.Clear();
      TopExp::MapShapesAndUniqueAncestors(base.shape, TopAbs_EDGE, TopAbs_FACE,
                                          faces_of_edge);
    }
    std::unique_ptr<Shape> first;
    std::exception_ptr failure;
    try {
      OCC_CATCH_SIGNALS
      first = draft_once(base, picked, ordered, pull, angle_rad, neutral,
                         tag_text, run);
    } catch (const DeadlineHit &) {
      if (by_window) {
        throw window_spent();
      }
      // Not DEADLINE_MARK: a longer window does not lift this limit.
      throw UserError(
          std::string("OCCT did not finish `draft` within its own limit of ") +
          seconds_text(DRAFT_DEADLINE_S) +
          " s: OCCT's intersection of the tilted faces can take many minutes "
          "(a kernel defect, seen with round walls that meet at a sharp "
          "corner). Way out: " + cones);
    } catch (...) {
      failure = std::current_exception();
    }
    if (first && one_valid_solid(*first)) {
      return first;
    }
    // OCCT cuts the intersection curve of a tilted round face at the seams of
    // the two surfaces and can then take a part of it, or the curve on the far
    // side. So the draft is tried again with these seams at other places; the
    // geometry of the part does not change.
    for (int place = 0; place < SEAM_PLACES; ++place) {
      try {
        OCC_CATCH_SIGNALS
        std::vector<TopoDS_Face> turned_picked = picked;
        std::vector<TopoDS_Face> turned_ordered = ordered;
        const std::unique_ptr<Shape> turned = with_turned_seams(
            base, faces_of_edge, turned_picked, turned_ordered, place);
        if (!turned) {
          break;
        }
        std::unique_ptr<Shape> out =
            draft_once(*turned, turned_picked, turned_ordered, pull, angle_rad,
                       neutral, tag_text, run);
        if (one_valid_solid(*out)) {
          return out;
        }
      } catch (const DeadlineHit &) {
        if (by_window) {
          throw window_spent();
        }
        break;
      } catch (...) {
        // This seam place does not help; the error is the one of the part as
        // it came.
      }
    }
    if (failure) {
      std::rethrow_exception(failure);
    }
    return first;
  });
}

namespace {

// OCCT data exchange prints transfer statistics through the default
// messenger. cadai serves stdout protocols (MCP stdio), so the printers go.
void silence_messages() {
  static const bool done = [] {
    Message::DefaultMessenger()->ChangePrinters().Clear();
    return true;
  }();
  (void)done;
}

// OCCT's STEP translator keeps process-wide state (controller, protocol, work
// library, Interface_Static parameters) that every STEPControl_Reader and
// STEPControl_Writer touches, also in their destructors. Two of them alive in
// two threads at once can crash. Every reader and writer lives entirely
// under this lock. Callers take it outside guarded(): a hardware signal jumps
// over the destructors inside guarded(), and a lock held there would never be
// released.
std::mutex &step_mutex() {
  static std::mutex m;
  return m;
}

} // namespace

void test_null_handle_deref() {
  guarded([&] {
    // volatile hides the null from the compiler, so it emits a real load
    // (SIGSEGV) and not a trap instruction.
    Standard_Transient *volatile raw = nullptr;
    const Handle(Standard_Transient) h(raw);
    if (h->DynamicType().IsNull()) {
      throw std::runtime_error("unreachable: null handle was dereferenced");
    }
  });
}

void deadline_open(double seconds) {
  window.open = true;
  window.start = Clock::now();
  window.end = window.start + std::chrono::duration_cast<Clock::duration>(
                                  std::chrono::duration<double>(seconds));
  window.limit_s = seconds;
  window.hit.clear();
}

void deadline_close() {
  window = Window();
  probe = Probe();
  overtime_end.reset();
  injected_hang.clear();
  injected_skip = 0;
  injected_hang_repeat = false;
  injected_window_end = false;
  injected_probe_stop = false;
  injected_stop_window = StopWindow::None;
  injected_stall.clear();
}

bool deadline_probe_open(double call_limit_seconds) {
  if (!window.open || probe.open) {
    return false;
  }
  probe.open = true;
  probe.call_limit_s = call_limit_seconds;
  probe.stopped = false;
  return true;
}

bool deadline_probe_stopped() { return probe.stopped; }

void deadline_probe_unstop() {
  if (probe.open) {
    probe.stopped = false;
  }
}

bool deadline_window_spent() {
  return window.open && Clock::now() >= window.end;
}

void deadline_probe_close() { probe = Probe(); }

bool deadline_overtime_open(double seconds) {
  if (!window.open || probe.open || overtime_end ||
      Clock::now() < window.end) {
    return false;
  }
  overtime_end = window.end;
  // Only the probe's call limit stops a call of the trial: it counts from the
  // start of the call, after the lock of its operation, which another thread
  // may hold.
  window.end = Clock::now() + std::chrono::duration_cast<Clock::duration>(
                                  std::chrono::duration<double>(LIFTED_S));
  probe.open = true;
  probe.call_limit_s = seconds;
  probe.stopped = false;
  return true;
}

void deadline_overtime_close() {
  if (overtime_end) {
    window.end = *overtime_end;
    overtime_end.reset();
    probe = Probe();
  }
}

double deadline_limit() { return window.open ? window.limit_s : 0.0; }

bool deadline_is_open() { return window.open; }

rust::String deadline_take_hit() {
  std::string hit;
  hit.swap(window.hit);
  return rust::String(hit);
}

void test_inject_hang(rust::Str op, std::size_t nth) {
  injected_hang = std::string(op);
  injected_skip = nth - 1;
  injected_hang_repeat = false;
  injected_scope_loop = false;
  injected_throw_loop = false;
  injected_allocator_wait = false;
  injected_failure = false;
  injected_window_end = false;
  injected_probe_stop = false;
  injected_stop_window = StopWindow::None;
}

void test_inject_stop_at(rust::Str op, bool enter, bool failure) {
  test_inject_hang(op, 1);
  injected_stop_window = enter ? StopWindow::Enter : StopWindow::Leave;
  injected_failure = failure;
}

std::uint64_t test_live_watchdogs() { return live_watchdog_count.load(); }

void test_inject_window_end(rust::Str op, std::size_t nth) {
  test_inject_hang(op, nth);
  injected_window_end = true;
}

void test_inject_window_end_repeat(rust::Str op, std::size_t nth) {
  test_inject_window_end(op, nth);
  injected_hang_repeat = true;
}

void test_inject_probe_stop(rust::Str op, std::size_t nth) {
  test_inject_hang(op, nth);
  injected_probe_stop = true;
}

std::uint64_t test_long_calls(rust::Str op) {
  const auto at = long_call_count.find(std::string(op));
  return at == long_call_count.end() ? 0 : at->second;
}

std::uint64_t test_refused_stops() {
  return refused_stop_count.load(std::memory_order_relaxed);
}

std::uint64_t test_boolean_runs() { return boolean_run_count; }

std::uint64_t test_integration_rules() { return integration_rule_count; }

std::uint64_t test_bbox_evaluations() { return bbox_eval_count; }

std::uint64_t test_draft_builds() { return draft_build_count; }

bool test_self_intersects(const Shape &s) {
  return guarded([&] {
    BOPAlgo_ArgumentAnalyzer check;
    check.SetShape1(s.shape);
    check.SelfInterMode() = Standard_True;
    check.SetRunParallel(Standard_False);
    check.Perform();
    for (const BOPAlgo_CheckResult &r : check.GetCheckResult()) {
      const TopTools_ListOfShape &pair = r.GetFaultyShapes1();
      if (r.GetCheckStatus() == BOPAlgo_SelfIntersect && pair.Extent() == 2 &&
          !touch_only_at_shared_vertices(pair.First(), pair.Last())) {
        return true;
      }
    }
    return false;
  });
}

std::uint64_t test_mesh_check_runs() { return mesh_check_run_count; }

std::uint64_t test_mesh_check_faces() { return mesh_check_face_count; }

void test_inject_unmeshable(std::size_t results) {
  injected_unmeshable = results;
}

std::uint64_t test_boolean_mesh_check_runs() { return boolean_mesh_run_count; }
std::uint64_t test_check_meshings() { return check_mesh_count; }

std::uint64_t test_boolean_mesh_check_faces() {
  return boolean_mesh_face_count;
}

void test_inject_unmeshable_boolean(std::size_t results) {
  injected_unmeshable_boolean = results;
}

void test_inject_mesh_area_miss(std::size_t runs) {
  injected_mesh_area_miss = runs;
}

void test_inject_unsplit_profile(std::size_t faces) {
  injected_unsplit_profile = faces;
}

void test_inject_scope_loop(rust::Str op) {
  test_inject_hang(op, 1);
  injected_scope_loop = true;
}

void test_inject_throw_loop(rust::Str op) {
  test_inject_hang(op, 1);
  injected_throw_loop = true;
}

void test_inject_allocator_wait(rust::Str op) {
  test_inject_hang(op, 1);
  injected_allocator_wait = true;
}

bool test_stopped_in_allocator() {
  const bool stopped = in_allocator_wait;
  in_allocator_wait = false;
  return stopped;
}

void test_inject_stall(rust::Str op, std::size_t from, std::size_t to,
                       double seconds) {
  injected_stall = std::string(op);
  injected_stall_from = from;
  injected_stall_to = to;
  injected_stall_calls = 0;
  injected_stall_s = seconds;
}

void test_hold_shell_fillet() { shell_fillet_hold.store(1); }

bool test_shell_fillet_held() { return shell_fillet_hold.load() == 2; }

void test_release_shell_fillet() {
  int held = 2;
  shell_fillet_hold.compare_exchange_strong(held, 3);
}

bool test_edge_feature_locked() {
  if (!edge_feature_mutex.try_lock()) {
    return true;
  }
  edge_feature_mutex.unlock();
  return false;
}

void test_inject_profile_area_change(std::size_t results) {
  injected_profile_area_change = results;
}

// -1: the env var CADAI_LIFT_TIME_LIMITS decides; 0: product limits; 1: lifted
// (test hook testing::set_limits_lifted).
thread_local int limits_lifted_override = -1;

bool limits_lifted() {
  if (limits_lifted_override >= 0) {
    return limits_lifted_override == 1;
  }
  static const bool env = [] {
    const char *v = std::getenv("CADAI_LIFT_TIME_LIMITS");
    return v != nullptr && std::string(v) == "1";
  }();
  return env;
}

void set_limits_lifted(std::int8_t mode) { limits_lifted_override = mode; }

bool signal_handlers_installed() {
  return OSD::SignalMode() == OSD_SignalMode_Set;
}

rust::Vec<rust::String> occt_info() {
  rust::Vec<rust::String> out;
  // Read at run time from the loaded library, not from the headers cadai compiled with.
  out.push_back(rust::String(OCCT_Version_String_Complete()));
  // The marker exists only in a build with cadai's patch queue; look it up without
  // linking to it, so the shim also loads against stock OCCT.
  out.push_back(rust::String(dlsym(RTLD_DEFAULT, "CADAI_OCCT_Patched") ? "1" : "0"));
  Dl_info dl{};
  const bool found =
      dladdr(reinterpret_cast<const void *>(&OCCT_Version_String_Complete), &dl) != 0 &&
      dl.dli_fname != nullptr;
  out.push_back(rust::String(found ? dl.dli_fname : ""));
  return out;
}

void export_step(const Shape &s, rust::Str path) {
  const std::lock_guard<std::mutex> lock(step_mutex());
  guarded_op("STEP export", [&] {
    silence_messages();
    STEPControl_Writer writer;
    if (writer.Transfer(s.shape, STEPControl_AsIs) != IFSelect_RetDone) {
      throw UserError("the shape could not be translated to STEP entities.");
    }
    const std::string p(path);
    if (writer.Write(p.c_str()) != IFSelect_RetDone) {
      throw UserError("writing the file failed. Check that the path is "
                      "writable and the disk is not full.");
    }
  });
}

std::unique_ptr<Shape> import_step(rust::Str path) {
  const std::lock_guard<std::mutex> lock(step_mutex());
  return guarded_op("STEP import", [&] {
    silence_messages();
    STEPControl_Reader reader;
    const std::string p(path);
    if (reader.ReadFile(p.c_str()) != IFSelect_RetDone) {
      throw UserError("the file is not a readable STEP file (ISO 10303-21).");
    }
    reader.TransferRoots();
    if (reader.NbShapes() == 0) {
      throw UserError("the STEP file contains no shape.");
    }
    TopoDS_Shape shape = reader.OneShape();
    // A compound that holds one solid and nothing else becomes that solid;
    // loose faces, edges or vertices next to it keep the compound.
    TopTools_IndexedMapOfShape solids;
    TopExp::MapShapes(shape, TopAbs_SOLID, solids);
    if (shape.ShapeType() == TopAbs_COMPOUND && solids.Extent() == 1 &&
        count(shape, TopAbs_VERTEX) == count(solids(1), TopAbs_VERTEX)) {
      shape = solids(1);
    }
    // A file that holds one face (read as a shell or compound around it)
    // becomes that face.
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(shape, TopAbs_FACE, faces);
    if (solids.Extent() == 0 && faces.Extent() == 1 &&
        count(shape, TopAbs_VERTEX) == count(faces(1), TopAbs_VERTEX)) {
      shape = faces(1);
    }
    return std::make_unique<Shape>(Shape{shape, TagMap()});
  });
}

// Triangulated copy of `s` (linear deflection `tolerance`, angular `angle`
// rad): triangulations attach to faces, which other shapes may share.
static TopoDS_Shape meshed_copy(const Shape &s, double tolerance,
                                double angle = 0.3) {
  BRepBuilderAPI_Copy copy(s.shape, Standard_True, Standard_False);
  const TopoDS_Shape shape = copy.Shape();
  BRepMesh_IncrementalMesh mesher(shape, tolerance, Standard_False, angle,
                                  Standard_False);
  if (!mesher.IsDone()) {
    throw std::runtime_error("BRepMesh_IncrementalMesh did not finish");
  }
  return shape;
}

// Appends the mesh node `node` moved by `trsf` to `out`, on a grid of 1e-9. Faces
// with different locations give a shared point with rounding errors of ~1e-16
// apart. The grid joins them (unless they lie on both sides of the middle of a
// grid step), so the mesh of a closed solid is closed by exact coordinates.
static void push_mesh_point(rust::Vec<double> &out, const gp_Pnt &node,
                            const gp_Trsf &trsf) {
  const gp_Pnt p = node.Transformed(trsf);
  for (int i = 1; i <= 3; ++i) {
    const double on_grid = std::round(p.Coord(i) * 1e9) / 1e9;
    out.push_back(on_grid == 0.0 ? 0.0 : on_grid); // no "-0"
  }
}

// The first face of the triangulated `shape` whose triangles do not cover it
// (`area_miss` at linear deflection `tolerance`; `doubled`: the test hook
// doubles every face's triangle area), with its miss. A face with no
// triangulation counts as one whose triangles have area 0.
static std::optional<std::pair<TopoDS_Face, AreaMiss>>
first_uncovered(const TopoDS_Shape &shape, double tolerance, bool doubled) {
  for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
    const TopoDS_Face &face = TopoDS::Face(ex.Current());
    TopLoc_Location loc;
    const Handle(Poly_Triangulation) tri = BRep_Tool::Triangulation(face, loc);
    if (tri.IsNull()) {
      double area = 0.0;
      try {
        GProp_GProps surface;
        BRepGProp::SurfaceProperties(face, surface);
        area = surface.Mass();
      } catch (const Standard_Failure &) {
      }
      return std::make_pair(face, AreaMiss{0.0, area});
    }
    if (const std::optional<AreaMiss> miss =
            area_miss(face, *tri, loc, tolerance, doubled)) {
      return std::make_pair(face, *miss);
    }
  }
  return std::nullopt;
}

// Triangulated copy of `s` whose triangles cover every face: meshed at
// `tolerance` (angular deflection `angle` rad) and, when a face fails, again
// at the finer linear deflections of `kMeshScales` (the whole copy, so
// neighbouring faces share their edge nodes and the mesh stays closed). A face
// that fails at all of them is an error that names its failure at `tolerance`.
static TopoDS_Shape covered_copy(const Shape &s, double tolerance,
                                 double angle) {
  const bool doubled = take_area_miss();
  std::optional<std::pair<TopoDS_Face, AreaMiss>> first;
  for (const double scale : kMeshScales) {
    const TopoDS_Shape shape = meshed_copy(s, scale * tolerance, angle);
    const auto miss = first_uncovered(shape, scale * tolerance, doubled);
    if (!miss) {
      return shape;
    }
    if (!first) {
      first = miss;
    }
  }
  throw UserError(
      "the triangulation of a face does not cover it: " +
      face_on_edge_text(first->first) + " (" + area_miss_text(first->second) +
      "). The STL, 3MF or PNG would show a wrong surface there. The "
      "B-rep can still be right: STEP export writes it exactly. Rebuild "
      "the feature that made this face another way (e.g. another order "
      "of the operations or another radius).");
}

// Triangles of the faces of the triangulated `shape`, wound outward.
static RawMesh face_triangles(const TopoDS_Shape &shape) {
  RawMesh out;
  for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
    const TopoDS_Face &face = TopoDS::Face(ex.Current());
    TopLoc_Location loc;
    const Handle(Poly_Triangulation) tri = BRep_Tool::Triangulation(face, loc);
    if (tri.IsNull()) {
      throw UserError("a face could not be triangulated.");
    }
    const gp_Trsf trsf = loc.Transformation();
    const std::uint32_t base =
        static_cast<std::uint32_t>(out.positions.size() / 3);
    for (int i = 1; i <= tri->NbNodes(); ++i) {
      push_mesh_point(out.positions, tri->Node(i), trsf);
    }
    const bool reversed = face.Orientation() == TopAbs_REVERSED;
    for (int i = 1; i <= tri->NbTriangles(); ++i) {
      int a, b, c;
      tri->Triangle(i).Get(a, b, c);
      if (reversed) {
        std::swap(b, c);
      }
      out.triangles.push_back(base + static_cast<std::uint32_t>(a - 1));
      out.triangles.push_back(base + static_cast<std::uint32_t>(b - 1));
      out.triangles.push_back(base + static_cast<std::uint32_t>(c - 1));
    }
  }
  return out;
}

RawMesh mesh(const Shape &s, double tolerance, double angle) {
  return guarded_op("mesh", [&] {
    return face_triangles(covered_copy(s, tolerance, angle));
  });
}

rust::Vec<RawMesh> mesh_solids(const Shape &s, double tolerance,
                               double angle) {
  return guarded_op("mesh_solids", [&] {
    const TopoDS_Shape shape = covered_copy(s, tolerance, angle);
    rust::Vec<RawMesh> out;
    for (TopExp_Explorer ex(shape, TopAbs_SOLID); ex.More(); ex.Next()) {
      out.push_back(face_triangles(ex.Current()));
    }
    if (out.empty()) {
      out.push_back(face_triangles(shape));
    }
    return out;
  });
}

rust::Vec<RawMesh> face_meshes(const Shape &s, double tolerance) {
  return guarded_op("face_meshes", [&] {
    const TopoDS_Shape shape = meshed_copy(s, tolerance);
    // The copy has the structure of `s`, so its face map has the order of
    // `sub_shapes(s, true)`.
    TopTools_IndexedMapOfShape faces;
    TopExp::MapShapes(shape, TopAbs_FACE, faces);
    rust::Vec<RawMesh> out;
    for (int i = 1; i <= faces.Extent(); ++i) {
      out.push_back(face_triangles(faces(i)));
    }
    return out;
  });
}

// Polylines of the edges of the triangulated `shape`: the edge nodes of the
// triangulation of an adjacent face, so they lie on the mesh borders. Seams
// and degenerated edges are left out; an edge without a face polygon uses its
// 3D polygon, if any.
static RawLines edge_polylines(const TopoDS_Shape &shape) {
  RawLines out;
  TopTools_IndexedDataMapOfShapeListOfShape faces_of_edge;
  TopExp::MapShapesAndUniqueAncestors(shape, TopAbs_EDGE, TopAbs_FACE,
                                      faces_of_edge);
  for (int i = 1; i <= faces_of_edge.Extent(); ++i) {
    const TopoDS_Edge &edge = TopoDS::Edge(faces_of_edge.FindKey(i));
    if (BRep_Tool::Degenerated(edge)) {
      continue;
    }
    const TopTools_ListOfShape &faces = faces_of_edge(i);
    bool seam = false;
    for (const TopoDS_Shape &f : faces) {
      seam = seam || BRep_Tool::IsClosed(edge, TopoDS::Face(f));
    }
    if (seam) {
      continue;
    }
    std::uint32_t n = 0;
    for (const TopoDS_Shape &f : faces) {
      TopLoc_Location loc;
      const Handle(Poly_Triangulation) tri =
          BRep_Tool::Triangulation(TopoDS::Face(f), loc);
      if (tri.IsNull()) {
        continue;
      }
      const Handle(Poly_PolygonOnTriangulation) poly =
          BRep_Tool::PolygonOnTriangulation(edge, tri, loc);
      if (poly.IsNull()) {
        continue;
      }
      const gp_Trsf trsf = loc.Transformation();
      for (int k = 1; k <= poly->NbNodes(); ++k) {
        push_mesh_point(out.points, tri->Node(poly->Node(k)), trsf);
      }
      n = static_cast<std::uint32_t>(poly->NbNodes());
      break;
    }
    if (n == 0) {
      TopLoc_Location loc;
      const Handle(Poly_Polygon3D) poly = BRep_Tool::Polygon3D(edge, loc);
      if (!poly.IsNull()) {
        const gp_Trsf trsf = loc.Transformation();
        for (int k = 1; k <= poly->NbNodes(); ++k) {
          push_mesh_point(out.points, poly->Nodes().Value(k), trsf);
        }
        n = static_cast<std::uint32_t>(poly->NbNodes());
      }
    }
    if (n > 0) {
      out.counts.push_back(n);
    }
  }
  return out;
}

RawLines edge_lines(const Shape &s, double tolerance) {
  return guarded_op("edge_lines", [&] {
    return edge_polylines(meshed_copy(s, tolerance));
  });
}

RawPart mesh_with_edges(const Shape &s, double tolerance, double angle) {
  return guarded_op("mesh_with_edges", [&] {
    const TopoDS_Shape shape = covered_copy(s, tolerance, angle);
    RawPart out;
    out.mesh = face_triangles(shape);
    out.lines = edge_polylines(shape);
    return out;
  });
}

} // namespace cadai
