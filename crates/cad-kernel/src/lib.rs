//! Geometry kernel: the `Kernel` trait and its OCCT implementation.

use std::cell::OnceCell;
use std::fmt;
use std::path::Path;

pub mod coaxial;
pub mod export;
#[doc(hidden)]
pub mod fault;
mod ffi;
pub mod occt;
pub mod preview;
pub mod step_check;

/// Hooks for tests of the FFI safety net. Not part of the kernel API.
#[doc(hidden)]
pub mod testing {
    use crate::KernelError;

    /// Calls a virtual method through a null OCCT handle inside the shim's exception
    /// guard. The hardware signal must come back as `Err`.
    pub fn null_handle_deref() -> Result<(), KernelError> {
        crate::ffi::bridge::test_null_handle_deref()
            .map_err(|e| crate::occt_err("null_handle_deref()".to_string(), e, ""))
    }

    /// True when OCCT's signal handlers (`OSD::SetSignal`) are installed in this process.
    pub fn signal_handlers_installed() -> bool {
        crate::ffi::bridge::signal_handlers_installed()
    }

    /// Makes the next call of the long kernel operation `op` on this thread spin inside
    /// its deadline guard, as a kernel loop would. `op` is a name of
    /// [`crate::deadline::OPS`].
    pub fn inject_hang(op: &str) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        inject_hang_at(op, 1);
    }

    /// Makes the `nth` call (1 = the next one) of the long kernel operation `op` on this
    /// thread spin inside its deadline guard. `op` is a name of [`crate::deadline::OPS`].
    pub fn inject_hang_at(op: &str, nth: usize) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        assert!(nth >= 1, "calls count from 1");
        crate::ffi::bridge::test_inject_hang(op, nth);
    }

    /// How long a check waits for work on another thread or in a child process before it
    /// counts as a hang. Only for work that either ends in seconds or never ends: the guard
    /// turns a hang into a failed check, it does not measure speed. A check of speed counts
    /// work ([`boolean_runs`], [`integration_rules`], [`long_calls`],
    /// [`crate::analyzer_runs`]), so its outcome does not depend on the machine's load.
    pub const HANG_GUARD: std::time::Duration = std::time::Duration::from_secs(300);

    /// `op` runs under the shared guard of the long operations. `draft` has its own guard,
    /// which counts builds ([`draft_builds`]), not calls.
    fn assert_counted(op: &str) {
        assert!(
            crate::deadline::OPS.contains(&op) && op != "draft",
            "`{op}` is not a counted long operation"
        );
    }

    /// Makes the `nth` call (1 = the next one) of the long kernel operation `op` on this
    /// thread spin inside its deadline guard, and ends the active time window as that call
    /// starts. So the window always runs out in the same call, on an idle and on a loaded
    /// machine. For a call that is not part of another long operation. For `draft`, `nth`
    /// counts builds ([`draft_builds`]).
    pub fn inject_window_end_at(op: &str, nth: usize) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        assert!(nth >= 1, "calls count from 1");
        crate::ffi::bridge::test_inject_window_end(op, nth);
    }

    /// As [`inject_window_end_at`], and every later call of `op` on this thread spins too,
    /// until the window closes: a trial of `op` after the stop never finishes on its own.
    pub fn inject_window_end_then_hangs(op: &str, nth: usize) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        assert!(nth >= 1, "calls count from 1");
        crate::ffi::bridge::test_inject_window_end_repeat(op, nth);
    }

    /// Makes the `nth` call (1 = the next one) of the long kernel operation `op` on this
    /// thread spin inside its deadline guard, with a call limit of 50 ms in the open probe
    /// ([`crate::deadline::Probe`]): the probe stops that call as a trial that ran too long,
    /// on an idle and on a loaded machine, and the window goes on. For a call that runs in a
    /// probe and is not part of another long operation.
    pub fn inject_probe_stop_at(op: &str, nth: usize) {
        assert_counted(op);
        assert!(nth >= 1, "calls count from 1");
        crate::ffi::bridge::test_inject_probe_stop(op, nth);
    }

    /// The number of calls of the long kernel operation `op` whose body started on this
    /// thread, inside a window or not. A call that a spent window refuses does not count.
    pub fn long_calls(op: &str) -> u64 {
        assert_counted(op);
        crate::ffi::bridge::test_long_calls(op)
    }

    /// The number of attempts to stop a long operation, on every thread of this process, that
    /// were refused because the thread was in system code that can hold a lock. Each one
    /// delays the stop.
    pub fn refused_stops() -> u64 {
        crate::ffi::bridge::test_refused_stops()
    }

    /// The number of OCCT General Fuse runs of the solid union, difference and intersection on
    /// this thread; a union of many shapes in one run counts once. The booleans inside other
    /// operations (a shell's cavity cut, the end cuts of a round) and the intersection of
    /// `Kernel::common_volume` (the overlap check of a cut) do not count.
    pub fn boolean_runs() -> u64 {
        crate::ffi::bridge::test_boolean_runs()
    }

    /// The number of Gauss-Kronrod rules (one 15-point rule on one interval) that the area
    /// and volume integrals used on this thread.
    pub fn integration_rules() -> u64 {
        crate::ffi::bridge::test_integration_rules()
    }

    /// The work of the tight bounding box on this thread beyond OCCT's own face boxes: one
    /// unit per surface point (with or without derivatives) and per point classified against
    /// a face. Compare with 15 × [`integration_rules`] (15 surface points per rule).
    pub fn bbox_evaluations() -> u64 {
        crate::ffi::bridge::test_bbox_evaluations()
    }

    /// The number of OCCT draft builds that started on this thread. One `draft` takes more
    /// than one when it tries other places for the seams of its round faces.
    pub fn draft_builds() -> u64 {
        crate::ffi::bridge::test_draft_builds()
    }

    /// Makes the next `results` profile booleans on this thread see every merged result, and
    /// every repair of it, as one whose area differs from the area of the OCCT boolean.
    pub fn inject_profile_area_change(results: usize) {
        crate::ffi::bridge::test_inject_profile_area_change(results);
    }

    /// The triangulation runs of the face check of fillet and chamfer results on this thread,
    /// and the number of faces in them.
    pub fn fillet_triangulations() -> (u64, u64) {
        (
            crate::ffi::bridge::test_mesh_check_runs(),
            crate::ffi::bridge::test_mesh_check_faces(),
        )
    }

    /// Makes the face check of the next `results` fillet or chamfer results on this thread
    /// report a face the feature made as one that cannot be triangulated.
    pub fn inject_unmeshable(results: usize) {
        crate::ffi::bridge::test_inject_unmeshable(results);
    }

    /// The triangulation runs of the face check of union, difference and intersection results
    /// on this thread, and the number of faces in them.
    pub fn boolean_triangulations() -> (u64, u64) {
        (
            crate::ffi::bridge::test_boolean_mesh_check_runs(),
            crate::ffi::bridge::test_boolean_mesh_check_faces(),
        )
    }

    /// The BRepMesh runs of the face checks of features and booleans on this thread: one per
    /// check whose faces all mesh at the export tolerance, more when finer deflections ran.
    pub fn check_meshings() -> u64 {
        crate::ffi::bridge::test_check_meshings()
    }

    /// Makes the face check of the next `results` union, difference or intersection results
    /// on this thread report a face the boolean made or changed as one that cannot be
    /// triangulated.
    pub fn inject_unmeshable_boolean(results: usize) {
        crate::ffi::bridge::test_inject_unmeshable_boolean(results);
    }

    /// Makes the next `runs` triangulation runs on this thread that test whether each face's
    /// triangles cover it (the face check of fillet, chamfer and boolean results, and
    /// `mesh` / `mesh_solids` for STL, 3MF and PNG) see every face's triangles with twice
    /// their area, so every face fails that test.
    pub fn inject_mesh_area_miss(runs: usize) {
        crate::ffi::bridge::test_inject_mesh_area_miss(runs);
    }

    /// Leaves the next `faces` invalid faces of profile booleans on this thread as they are:
    /// a boundary that touches itself is not split into simple wires.
    pub fn inject_unsplit_profile(faces: usize) {
        crate::ffi::bridge::test_inject_unsplit_profile(faces);
    }

    /// Makes the next call of the long kernel operation `op` on this thread enter and leave
    /// OCCT error-handler scopes (`OCC_CATCH_SIGNALS`) in an endless loop inside its deadline
    /// guard, as an OCCT loop over guarded evaluations would. `op` is a name of
    /// [`crate::deadline::OPS`].
    pub fn inject_scope_loop(op: &str) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        crate::ffi::bridge::test_inject_scope_loop(op);
    }

    /// Makes the next call of the long kernel operation `op` on this thread throw and catch
    /// an OCCT exception in an endless loop inside its deadline guard, as an OCCT loop over
    /// failing evaluations would. `op` is a name of [`crate::deadline::OPS`].
    pub fn inject_throw_loop(op: &str) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        crate::ffi::bridge::test_inject_throw_loop(op);
    }

    /// Makes the next call of the long kernel operation `op` on this thread wait inside a
    /// function that the allocator calls (macOS: a malloc zone of the test), as kernel code
    /// does when the allocator calls the system and holds its lock. The wait ends after 3
    /// refused stop attempts; then the call spins until it is stopped. `op` is a name of
    /// [`crate::deadline::OPS`].
    pub fn inject_allocator_wait(op: &str) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        crate::ffi::bridge::test_inject_allocator_wait(op);
    }

    /// True when the last stop on this thread jumped out of the wait of
    /// [`inject_allocator_wait`], with the allocator's frame still on the stack. Clears it.
    pub fn stopped_in_allocator() -> bool {
        crate::ffi::bridge::test_stopped_in_allocator()
    }

    /// A place in the deadline guard of a long operation, outside the scope a stop jumps to,
    /// while the watchdog still runs.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum StopWindow {
        /// The watchdog runs, the operation has not started.
        BeforeStart,
        /// The operation spins, a first stop has left it, the watchdog has not ended.
        AfterStop,
        /// The operation failed with its own exception, the watchdog has not ended.
        AfterFailure,
    }

    /// Makes the next call of the long kernel operation `op` on this thread wait in `window`
    /// until a stop attempt of the watchdog reaches the thread there. The wait has no time
    /// limit, so the outcome does not depend on the machine's load. `op` is a name of
    /// [`crate::deadline::OPS`], and the call must run in a time window.
    pub fn inject_stop_at(op: &str, window: StopWindow) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        crate::ffi::bridge::test_inject_stop_at(
            op,
            window == StopWindow::BeforeStart,
            window == StopWindow::AfterFailure,
        );
    }

    /// The number of watchdog threads of the deadline guards that have not ended, on every
    /// thread of this process. 0 when no long operation runs.
    pub fn live_watchdogs() -> u64 {
        crate::ffi::bridge::test_live_watchdogs()
    }

    /// Makes the calls `calls` (1 = the next one) of the long kernel operation `op` on this
    /// thread sleep `seconds` inside their deadline guard before they run, as a thread that
    /// waits for a CPU on a loaded machine. The active window drops it when it ends. `op` is
    /// a name of [`crate::deadline::OPS`].
    pub fn inject_stall(op: &str, calls: std::ops::Range<usize>, seconds: f64) {
        assert!(
            crate::deadline::OPS.contains(&op),
            "`{op}` is not a long operation"
        );
        assert!(calls.start >= 1, "calls count from 1");
        crate::ffi::bridge::test_inject_stall(op, calls.start, calls.end, seconds.max(0.0));
    }

    /// Makes the next `shell` fallback, on any thread, that builds a fillet wait before it
    /// until [`release_shell_fillet`]: a point where another thread can look at the shell
    /// in the middle of its fallbacks.
    pub fn hold_shell_fillet() {
        crate::ffi::bridge::test_hold_shell_fillet();
    }

    /// True while a `shell` fallback waits at the hold of [`hold_shell_fillet`].
    pub fn shell_fillet_held() -> bool {
        crate::ffi::bridge::test_shell_fillet_held()
    }

    /// Ends the wait of the `shell` fallback held by [`hold_shell_fillet`].
    pub fn release_shell_fillet() {
        crate::ffi::bridge::test_release_shell_fillet();
    }

    /// True when some thread holds the lock that makes fillet, chamfer and shell builds
    /// run one at a time in this process (OCCT's fillet code keeps state that is not
    /// thread-local).
    pub fn edge_feature_locked() -> bool {
        crate::ffi::bridge::test_edge_feature_locked()
    }

    /// Whether two different faces or edges of `shape` cross or touch away from their common
    /// boundaries (OCCT's self-interference check, with no time budget). `BRepCheck_Analyzer`,
    /// and so [`crate::Metrics::valid`], does not see this. A face that OCCT reports against
    /// itself does not count: the report can be wrong for a small corner patch.
    pub fn self_intersects(shape: &crate::OcctShape) -> Result<bool, KernelError> {
        crate::ffi::bridge::test_self_intersects(shape.inner())
            .map_err(|e| crate::occt_err("self_intersects()".to_string(), e, ""))
    }

    /// Overrides the switch `CADAI_LIFT_TIME_LIMITS` on this thread: `Some(true)` lifts the
    /// time limits that no caller set ([`crate::deadline::limits_lifted`]), `Some(false)`
    /// keeps them (a check that tests one of them), `None` lets the env var decide.
    pub fn set_limits_lifted(lifted: Option<bool>) {
        crate::ffi::bridge::set_limits_lifted(match lifted {
            None => -1,
            Some(false) => 0,
            Some(true) => 1,
        });
    }
}

/// The time limit of the long kernel operations (booleans, fillet, chamfer, shell, offset,
/// extrude, revolve, sweep, loft, draft, STEP export and import, meshing).
///
/// A [`Scope`] sets a time window on this thread. A long operation that is still running
/// when the window ends is stopped and returns an `Err` whose message names the operation,
/// the limit and the elapsed time, and gives a way out; [`KernelError::is_deadline`] is true
/// for it. Once the window is spent, every further long operation in it fails at once.
pub mod deadline {
    use std::marker::PhantomData;
    use std::time::Duration;

    use crate::KernelError;

    /// The time window of one evaluation when the caller sets none.
    pub const DEFAULT_LIMIT: Duration = Duration::from_secs(60);

    /// A limit that never runs out in practice (about 116 days).
    pub const LIFTED: Duration = Duration::from_secs(10_000_000);

    /// True when the time limits that no caller set never run out: the env var
    /// `CADAI_LIFT_TIME_LIMITS=1` (set by `scripts/gate.sh`, so a check does not depend on
    /// the machine's load), or this thread's override
    /// ([`crate::testing::set_limits_lifted`]). Lifted: the default window, the probe
    /// limits of a diagnosis, the overtime trial budget, the radius-note search budget, the
    /// draft's own limit, the
    /// self-intersection check budgets and the slicer `--help` limit. Limits a caller sets
    /// (`Scope::start`, `--timeout`, a test hook) stay in force.
    pub fn limits_lifted() -> bool {
        crate::ffi::bridge::limits_lifted()
    }

    /// The window of one evaluation when the caller sets none: [`DEFAULT_LIMIT`], or
    /// [`LIFTED`] while [`limits_lifted`].
    pub fn default_limit() -> Duration {
        if limits_lifted() {
            LIFTED
        } else {
            DEFAULT_LIMIT
        }
    }

    /// The long operations under the limit, by the names that errors use.
    pub const OPS: &[&str] = &[
        "union",
        "difference",
        "intersection",
        "fillet",
        "chamfer",
        "shell",
        "offset2d",
        "fillet2d",
        "profile boolean",
        "extrude",
        "revolve",
        "sweep",
        "loft",
        "draft",
        "STEP export",
        "STEP import",
        "mesh",
    ];

    /// A time window on this thread; it ends when the value is dropped. A scope started
    /// while another one is active on the thread changes nothing: the outer window wins.
    pub struct Scope {
        owner: bool,
        /// The window belongs to this thread: a `Scope` is neither `Send` nor `Sync`.
        _thread: PhantomData<*const ()>,
    }

    impl Scope {
        /// Starts a window of `limit` from now, unless one is already active.
        pub fn start(limit: Duration) -> Scope {
            let owner = !crate::ffi::bridge::deadline_is_open();
            if owner {
                crate::ffi::bridge::deadline_open(limit.as_secs_f64());
            }
            Scope {
                owner,
                _thread: PhantomData,
            }
        }
    }

    impl Drop for Scope {
        fn drop(&mut self) {
            if self.owner {
                crate::ffi::bridge::deadline_close();
            }
        }
    }

    /// Trial operations inside the active window (e.g. the diagnosis of a failed fillet):
    /// each long operation gets at most `call_limit`, its stop is not the window's hit
    /// ([`take_hit`]), and after one stop every further long operation of the probe fails
    /// at once with a deadline error. The probe ends when the value is dropped. Without a
    /// window, or inside another probe, it changes nothing.
    pub struct Probe {
        owner: bool,
        _thread: PhantomData<*const ()>,
    }

    impl Probe {
        pub fn start(call_limit: Duration) -> Probe {
            Probe {
                owner: crate::ffi::bridge::deadline_probe_open(call_limit.as_secs_f64()),
                _thread: PhantomData,
            }
        }

        /// True when a long operation was stopped in this probe.
        pub fn stopped(&self) -> bool {
            self.owner && crate::ffi::bridge::deadline_probe_stopped()
        }
    }

    impl Drop for Probe {
        fn drop(&mut self) {
            if self.owner {
                crate::ffi::bridge::deadline_probe_close();
            }
        }
    }

    /// Runs `f` as a trial of its own in the open probe: a long operation of `f` that the
    /// probe's call limit stops does not stop the probe, so later long operations of the
    /// probe get the full call limit again. Also whether such a stop happened in `f`. A probe
    /// already stopped before `f`, or a window that ran out, stays as it is (`false`).
    /// Without a probe it just runs `f`.
    pub fn trial<R>(f: impl FnOnce() -> R) -> (R, bool) {
        use crate::ffi::bridge;
        let before = bridge::deadline_probe_stopped();
        let out = f();
        let here = !before && bridge::deadline_probe_stopped() && !bridge::deadline_window_spent();
        if here {
            bridge::deadline_probe_unstop();
        }
        (out, here)
    }

    /// True when a window is active on this thread and has no time left: every long
    /// operation is refused before it starts.
    pub fn window_spent() -> bool {
        crate::ffi::bridge::deadline_window_spent()
    }

    /// The longest trial after a long operation used up the window ([`overtime_budget`]).
    pub const OVERTIME_MAX: Duration = Duration::from_secs(15);

    /// The time of one trial after a long operation used up the active window ([`overtime`]):
    /// a quarter of the window's limit, at most [`OVERTIME_MAX`]; [`LIFTED`] while
    /// [`limits_lifted`]. `None` without a window.
    pub fn overtime_budget() -> Option<Duration> {
        let limit = crate::ffi::bridge::deadline_limit();
        if limit <= 0.0 {
            return None;
        }
        if limits_lifted() {
            return Some(LIFTED);
        }
        Some(Duration::from_secs_f64(limit / 4.0).min(OVERTIME_MAX))
    }

    /// Runs `f` as one trial past the end of a window that ran out: each long operation of
    /// `f` gets `limit` from the start of its call, as in a [`Probe`] (a stop is not the window's hit, and after one stop
    /// every further long operation of `f` fails at once). The window is spent again
    /// afterwards. Returns the output of `f` and whether a long operation of `f` was stopped;
    /// `None`, and `f` does not run, without a window, inside a probe, or while the window has
    /// time left.
    pub fn overtime<R>(limit: Duration, f: impl FnOnce() -> R) -> Option<(R, bool)> {
        use crate::ffi::bridge;
        if !bridge::deadline_overtime_open(limit.as_secs_f64()) {
            return None;
        }
        struct Close;
        impl Drop for Close {
            fn drop(&mut self) {
                crate::ffi::bridge::deadline_overtime_close();
            }
        }
        let _close = Close;
        let out = f();
        Some((out, bridge::deadline_probe_stopped()))
    }

    /// The first deadline error of the active window, if one happened; it is returned once.
    pub fn take_hit() -> Option<KernelError> {
        let hit = crate::ffi::bridge::deadline_take_hit();
        (!hit.is_empty()).then(|| KernelError {
            op: "time limit".to_string(),
            message: hit,
        })
    }

    /// The start of every deadline message.
    pub(crate) const MARK: &str = "the kernel did not finish `";
}

impl KernelError {
    /// True when the operation was stopped by the time limit of [`deadline`].
    pub fn is_deadline(&self) -> bool {
        self.message.starts_with(deadline::MARK)
    }

    /// True when a fillet, chamfer or boolean was refused because a face of its result cannot
    /// be triangulated. The message names the face.
    pub fn is_unmeshable(&self) -> bool {
        self.message.starts_with(UNMESHABLE_MARK)
    }

    /// The error of a boolean `op` whose result holds no solid. The message states only
    /// that fact: why it is empty depends on the operands, which the caller can measure.
    pub fn empty_result(op: impl Into<String>) -> Self {
        KernelError {
            op: op.into(),
            message: format!("{EMPTY_RESULT}."),
        }
    }

    /// True when a boolean gave a result with no solid ([`KernelError::empty_result`]).
    pub fn is_empty_result(&self) -> bool {
        self.message.starts_with(EMPTY_RESULT)
    }

    /// The contours that OCCT reports as failed in a failed fillet
    /// (`BRepFilletAPI_MakeFillet::FaultyContour`), in OCCT's order; empty when OCCT
    /// reports none or the error is not a fillet failure.
    pub fn fillet_faults(&self) -> Vec<FilletFault> {
        let Some((_, rest)) = self.message.split_once(FAULTS_MARK) else {
            return Vec::new();
        };
        let mut faults = Vec::new();
        let mut rest = rest.trim_start();
        while let Some(group) = rest.strip_prefix("[edges ") {
            let Some((inside, after)) = group.split_once(']') else {
                break;
            };
            let Some((edges, status)) = inside.split_once(": ") else {
                break;
            };
            let Ok(edges) = edges
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<usize>, _>>()
            else {
                break;
            };
            let status = [
                FilletFaultStatus::NoStartingSolution,
                FilletFaultStatus::WalkingFailure,
                FilletFaultStatus::TwistedSurface,
            ]
            .into_iter()
            .find(|s| s.text() == status)
            .unwrap_or(FilletFaultStatus::Error);
            faults.push(FilletFault { edges, status });
            rest = after.trim_start();
        }
        faults
    }

    /// The message without the faulty-contour list of [`Self::fillet_faults`].
    pub fn without_fillet_faults(&self) -> KernelError {
        let message = match self.message.split_once(FAULTS_MARK) {
            Some((head, rest)) => {
                let tail = &rest[rest.rfind(']').map_or(0, |i| i + 1)..];
                format!("{}{}", head.trim_end().trim_end_matches('.'), tail)
            }
            None => self.message.clone(),
        };
        KernelError {
            op: self.op.clone(),
            message,
        }
    }
}

/// Start of the faulty-contour list of [`KernelError::fillet_faults`]; the shim writes it.
const FAULTS_MARK: &str = "OCCT's failing contours:";

/// OCCT's status of a fillet contour that failed (`ChFiDS_ErrorStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilletFaultStatus {
    /// `ChFiDS_StartsolFailure`: OCCT finds no starting section of the round.
    NoStartingSolution,
    /// `ChFiDS_WalkingFailure`: the round's surface cannot be followed along the contour.
    WalkingFailure,
    /// `ChFiDS_TwistedSurface`: the round's surface twists.
    TwistedSurface,
    /// `ChFiDS_Error` or any other status.
    Error,
}

impl FilletFaultStatus {
    /// The status in words: "no starting solution", "walking failure", "twisted surface",
    /// "error".
    pub fn text(self) -> &'static str {
        match self {
            Self::NoStartingSolution => "no starting solution",
            Self::WalkingFailure => "walking failure",
            Self::TwistedSurface => "twisted surface",
            Self::Error => "error",
        }
    }
}

/// A contour of a failed fillet that OCCT reports as failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilletFault {
    /// The edges of the contour, as indices into [`Kernel::edges`] of the filleted shape.
    pub edges: Vec<usize>,
    pub status: FilletFaultStatus,
}

/// Start of the message of [`KernelError::is_unmeshable`]; the shim writes it.
const UNMESHABLE_MARK: &str = "a face of the result cannot be triangulated";

/// Start of the message of a boolean that gives no solid.
const EMPTY_RESULT: &str = "the result is empty (no solid)";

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
        // The faulty-contour list holds raw edge indices, which no reader can select by.
        let message = if self.message.contains(FAULTS_MARK) {
            self.without_fillet_faults().message
        } else {
            self.message.clone()
        };
        write!(f, "{} failed: {message}", self.op)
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

/// Geometry type of a face (surface) or an edge (curve).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GeomKind {
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Torus,
    Line,
    Circle,
    Ellipse,
    /// Bezier and B-spline surfaces or curves.
    Spline,
    /// Any other surface or curve.
    Other,
}

impl GeomKind {
    /// Lowercase name, as used by selectors (`type="circle"`).
    pub fn name(self) -> &'static str {
        match self {
            GeomKind::Plane => "plane",
            GeomKind::Cylinder => "cylinder",
            GeomKind::Cone => "cone",
            GeomKind::Sphere => "sphere",
            GeomKind::Torus => "torus",
            GeomKind::Line => "line",
            GeomKind::Circle => "circle",
            GeomKind::Ellipse => "ellipse",
            GeomKind::Spline => "spline",
            GeomKind::Other => "other",
        }
    }
}

/// Description of one face or edge of a shape.
#[derive(Debug, Clone, PartialEq)]
pub struct SubShape {
    pub kind: GeomKind,
    /// Tags of the features that created this face or edge, sorted, without duplicates.
    pub tags: Vec<String>,
    /// Names of the statements that moved, grouped or cut with the shape this face or edge
    /// comes from ([`Kernel::marked`]), sorted, without duplicates.
    pub made_by: Vec<String>,
    /// Centre of mass (of the face area or the edge length).
    pub center: [f64; 3],
    /// Area of a face, length of an edge.
    pub size: f64,
    /// Radius of a cylinder, sphere or circle.
    pub radius: Option<f64>,
    /// Outward unit normal of a planar face.
    pub normal: Option<[f64; 3]>,
    /// Unit direction of a line edge (its sign is arbitrary).
    pub direction: Option<[f64; 3]>,
    /// Unit axis of a cylinder, cone or circle (its sign is arbitrary).
    pub axis: Option<[f64; 3]>,
    /// A point on the axis of a cylinder, cone or circle; the centre of a sphere.
    pub origin: Option<[f64; 3]>,
    pub bbox: BBox,
}

/// The part of a shape that a distance query measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistPart {
    /// The whole shape.
    Whole,
    /// The face with this index into [`Kernel::faces`].
    Face(usize),
    /// The edge with this index into [`Kernel::edges`].
    Edge(usize),
}

/// A sketch plane. Local 2D point `[u, v]` is `origin + u·x_dir + v·(normal × x_dir)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub origin: [f64; 3],
    /// Unit local x axis, perpendicular to `normal`.
    pub x_dir: [f64; 3],
    /// Unit normal; extrusions with a positive distance go this way.
    pub normal: [f64; 3],
}

/// A boolean of two profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileOp {
    Union,
    Difference,
    Intersection,
}

/// A boolean of two solids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOp {
    Union,
    Difference,
    Intersection,
}

/// A changed run of a solid boolean, for operands whose faces nearly coincide or touch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BooleanRetry {
    /// Faces, edges and vertices closer than this distance count as coincident.
    Fuzzy(f64),
    /// Glue mode (`BOPAlgo_GlueShift`) for operands that share faces.
    Glue,
    /// Every closed face of both operands is split along its seam and the opposite line first.
    SplitSeams,
}

/// One piece of a profile path, in plane coordinates. Each piece starts where the previous
/// one ends.
#[derive(Debug, Clone, PartialEq)]
pub enum Segment {
    /// Straight line to the point.
    Line([f64; 2]),
    /// Circular arc through `through` to `to`.
    Arc { through: [f64; 2], to: [f64; 2] },
    /// Interpolating B-spline through the points `through` (may be empty) to `to`
    /// (`GeomAPI_Interpolate`, as build123d `Spline`). `tangents`: directions at the start
    /// and the end; only their directions count (their length is scaled to the curve).
    Spline {
        through: Vec<[f64; 2]>,
        to: [f64; 2],
        tangents: Option<[[f64; 2]; 2]>,
    },
}

impl Segment {
    /// End point of the piece.
    pub fn end(&self) -> [f64; 2] {
        match *self {
            Segment::Line(to) | Segment::Arc { to, .. } | Segment::Spline { to, .. } => to,
        }
    }
}

/// One piece of a 3D sweep path, in global coordinates. Each piece starts where the previous
/// one ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathSegment {
    /// Straight line to the point.
    Line([f64; 3]),
    /// Circular arc through `through` to `to`.
    Arc { through: [f64; 3], to: [f64; 3] },
    /// Helix about the +Z axis through `base`, as build123d `Helix`: it starts at
    /// `base + [radius, 0, 0]` and rises `pitch` per turn up to `height`, counter-clockwise
    /// seen from +Z (right-hand) or clockwise (`left_hand`). Only as the single piece of a
    /// path that starts at its start point.
    Helix {
        base: [f64; 3],
        pitch: f64,
        height: f64,
        radius: f64,
        left_hand: bool,
    },
}

impl PathSegment {
    /// End point of the piece.
    pub fn end(&self) -> [f64; 3] {
        match *self {
            PathSegment::Line(to) | PathSegment::Arc { to, .. } => to,
            PathSegment::Helix {
                base,
                pitch,
                height,
                radius,
                left_hand,
            } => {
                let a = helix_angle(pitch, height, left_hand);
                [
                    base[0] + radius * a.cos(),
                    base[1] + radius * a.sin(),
                    base[2] + height,
                ]
            }
        }
    }
}

/// Angle (radians, counter-clockwise from +X seen from +Z) of a helix point at `height`.
pub fn helix_angle(pitch: f64, height: f64, left_hand: bool) -> f64 {
    let a = std::f64::consts::TAU * height / pitch;
    if left_hand {
        -a
    } else {
        a
    }
}

/// One end of an edge: the point and the unit tangent along the curve's parameter direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeEnd {
    pub point: [f64; 3],
    pub tangent: [f64; 3],
}

/// The surface of a face at a tangent contact (see [`Kernel::tangent_contacts`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContactSurface {
    Plane,
    /// `concave`: the outward normal points to the axis (a hole wall).
    Cylinder {
        radius: f64,
        concave: bool,
    },
    Other,
}

/// A vertex where two faces touch with the same normal (see [`Kernel::tangent_contacts`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TangentContact {
    pub point: [f64; 3],
    /// The outward normal both faces share at the point.
    pub normal: [f64; 3],
    /// The two faces that touch.
    pub surfaces: [ContactSurface; 2],
    /// Indices of the two faces into [`Kernel::faces`], in the order of `surfaces`.
    pub faces: [usize; 2],
}

/// A vertex where a convex edge continues a concave edge (see [`Kernel::tangent_junctions`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TangentJunction {
    pub point: [f64; 3],
    /// Two faces at the junction are planes on one plane with opposite normals: a cut face
    /// that ends on the plane of an outer face (a window cut up to a plate top that also
    /// cuts a wall rising from that plate).
    pub flush: bool,
}

/// Two edges with one face between them (see [`Kernel::narrow_gaps`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeGap {
    /// Indices into [`Kernel::edges`], smaller first.
    pub edges: [usize; 2],
    /// Distance between the closest points of the two edges.
    pub distance: f64,
}

/// A face at the end of an edge that is narrow there (see [`Kernel::end_ledges`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndLedge {
    /// Index into [`Kernel::edges`].
    pub edge: usize,
    /// Index into [`Kernel::faces`].
    pub face: usize,
    /// Distance from the end vertex to the face edges that do not touch it.
    pub width: f64,
}

/// A face at an open end of a chain of edges (see [`Kernel::end_walls`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndWall {
    /// Index into [`Kernel::faces`].
    pub face: usize,
    /// The end vertex.
    pub point: [f64; 3],
}

/// A corner between two edges that blocks a fillet at a wall (see
/// [`Kernel::blocked_corners`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnmetCorner {
    pub point: [f64; 3],
    /// The edge below the corner is square to both edges, as at a corner of an extruded
    /// sketch.
    pub upright: bool,
}

/// A face beside an edge that is narrow across it (see [`Kernel::side_widths`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SideWidth {
    /// Index into [`Kernel::edges`].
    pub edge: usize,
    /// Index into [`Kernel::faces`].
    pub face: usize,
    /// Smallest distance from the points at 1/4, 1/2 and 3/4 of the edge to the face edges
    /// that share no vertex with it (a face narrow only at an end of the edge is not
    /// counted: that is a ledge, see [`Kernel::end_ledges`]).
    pub width: f64,
    /// Midpoint of that gap.
    pub point: [f64; 3],
}

/// Outcome of [`Kernel::fillet_relieved`].
#[derive(Debug, Clone, PartialEq)]
pub enum RelievedFillet<S> {
    /// The rounded shape.
    Done(S),
    /// OCCT cannot close the rounds at one corner.
    Blocked(BlockedCorner),
}

/// A corner where OCCT cannot close the rounds that meet there.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockedCorner {
    pub point: [f64; 3],
    /// The rounded edges that end at the corner (indices into [`Kernel::edges`]), also the
    /// ones not selected that continue a selected edge tangentially.
    pub edges: Vec<usize>,
}

/// How the faces on both sides of an edge meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeJoin {
    /// The faces meet at an angle: the edge has a corner to fillet or chamfer.
    Sharp,
    /// The edge closes one periodic face (the seam line of a cylinder or a sphere).
    Seam,
    /// Two faces meet tangent (G1) along the edge, e.g. a line tangent to an arc: the exact
    /// test passes, or the outward normals agree within 1e-3 rad at 5 points along it.
    Smooth,
}

/// Why a shell cannot be made (see [`Kernel::shell_obstacle`]). Faces are indices into
/// [`Kernel::faces`].
#[derive(Debug, Clone, PartialEq)]
pub enum ShellObstacle {
    /// The open face `open` joins the kept face `face` along a smooth (tangent) edge, and
    /// the shell failed: the offset cannot open such a face, and the cavity cut works only
    /// for a planar face whose closed part has an inward offset at this thickness.
    SmoothOpenFace { open: usize, face: usize },
    /// Convex rounds (face, radius) with a radius not larger than the thickness: their
    /// inward offset collapses to a line or a point.
    SmallRounds(Vec<(usize, f64)>),
}

/// Test hook: forces the CPU-time budget of the self-intersection checks (sweep, loft,
/// shell, offset2d) that run on this thread to `seconds`; `None` restores the default
/// budgets.
/// A budget of 0 stops every check at its first progress poll, so the result carries
/// [`Kernel::self_check_skipped`].
pub fn set_self_check_budget(seconds: Option<f64>) {
    ffi::bridge::set_self_check_budget(seconds.map_or(-1.0, |s| s.max(0.0)));
}

/// Test hook: makes the self-intersection checks that run on this thread sleep `seconds`
/// at their first progress poll, as a thread that waits for a CPU on a loaded machine;
/// `None` removes the stall.
pub fn set_self_check_stall(seconds: Option<f64>) {
    ffi::bridge::set_self_check_stall(seconds.map_or(0.0, |s| s.max(0.0)));
}

/// Test hook: makes the self-intersection checks that run on this thread spin `seconds` of
/// CPU time at their first progress poll, as a check that needs more CPU time on a loaded
/// machine; `None` removes it.
pub fn set_self_check_burn(seconds: Option<f64>) {
    ffi::bridge::set_self_check_burn(seconds.map_or(0.0, |s| s.max(0.0)));
}

/// Test hook: the number of `BRepCheck_Analyzer` runs in this process, on every thread.
pub fn analyzer_runs() -> u64 {
    ffi::bridge::analyzer_runs()
}

/// The text a failed [`Kernel::shell`] adds when it finds no cause: a guess. A caller that
/// finds the cause removes it from the message.
pub fn shell_guess(thickness: f64) -> String {
    format!(
        "The thickness {thickness} is likely too large for the part (the inner walls meet or \
         cross), or a removed face meets the rest at a shape the offset cannot follow. Try a \
         smaller thickness or other open faces."
    )
}

/// The shell hint when a much thinner wall fails too: the thickness is not the cause.
pub fn shell_not_thickness(thinner: f64) -> String {
    format!(
        "A thinner wall ({thinner}) fails too, so the thickness is not the cause: the offset \
         cannot follow the faces around the open faces. Try other open faces (e.g. also open \
         a face that is flush across two parts of a union), or shell each part before the \
         union and unite the hollow parts (this keeps a wall between them)."
    )
}

/// How the two faces of a sharp edge meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concavity {
    /// An outer corner: a fillet removes material.
    Convex,
    /// An inner corner: a fillet adds material.
    Concave,
}

/// Operations a geometry kernel provides. Every constructive operation validates its result.
///
/// Placement: a box has one corner at the origin; a cylinder and a cone stand on the plane
/// z = 0 with the Z axis as their axis; a sphere is centered at the origin.
///
/// Tags: faces and edges carry tags (see [`Kernel::tagged`]). Transforms and booleans pass
/// them on to the faces and edges that come from them (kernel history). After a transform or
/// boolean, an edge also carries the tags of the faces it bounds, so an edge where two
/// features meet carries the tags of both.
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

    /// Mirror image of `shape` about the plane through `origin` with normal `normal` (any
    /// non-zero length). Faces keep their tags and point outward.
    fn mirror(
        &self,
        shape: &Self::Shape,
        origin: [f64; 3],
        normal: [f64; 3],
    ) -> Result<Self::Shape, KernelError>;

    /// `a ∪ b`. As for every boolean below, a face the boolean made or changed that cannot be
    /// triangulated is an error ([`KernelError::is_unmeshable`]), unless the boolean is a
    /// [`Kernel::piece_boolean`].
    fn union(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// Union of all `shapes` in one boolean run, with the checks of `union`. Many disjoint
    /// copies (a pattern) fuse much faster this way than one by one. An empty list is an
    /// error.
    fn union_all(&self, shapes: &[&Self::Shape]) -> Result<Self::Shape, KernelError>;

    /// `a − b`. An empty result is an error.
    fn difference(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// `a ∩ b`. An empty result is an error.
    fn intersection(&self, a: &Self::Shape, b: &Self::Shape) -> Result<Self::Shape, KernelError>;

    /// Volume of `a ∩ b` (0 if it is empty), with no validity check of the intersection: for
    /// checks that compare volumes and confirm a mismatch with `intersection`.
    fn common_volume(&self, a: &Self::Shape, b: &Self::Shape) -> Result<f64, KernelError> {
        match self.intersection(a, b) {
            Ok(s) => self.volume(&s),
            Err(e) if e.is_empty_result() => Ok(0.0),
            Err(e) => Err(e),
        }
    }

    /// `op` of `a` and `b` run with `retry`; the result has the same checks as `union`,
    /// `difference` and `intersection`.
    fn boolean_retry(
        &self,
        op: BooleanOp,
        a: &Self::Shape,
        b: &Self::Shape,
        retry: BooleanRetry,
    ) -> Result<Self::Shape, KernelError>;

    /// `op` of `a` and `b` (run with `retry` if given) for a piece that only feeds a later
    /// boolean with its own checks: the faces need not triangulate (a clip whose plane face
    /// the later union merges into the part's face). The other checks stay.
    fn piece_boolean(
        &self,
        op: BooleanOp,
        a: &Self::Shape,
        b: &Self::Shape,
        retry: Option<BooleanRetry>,
    ) -> Result<Self::Shape, KernelError> {
        match (retry, op) {
            (Some(r), _) => self.boolean_retry(op, a, b, r),
            (None, BooleanOp::Union) => self.union(a, b),
            (None, BooleanOp::Difference) => self.difference(a, b),
            (None, BooleanOp::Intersection) => self.intersection(a, b),
        }
    }

    /// Volume, area, bounding box, topology counts and validity.
    fn metrics(&self, shape: &Self::Shape) -> Result<Metrics, KernelError>;

    /// Volume of the shape (mass properties).
    fn volume(&self, shape: &Self::Shape) -> Result<f64, KernelError>;

    /// `true` if the shape passes the kernel's topology and geometry check.
    fn is_valid(&self, shape: &Self::Shape) -> Result<bool, KernelError>;

    /// Largest tolerance of an edge or a vertex of the shape: how far its edges may be off
    /// their faces and its vertices off their edges.
    fn max_tolerance(&self, shape: &Self::Shape) -> Result<f64, KernelError>;

    /// Copy of `shape` whose every face and edge also carries `tag`.
    fn tagged(&self, shape: &Self::Shape, tag: &str) -> Result<Self::Shape, KernelError>;

    /// Copy of `shape` whose every face and edge also carries `name` in
    /// [`SubShape::made_by`]. The names follow the faces and edges like tags do.
    fn marked(&self, shape: &Self::Shape, name: &str) -> Result<Self::Shape, KernelError>;

    /// `true` if `shape` is the direct result of a sweep, loft, shell, offset2d, fillet or
    /// chamfer whose self-intersection check did not finish: it stopped on its time budget, or
    /// it does not run (a sweep along a helix). Such a result may intersect itself. A fillet or
    /// chamfer runs the check only after it rebuilt a round wall. Copies and later
    /// operations do not keep the flag.
    fn self_check_skipped(&self, shape: &Self::Shape) -> bool;

    /// Faces of the shape, in a fixed order for a given shape.
    fn faces(&self, shape: &Self::Shape) -> Result<Vec<SubShape>, KernelError>;

    /// Edges of the shape without degenerated edges (sphere poles, cone apex), in a fixed
    /// order for a given shape.
    fn edges(&self, shape: &Self::Shape) -> Result<Vec<SubShape>, KernelError>;

    /// Start and end of the edge `edge` (index into [`Kernel::edges`]), in the parameter
    /// direction of its curve.
    fn edge_ends(&self, shape: &Self::Shape, edge: usize) -> Result<[EdgeEnd; 2], KernelError>;

    /// How the faces meet along each edge, in the order of [`Kernel::edges`].
    fn edge_joins(&self, shape: &Self::Shape) -> Result<Vec<EdgeJoin>, KernelError>;

    /// Whether each edge is convex (the solid's corner sticks out) or concave (an inner
    /// corner), in the order of [`Kernel::edges`]; `None` for seams, smooth edges and edges
    /// without an answer.
    fn edge_concavity(&self, shape: &Self::Shape) -> Result<Vec<Option<Concavity>>, KernelError>;

    /// The angle in degrees between the outward normals of each edge's two faces at the
    /// middle of the edge (0 for a smooth edge, 90 for a box edge), in the order of
    /// [`Kernel::edges`]; `None` for edges without two faces or without normals there.
    fn edge_bends(&self, shape: &Self::Shape) -> Result<Vec<Option<f64>>, KernelError>;

    /// Vertices where two faces touch with the same normal and no smooth edge joins them
    /// there (a cylinder tangent to a plane face at one point). Fillets and offsets cannot
    /// run through such a point. With `by_normals`, an edge whose faces' normals agree within
    /// 1e-3 rad along it also counts as smooth: an approximated fillet seam on a drafted or
    /// sphere face that the exact G1 test rejects (used by the shell diagnosis).
    fn tangent_contacts(
        &self,
        shape: &Self::Shape,
        by_normals: bool,
    ) -> Result<Vec<TangentContact>, KernelError>;

    /// Sharp edges (indices into [`Kernel::edges`]) where a round ends: a vertex of the edge
    /// lies on one of the `rounds` faces, and neither face of the edge is a round or an
    /// `open` face (face indices into [`Kernel::faces`]). A shell cannot always offset a
    /// round that runs into a sharp edge.
    fn round_end_edges(
        &self,
        shape: &Self::Shape,
        rounds: &[usize],
        open: &[usize],
    ) -> Result<Vec<usize>, KernelError>;

    /// Vertices where a convex edge continues a concave edge (their directions at the vertex
    /// are within 10°): a plate side tangent or nearly tangent to a boss wall. A fillet
    /// cannot run from convex to concave.
    fn tangent_junctions(&self, shape: &Self::Shape) -> Result<Vec<TangentJunction>, KernelError>;

    /// Faces that share an edge with the face `face` (index into [`Kernel::faces`]), as
    /// sorted indices into [`Kernel::faces`], without `face` itself.
    fn face_neighbours(&self, shape: &Self::Shape, face: usize) -> Result<Vec<usize>, KernelError>;

    /// Edges that bound the face `face` (index into [`Kernel::faces`]), as sorted indices
    /// into [`Kernel::edges`].
    fn face_edges(&self, shape: &Self::Shape, face: usize) -> Result<Vec<usize>, KernelError>;

    /// Pairs of the edges `edges` (indices into [`Kernel::edges`]) that bound one face, do not
    /// touch, are less than `max` apart, and have that face between their closest points:
    /// fillets of both with a radius above half the gap overlap on that face.
    fn narrow_gaps(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<EdgeGap>, KernelError>;

    /// Faces at the ends of the edges `edges` (indices into [`Kernel::edges`]) that hold the
    /// end vertex but not the edge, and are less than `max` wide at the vertex: a fillet of
    /// the edge must end on such a face and needs room there (a ledge under an overhang).
    fn end_ledges(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<EndLedge>, KernelError>;

    /// Walls at the open ends of the chains of the edges `edges` (indices into
    /// [`Kernel::edges`]): at a vertex that only one of the edges touches and where no other
    /// edge continues it tangentially, the faces that hold the vertex but none of the edges.
    /// A fillet of the chain must end against them.
    fn end_walls(&self, shape: &Self::Shape, edges: &[usize]) -> Result<Vec<EndWall>, KernelError>;

    /// Corners between two of the convex edges `edges` (indices into [`Kernel::edges`]) that
    /// block the kernel's own fillet of a chain that ends at a wall: its rounds meet at
    /// tangent joins, at convex corners between planes, and at sharp inner corners of lines
    /// between planes that lean by the same angle, not at any other corner.
    fn blocked_corners(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
    ) -> Result<Vec<UnmetCorner>, KernelError>;

    /// Faces that hold one of the edges `edges` (indices into [`Kernel::edges`]) and are
    /// less than `max` wide across it: the round of the edge must touch such a face `radius`
    /// away from the edge and runs off it (a hub wall that ends just above a web).
    fn side_widths(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<SideWidth>, KernelError>;

    /// Copy of `shape` with the edges `edges` (indices into [`Kernel::edges`]) rounded with
    /// `radius`. The new faces and their edges carry `tag` (none if `tag` is empty); the other
    /// faces and edges keep their tags.
    fn fillet(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        radius: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError>;

    /// [`Kernel::fillet`] with the radius `relief` on the edges `relieved` (selected edges or
    /// their tangent continuations) and `radius` on all others; a relieved edge changes to
    /// `radius` toward an end where another edge continues it. Plain OCCT, without the
    /// fallbacks of `fillet`, but it names the corner that OCCT cannot close. A result that is
    /// invalid, cannot be triangulated or has a tolerance above 1e-3 (or above that of
    /// `shape`) is an error.
    fn fillet_relieved(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        radius: f64,
        relieved: &[usize],
        relief: f64,
        tag: &str,
    ) -> Result<RelievedFillet<Self::Shape>, KernelError>;

    /// Copy of `shape` with the edges `edges` (indices into [`Kernel::edges`]) bevelled by
    /// `distance` on both adjacent faces. Tags as for [`Kernel::fillet`].
    fn chamfer(
        &self,
        shape: &Self::Shape,
        edges: &[usize],
        distance: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError>;

    /// Planar face bounded by the closed path that starts at `start` and follows `segments`
    /// on `plane`. The last segment must end at `start`. An open, self-intersecting or
    /// zero-area path is an error.
    fn make_profile(
        &self,
        plane: &Plane,
        start: [f64; 2],
        segments: &[Segment],
    ) -> Result<Self::Shape, KernelError>;

    /// Unit direction of travel at the end of the spline piece `seg` that starts at `from`,
    /// in plane coordinates. `seg` must be a [`Segment::Spline`].
    fn spline_end_direction(&self, from: [f64; 2], seg: &Segment) -> Result<[f64; 2], KernelError>;

    /// Points of the spline piece `seg` that starts at `from`, at the curve parameters
    /// i/n of its range for i = 1..n-1 (its ends left out), in plane coordinates. `seg` must
    /// be a [`Segment::Spline`]; `n >= 2`.
    fn spline_samples(
        &self,
        from: [f64; 2],
        seg: &Segment,
        n: u32,
    ) -> Result<Vec<[f64; 2]>, KernelError>;

    /// Growth body of a rib along the open path that starts at `start` and follows `path` on
    /// `plane`: the section across the path is `thickness` wide (symmetric about `plane`) at
    /// the path and `thickness + 2·d·tan(draft_deg)` wide at the distance `d` along the plane
    /// direction `dir` (unit, plane coordinates), down to `depth`; the section moves along
    /// the path without turning. The caller checks that the path does not turn back across
    /// `dir`. `0 <= draft_deg < 45`.
    #[allow(clippy::too_many_arguments)]
    fn rib_body(
        &self,
        plane: &Plane,
        start: [f64; 2],
        path: &[Segment],
        dir: [f64; 2],
        depth: f64,
        thickness: f64,
        draft_deg: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// The separate solids of `shape`, in a fixed order, without tags.
    fn solids(&self, shape: &Self::Shape) -> Result<Vec<Self::Shape>, KernelError>;

    /// Planar disk of `radius` centered at `center` on `plane`.
    fn make_circle_profile(
        &self,
        plane: &Plane,
        center: [f64; 2],
        radius: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Planar elliptic face centred at `center` on `plane`: semi-axis `rx` along the local x
    /// axis turned `angle_deg` degrees, `ry` across it. The outline is one exact ellipse edge
    /// (a circle when `rx == ry`).
    fn make_ellipse_profile(
        &self,
        plane: &Plane,
        center: [f64; 2],
        rx: f64,
        ry: f64,
        angle_deg: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Planar face profile copied from the face `face` (index into [`Kernel::faces`]) of
    /// `shape`, with its outer and inner boundaries, in place. No tags. A non-planar face is
    /// an error.
    fn face_profile(&self, shape: &Self::Shape, face: usize) -> Result<Self::Shape, KernelError>;

    /// The planar face `profile` grown outward by `distance` > 0 or shrunk inward by
    /// `distance` < 0 in its own plane; holes move the other way. Corners that the offset
    /// opens get round joins (`round = true`) or sharp extended corners. An offset that makes
    /// the profile vanish or splits it into separate regions is an error.
    fn offset_profile(
        &self,
        profile: &Self::Shape,
        distance: f64,
        round: bool,
    ) -> Result<Self::Shape, KernelError>;

    /// Union, difference or intersection of two profiles on one plane (each a planar face or
    /// a compound of planar faces, one per region), with the normal of `a`. The result is one
    /// face (holes allowed), or a compound of one face per region when several separate
    /// regions remain (pieces that meet only at a point are separate). A result with no area
    /// is an error.
    fn profile_boolean(
        &self,
        a: &Self::Shape,
        b: &Self::Shape,
        op: ProfileOp,
    ) -> Result<Self::Shape, KernelError>;

    /// Corners of the planar face `profile` in a fixed order: vertices where two edges meet
    /// with a break in direction. Smooth joints and the seam of a circle are no corners.
    fn profile_corners(&self, profile: &Self::Shape) -> Result<Vec<[f64; 3]>, KernelError>;

    /// The planar face `profile` with the corners `corners` (indices into
    /// [`Kernel::profile_corners`]) rounded with `radius`. A radius that does not fit an edge
    /// is an error.
    fn fillet_profile(
        &self,
        profile: &Self::Shape,
        radius: f64,
        corners: &[usize],
    ) -> Result<Self::Shape, KernelError>;

    /// Solid swept by the planar face `profile` along `vector`. A compound of planar faces (a
    /// profile of several regions) gives a compound of one solid per region.
    fn extrude(&self, profile: &Self::Shape, vector: [f64; 3]) -> Result<Self::Shape, KernelError>;

    /// Solid swept by the planar face `profile` turning `angle_deg` degrees (right-hand rule)
    /// about the axis through `origin` along `axis`. The axis must lie in the profile plane,
    /// and the profile must not cross it (touching is allowed). `0 < |angle_deg| <= 360`.
    fn revolve(
        &self,
        profile: &Self::Shape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<Self::Shape, KernelError>;

    /// Largest distance from `point` to the edges of `shape`, sampled along each edge
    /// (low by at most ~1e-5 of the edge size). For a planar face this is the farthest point
    /// of the face.
    fn farthest_distance(&self, shape: &Self::Shape, point: [f64; 3]) -> Result<f64, KernelError>;

    /// Minimum distance between the part `a_part` of `a` and the part `b_part` of `b`
    /// (0 when they touch or overlap).
    fn min_distance(
        &self,
        a: &Self::Shape,
        a_part: DistPart,
        b: &Self::Shape,
        b_part: DistPart,
    ) -> Result<f64, KernelError>;

    /// A vertex at `point`.
    fn make_vertex(&self, point: [f64; 3]) -> Result<Self::Shape, KernelError>;

    /// Solid swept by the planar face `profile` along the open path that starts at `start`
    /// and follows `path`. The profile keeps its angle to the path (corrected Frenet frame,
    /// as build123d `sweep`); holes of the profile stay holes. The caller checks that the
    /// joins are tangent and that the profile fits the bends; an invalid result is an error.
    fn sweep(
        &self,
        profile: &Self::Shape,
        start: [f64; 3],
        path: &[PathSegment],
    ) -> Result<Self::Shape, KernelError>;

    /// Number of holes (inner boundaries) of the planar face `profile`.
    fn profile_holes(&self, profile: &Self::Shape) -> Result<usize, KernelError>;

    /// Smallest and largest signed distance `(p − origin) · dir` over the edges of `shape`,
    /// sampled along each edge. `dir` is a unit vector.
    fn extent(
        &self,
        shape: &Self::Shape,
        origin: [f64; 3],
        dir: [f64; 3],
    ) -> Result<[f64; 2], KernelError>;

    /// Solid through the outer boundaries of the planar faces `profiles`, in order
    /// (`BRepOffsetAPI_ThruSections`, as build123d `loft`). `ruled` joins neighbouring
    /// sections with straight faces; otherwise the faces pass smoothly through them. The
    /// caller checks that the sections have no holes and follow each other without crossing;
    /// an invalid result is an error.
    fn loft(&self, profiles: &[&Self::Shape], ruled: bool) -> Result<Self::Shape, KernelError>;

    /// Hollow copy of the solid `shape`: walls `thickness` thick, offset inward from the
    /// faces; the faces `faces` (indices into [`Kernel::faces`]) are removed, so the shell is
    /// open there. The new inner faces and their edges carry `tag` (none if `tag` is empty);
    /// the other faces and edges keep their tags. A planar open face that joins a kept face
    /// smoothly is opened by a cavity cut: the inward offset of the closed part united
    /// with the prism of the face's inner image, run out through the face.
    fn shell(
        &self,
        shape: &Self::Shape,
        faces: &[usize],
        thickness: f64,
        tag: &str,
    ) -> Result<Self::Shape, KernelError>;

    /// A known cause why [`Kernel::shell`] of `shape` with the open faces `faces` and this
    /// `thickness` fails, or `None`. Checked in order: an open face that joins a kept face
    /// smoothly, then convex rounds not larger than the thickness (only when twice the
    /// thickness is below the smallest bounding-box extent, so the walls do not meet, and
    /// a shell with a wall of 0.95 × the smallest such radius works). Empty hint text in
    /// the kernel's own shell error when an obstacle is found: the caller names it.
    fn shell_obstacle(
        &self,
        shape: &Self::Shape,
        faces: &[usize],
        thickness: f64,
    ) -> Result<Option<ShellObstacle>, KernelError>;

    /// `shape` with the faces `faces` (indices into [`Kernel::faces`]) tilted by `angle_deg`
    /// about their intersection lines with the plane `neutral`, so that each makes the angle
    /// `angle_deg` with the direction `pull` (not parallel to the plane; often
    /// `neutral.normal`). A positive angle removes matter on the `pull` side of the plane (an
    /// outer wall leans in, a pocket wall leans out). `0 < |angle_deg| < 90`. Only planar,
    /// cylindrical and conical faces can be drafted; a round face needs its axis along `pull`
    /// and `neutral` perpendicular to it. The drafted faces and their edges carry `tag`
    /// (none if `tag` is empty); the other faces and edges keep their tags.
    fn draft(
        &self,
        shape: &Self::Shape,
        faces: &[usize],
        angle_deg: f64,
        neutral: &Plane,
        pull: [f64; 3],
        tag: &str,
    ) -> Result<Self::Shape, KernelError>;

    /// Writes `shape` as a STEP file (AP214, millimetres). A missing parent directory is an
    /// error.
    fn export_step(&self, shape: &Self::Shape, path: &Path) -> Result<(), KernelError>;

    /// Reads the shape of a STEP file, validated. A compound that holds only one solid comes
    /// back as that solid; other content is kept as it is. STEP stores no tags, so the faces
    /// and edges carry none.
    fn import_step(&self, path: &Path) -> Result<Self::Shape, KernelError>;

    /// Triangle mesh of the surface of `shape`. Every mesh point is on the surface, and the
    /// mesh is within `tolerance` (linear deflection, model units) of it. A face whose
    /// triangles do not cover it (their area differs from the face's by more than the chord
    /// error allows, as in the face check of features) is an error that names the face; so
    /// for `mesh_solids` and `mesh_with_edges`. Angular deflection
    /// [`Deflection::DEFAULT_ANGULAR`].
    fn mesh(&self, shape: &Self::Shape, tolerance: f64) -> Result<Mesh, KernelError> {
        self.mesh_deflected(shape, Deflection::linear(tolerance))
    }

    /// `mesh` with the linear and angular deflection of `deflection`.
    fn mesh_deflected(
        &self,
        shape: &Self::Shape,
        deflection: Deflection,
    ) -> Result<Mesh, KernelError>;

    /// One triangle mesh per solid of `shape`, in the solids' order, each as `mesh` gives it.
    /// A shape without a solid gives one mesh of all its faces.
    fn mesh_solids(&self, shape: &Self::Shape, tolerance: f64) -> Result<Vec<Mesh>, KernelError> {
        self.mesh_solids_deflected(shape, Deflection::linear(tolerance))
    }

    /// `mesh_solids` with the linear and angular deflection of `deflection`.
    fn mesh_solids_deflected(
        &self,
        shape: &Self::Shape,
        deflection: Deflection,
    ) -> Result<Vec<Mesh>, KernelError>;

    /// One triangle mesh per face of `shape`, in the order of [`Kernel::faces`], each as
    /// `mesh` gives it (linear deflection `tolerance`, triangles wound outward).
    fn face_meshes(&self, shape: &Self::Shape, tolerance: f64) -> Result<Vec<Mesh>, KernelError>;

    /// Polylines of the edges of `shape` for drawing, one per edge: the edge points of the
    /// `mesh` triangulation with the same `tolerance`, so they lie on the mesh borders. Seam
    /// edges (an edge closed on its face, e.g. the seam of a cylinder) and degenerated edges
    /// are left out.
    fn edge_lines(
        &self,
        shape: &Self::Shape,
        tolerance: f64,
    ) -> Result<Vec<Vec<[f64; 3]>>, KernelError>;

    /// `mesh` and `edge_lines` of `shape` with the same `tolerance`.
    fn mesh_with_edges(
        &self,
        shape: &Self::Shape,
        tolerance: f64,
    ) -> Result<MeshEdges, KernelError> {
        self.mesh_with_edges_deflected(shape, Deflection::linear(tolerance))
    }

    /// `mesh_with_edges` with the linear and angular deflection of `deflection`.
    fn mesh_with_edges_deflected(
        &self,
        shape: &Self::Shape,
        deflection: Deflection,
    ) -> Result<MeshEdges, KernelError> {
        Ok((
            self.mesh_deflected(shape, deflection)?,
            self.edge_lines(shape, deflection.linear)?,
        ))
    }
}

/// A mesh and the edge polylines of the same triangulation (see [`Kernel::edge_lines`]).
pub type MeshEdges = (Mesh, Vec<Vec<[f64; 3]>>);

/// Deflection of a triangulation: `linear`, the largest distance between mesh and surface
/// (model units), and `angular`, the largest angle between the normals of neighbouring
/// triangles (rad).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deflection {
    pub linear: f64,
    pub angular: f64,
}

impl Deflection {
    /// Angular deflection of [`Kernel::mesh`], rad.
    pub const DEFAULT_ANGULAR: f64 = 0.3;

    /// Linear deflection `linear` with [`Deflection::DEFAULT_ANGULAR`].
    pub fn linear(linear: f64) -> Deflection {
        Deflection {
            linear,
            angular: Self::DEFAULT_ANGULAR,
        }
    }
}

/// Triangle mesh of a shape surface. Triangles wind counter-clockwise seen from outside, so
/// their normals point out of the solid.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub positions: Vec<[f64; 3]>,
    /// Indices into `positions`.
    pub triangles: Vec<[u32; 3]>,
}

/// Kernel backed by OpenCASCADE.
#[derive(Debug, Default, Clone, Copy)]
pub struct OcctKernel;

/// A shape owned by the OCCT kernel. Never null. The shape never changes after it is
/// built, so its measured properties are computed once and kept: a statement may ask
/// for them several times (result check, split check, summary), and on spline-heavy
/// parts one volume integration takes seconds.
pub struct OcctShape {
    ptr: cxx::UniquePtr<ffi::bridge::Shape>,
    metrics: OnceCell<Metrics>,
    volume: OnceCell<f64>,
}

impl OcctShape {
    fn new(ptr: cxx::UniquePtr<ffi::bridge::Shape>) -> Self {
        Self {
            ptr,
            metrics: OnceCell::new(),
            volume: OnceCell::new(),
        }
    }

    /// Surface area as in `metrics`, with `budget` Gauss-Kronrod rules per face instead of
    /// the default. Test hook for the path where the work budget runs out.
    #[doc(hidden)]
    pub fn area_with_budget(&self, budget: i64) -> Result<f64, KernelError> {
        ffi::bridge::area_with_budget(self.inner(), budget)
            .map_err(|e| occt_err("area_with_budget".into(), e, ""))
    }

    fn inner(&self) -> &ffi::bridge::Shape {
        self.ptr
            .as_ref()
            .expect("OcctShape is constructed only from a non-null pointer")
    }
}

fn occt_err(op: String, e: cxx::Exception, hint: &str) -> KernelError {
    if let Some(message) = e.what().strip_prefix("USER_ERROR: ") {
        if message.starts_with(deadline::MARK) || message.starts_with(UNMESHABLE_MARK) {
            return KernelError {
                op,
                message: message.to_string(),
            };
        }
    }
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
        self.checked_or(op, ptr, INVALID_RESULT)
    }

    /// As `checked`, with `invalid` as the message for an invalid result.
    fn checked_or(
        &self,
        op: String,
        ptr: cxx::UniquePtr<ffi::bridge::Shape>,
        invalid: &str,
    ) -> Result<OcctShape, KernelError> {
        if ptr.is_null() {
            return Err(KernelError {
                op,
                message: "OCCT returned no shape".into(),
            });
        }
        let shape = OcctShape::new(ptr);
        let valid = self.is_valid(&shape).map_err(|e| KernelError {
            op: op.clone(),
            message: format!("validity check of the result failed: {}", e.message),
        })?;
        if !valid {
            return Err(KernelError {
                op,
                message: invalid.into(),
            });
        }
        Ok(shape)
    }

    /// Wraps the result of a primitive constructor.
    fn primitive(
        &self,
        op: String,
        built: Result<cxx::UniquePtr<ffi::bridge::Shape>, cxx::Exception>,
    ) -> Result<OcctShape, KernelError> {
        match built {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(op, e, SIZE_HINT)),
        }
    }

    /// Runs a boolean op; an invalid result or a result without a solid is an error, and with
    /// `mesh_check` also a face it made or changed that cannot be triangulated.
    fn boolean(
        &self,
        kind: BooleanOp,
        a: &OcctShape,
        b: &OcctShape,
        retry: Option<BooleanRetry>,
        mesh_check: bool,
    ) -> Result<OcctShape, KernelError> {
        let (name, code) = match kind {
            BooleanOp::Union => ("union", BOOL_UNION),
            BooleanOp::Difference => ("difference", BOOL_DIFFERENCE),
            BooleanOp::Intersection => ("intersection", BOOL_INTERSECTION),
        };
        let op = name.to_string();
        let (fuzzy, glue, split) = match retry {
            None => (0.0, false, false),
            Some(BooleanRetry::Fuzzy(d)) => (d, false, false),
            Some(BooleanRetry::Glue) => (0.0, true, false),
            Some(BooleanRetry::SplitSeams) => (0.0, false, true),
        };
        let built = if retry.is_none() && mesh_check {
            ffi::bridge::boolean_op(a.inner(), b.inner(), code)
        } else {
            ffi::bridge::boolean_retry(a.inner(), b.inner(), code, fuzzy, glue, split, mesh_check)
        };
        let shape = match built {
            Ok(ptr) => self.checked_or(op.clone(), ptr, INVALID_BOOLEAN)?,
            Err(e) => {
                return Err(occt_err(
                    op,
                    e,
                    "Coincident or tangent faces often cause this; move or resize one operand \
                     slightly.",
                ))
            }
        };
        let solids =
            ffi::bridge::solid_count(shape.inner()).map_err(|e| occt_err(op.clone(), e, ""))?;
        if solids == 0 {
            return Err(KernelError::empty_result(op));
        }
        Ok(shape)
    }
}

const INVALID_RESULT: &str = "the result fails BRepCheck_Analyzer (invalid topology or \
                              geometry). Sizes that are too small (below ~1e-6) or very \
                              large often cause this; use sizes in a practical range.";

/// Message for a boolean whose result fails `BRepCheck_Analyzer`.
const INVALID_BOOLEAN: &str = "the result fails BRepCheck_Analyzer (invalid topology or \
                               geometry). Coincident or tangent faces of the two operands \
                               often cause this (e.g. faces that touch along a curve): move \
                               or resize one operand slightly, or build the part in another \
                               order. Sizes below ~1e-6 or very large sizes cause it too.";

const SIZE_HINT: &str = "Every size must be larger than 1e-7 (Precision::Confusion) and in a \
                         practical range (OCCT fails on values like 1e300).";

const BOOL_UNION: u8 = 0;
const BOOL_DIFFERENCE: u8 = 1;
const BOOL_INTERSECTION: u8 = 2;

/// Rejects negative or non-finite sizes. Zero reaches OCCT, which raises a domain error.
fn check_sizes(op: &str, sizes: &[(&str, f64)]) -> Result<(), KernelError> {
    for &(name, v) in sizes {
        if !v.is_finite() || v < 0.0 {
            return Err(KernelError {
                op: op.to_string(),
                message: format!(
                    "{name} = {v:?} is not a valid size. Every size must be a positive finite \
                     number; to place the shape elsewhere, translate it."
                ),
            });
        }
    }
    Ok(())
}

fn check_finite(op: &str, name: &str, values: &[f64]) -> Result<(), KernelError> {
    if values.iter().all(|v| v.is_finite()) {
        return Ok(());
    }
    Err(KernelError {
        op: op.to_string(),
        message: format!("{name} = {values:?} contains a non-finite number. Use finite numbers."),
    })
}

impl Kernel for OcctKernel {
    type Shape = OcctShape;

    fn make_box(&self, dx: f64, dy: f64, dz: f64) -> Result<OcctShape, KernelError> {
        let op = format!("make_box({dx:?}, {dy:?}, {dz:?})");
        // OCCT accepts negative sizes and builds the box toward -X/-Y/-Z; the contract here is
        // a size, so check_sizes rejects them.
        check_sizes(&op, &[("dx", dx), ("dy", dy), ("dz", dz)])?;
        self.primitive(op, ffi::bridge::make_box(dx, dy, dz))
    }

    fn make_cylinder(&self, radius: f64, height: f64) -> Result<OcctShape, KernelError> {
        let op = format!("make_cylinder({radius:?}, {height:?})");
        check_sizes(&op, &[("radius", radius), ("height", height)])?;
        self.primitive(op, ffi::bridge::make_cylinder(radius, height))
    }

    fn make_sphere(&self, radius: f64) -> Result<OcctShape, KernelError> {
        let op = format!("make_sphere({radius:?})");
        check_sizes(&op, &[("radius", radius)])?;
        self.primitive(op, ffi::bridge::make_sphere(radius))
    }

    fn make_cone(
        &self,
        radius_bottom: f64,
        radius_top: f64,
        height: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("make_cone({radius_bottom:?}, {radius_top:?}, {height:?})");
        check_sizes(
            &op,
            &[
                ("radius_bottom", radius_bottom),
                ("radius_top", radius_top),
                ("height", height),
            ],
        )?;
        // OCCT rejects a half-angle below Precision::Confusion / height, i.e. radii that differ
        // by less than ~1e-7.
        if (radius_bottom - radius_top).abs() <= 1e-7 {
            let message = if radius_bottom.max(radius_top) <= 1e-7 {
                "both radii are 0, so the cone has no volume. Give at least one radius > 0."
                    .to_string()
            } else {
                format!(
                    "radius_bottom = {radius_bottom:?} and radius_top = {radius_top:?} are \
                     (nearly) equal, so this is a cylinder, not a cone. \
                     Use make_cylinder({radius_bottom:?}, {height:?})."
                )
            };
            return Err(KernelError { op, message });
        }
        self.primitive(
            op,
            ffi::bridge::make_cone(radius_bottom, radius_top, height),
        )
    }

    fn translate(&self, shape: &OcctShape, offset: [f64; 3]) -> Result<OcctShape, KernelError> {
        let [x, y, z] = offset;
        let op = format!("translate([{x:?}, {y:?}, {z:?}])");
        check_finite(&op, "offset", &offset)?;
        match ffi::bridge::translate(shape.inner(), x, y, z) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(op, e, "")),
        }
    }

    fn rotate(
        &self,
        shape: &OcctShape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("rotate(origin {origin:?}, axis {axis:?}, angle {angle_deg:?})");
        check_finite(&op, "origin", &origin)?;
        check_finite(&op, "axis", &axis)?;
        check_finite(&op, "angle", &[angle_deg])?;
        let len = axis.iter().map(|c| c * c).sum::<f64>().sqrt();
        if len <= 1e-12 {
            return Err(KernelError {
                op,
                message: "axis is a zero vector, so it has no direction. Give a non-zero axis, \
                          e.g. [0, 0, 1] for the Z axis."
                    .into(),
            });
        }
        let [ox, oy, oz] = origin;
        let [ax, ay, az] = axis;
        let rad = angle_deg.to_radians();
        match ffi::bridge::rotate(shape.inner(), ox, oy, oz, ax, ay, az, rad) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(op, e, "")),
        }
    }

    fn mirror(
        &self,
        shape: &OcctShape,
        origin: [f64; 3],
        normal: [f64; 3],
    ) -> Result<OcctShape, KernelError> {
        let op = format!("mirror(origin {origin:?}, normal {normal:?})");
        check_finite(&op, "origin", &origin)?;
        check_finite(&op, "normal", &normal)?;
        let len = normal.iter().map(|c| c * c).sum::<f64>().sqrt();
        if len <= 1e-12 {
            return Err(KernelError {
                op,
                message: "the plane normal is a zero vector. Give a non-zero normal, e.g. \
                          [1, 0, 0] for a plane parallel to YZ."
                    .into(),
            });
        }
        let [ox, oy, oz] = origin;
        let [nx, ny, nz] = normal;
        match ffi::bridge::mirror(shape.inner(), ox, oy, oz, nx, ny, nz) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(occt_err(op, e, "")),
        }
    }

    fn union(&self, a: &OcctShape, b: &OcctShape) -> Result<OcctShape, KernelError> {
        self.boolean(BooleanOp::Union, a, b, None, true)
    }

    fn union_all(&self, shapes: &[&OcctShape]) -> Result<OcctShape, KernelError> {
        let op = "union".to_string();
        if shapes.is_empty() {
            return Err(KernelError {
                op,
                message: "the union has no operands: give at least one shape.".into(),
            });
        }
        let mut list = ffi::bridge::shape_list_new();
        for s in shapes {
            ffi::bridge::shape_list_push(list.pin_mut(), s.inner());
        }
        let shape = match ffi::bridge::union_all(&list) {
            Ok(ptr) => self.checked_or(op.clone(), ptr, INVALID_BOOLEAN)?,
            Err(e) => {
                return Err(occt_err(
                    op,
                    e,
                    "Coincident or tangent faces often cause this; move or resize one operand \
                     slightly.",
                ))
            }
        };
        let solids =
            ffi::bridge::solid_count(shape.inner()).map_err(|e| occt_err(op.clone(), e, ""))?;
        if solids == 0 {
            return Err(KernelError::empty_result(op));
        }
        Ok(shape)
    }

    fn difference(&self, a: &OcctShape, b: &OcctShape) -> Result<OcctShape, KernelError> {
        self.boolean(BooleanOp::Difference, a, b, None, true)
    }

    fn intersection(&self, a: &OcctShape, b: &OcctShape) -> Result<OcctShape, KernelError> {
        self.boolean(BooleanOp::Intersection, a, b, None, true)
    }

    fn common_volume(&self, a: &OcctShape, b: &OcctShape) -> Result<f64, KernelError> {
        ffi::bridge::common_volume(a.inner(), b.inner())
            .map_err(|e| occt_err("intersection".into(), e, ""))
    }

    fn boolean_retry(
        &self,
        op: BooleanOp,
        a: &OcctShape,
        b: &OcctShape,
        retry: BooleanRetry,
    ) -> Result<OcctShape, KernelError> {
        self.boolean(op, a, b, Some(retry), true)
    }

    fn piece_boolean(
        &self,
        op: BooleanOp,
        a: &OcctShape,
        b: &OcctShape,
        retry: Option<BooleanRetry>,
    ) -> Result<OcctShape, KernelError> {
        self.boolean(op, a, b, retry, false)
    }

    fn metrics(&self, shape: &OcctShape) -> Result<Metrics, KernelError> {
        if let Some(m) = shape.metrics.get() {
            return Ok(*m);
        }
        let m =
            ffi::bridge::metrics(shape.inner()).map_err(|e| occt_err("metrics".into(), e, ""))?;
        let m = Metrics {
            valid: m.valid,
            volume: m.volume,
            area: m.area,
            bbox: BBox {
                min: m.bbox_min,
                max: m.bbox_max,
            },
            solids: m.solids,
            faces: m.faces,
            edges: m.edges,
            vertices: m.vertices,
            face_types: FaceTypeCounts {
                plane: m.plane,
                cylinder: m.cylinder,
                cone: m.cone,
                sphere: m.sphere,
                torus: m.torus,
                spline: m.spline,
                other: m.other,
            },
        };
        let _ = shape.metrics.set(m);
        let _ = shape.volume.set(m.volume);
        Ok(m)
    }

    fn volume(&self, shape: &OcctShape) -> Result<f64, KernelError> {
        if let Some(v) = shape.volume.get() {
            return Ok(*v);
        }
        let v = ffi::bridge::volume(shape.inner()).map_err(|e| occt_err("volume".into(), e, ""))?;
        let _ = shape.volume.set(v);
        Ok(v)
    }

    fn is_valid(&self, shape: &OcctShape) -> Result<bool, KernelError> {
        ffi::bridge::is_valid(shape.inner()).map_err(|e| occt_err("is_valid".into(), e, ""))
    }

    fn max_tolerance(&self, shape: &OcctShape) -> Result<f64, KernelError> {
        ffi::bridge::shape_max_tolerance(shape.inner())
            .map_err(|e| occt_err("max_tolerance".into(), e, ""))
    }

    fn self_check_skipped(&self, shape: &OcctShape) -> bool {
        ffi::bridge::shape_self_check_skipped(shape.inner())
    }

    fn tagged(&self, shape: &OcctShape, tag: &str) -> Result<OcctShape, KernelError> {
        let op = format!("tagged({tag:?})");
        match ffi::bridge::tagged(shape.inner(), tag) {
            Ok(ptr) if !ptr.is_null() => Ok(OcctShape::new(ptr)),
            Ok(_) => Err(KernelError {
                op,
                message: "OCCT returned no shape".into(),
            }),
            Err(e) => Err(occt_err(op, e, "")),
        }
    }

    fn marked(&self, shape: &OcctShape, name: &str) -> Result<OcctShape, KernelError> {
        self.tagged(shape, &format!("{MADE_BY_MARK}{name}"))
    }

    fn faces(&self, shape: &OcctShape) -> Result<Vec<SubShape>, KernelError> {
        sub_shapes(shape, true)
    }

    fn edges(&self, shape: &OcctShape) -> Result<Vec<SubShape>, KernelError> {
        sub_shapes(shape, false)
    }

    fn edge_ends(&self, shape: &OcctShape, edge: usize) -> Result<[EdgeEnd; 2], KernelError> {
        let op = format!("edge_ends(edge {edge})");
        let v = ffi::bridge::edge_ends(shape.inner(), edge)
            .map_err(|e| user_or_occt_err(op, e, "Pick an edge from `edges`."))?;
        let end = |o: usize| EdgeEnd {
            point: [v[o], v[o + 1], v[o + 2]],
            tangent: [v[o + 3], v[o + 4], v[o + 5]],
        };
        Ok([end(0), end(6)])
    }

    fn edge_joins(&self, shape: &OcctShape) -> Result<Vec<EdgeJoin>, KernelError> {
        let raw = ffi::bridge::edge_joins(shape.inner())
            .map_err(|e| occt_err("edge_joins".into(), e, ""))?;
        Ok(raw
            .into_iter()
            .map(|j| match j {
                1 => EdgeJoin::Seam,
                2 => EdgeJoin::Smooth,
                _ => EdgeJoin::Sharp,
            })
            .collect())
    }

    fn edge_concavity(&self, shape: &OcctShape) -> Result<Vec<Option<Concavity>>, KernelError> {
        let raw = ffi::bridge::edge_concavity(shape.inner())
            .map_err(|e| occt_err("edge_concavity".into(), e, ""))?;
        Ok(raw
            .into_iter()
            .map(|c| match c {
                1 => Some(Concavity::Convex),
                2 => Some(Concavity::Concave),
                _ => None,
            })
            .collect())
    }

    fn edge_bends(&self, shape: &OcctShape) -> Result<Vec<Option<f64>>, KernelError> {
        let raw = ffi::bridge::edge_bends(shape.inner())
            .map_err(|e| occt_err("edge_bends".into(), e, ""))?;
        Ok(raw.into_iter().map(|b| (b >= 0.0).then_some(b)).collect())
    }

    fn tangent_contacts(
        &self,
        shape: &OcctShape,
        by_normals: bool,
    ) -> Result<Vec<TangentContact>, KernelError> {
        let raw = ffi::bridge::tangent_contacts(shape.inner(), by_normals)
            .map_err(|e| occt_err("tangent_contacts".into(), e, ""))?;
        let surface = |kind: f64, radius: f64| match kind as u8 {
            1 => ContactSurface::Plane,
            2 => ContactSurface::Cylinder {
                radius,
                concave: false,
            },
            3 => ContactSurface::Cylinder {
                radius,
                concave: true,
            },
            _ => ContactSurface::Other,
        };
        Ok(raw
            .as_chunks::<12>()
            .0
            .iter()
            .map(
                |&[x, y, z, nx, ny, nz, ka, ra, kb, rb, fa, fb]| TangentContact {
                    point: [x, y, z],
                    normal: [nx, ny, nz],
                    surfaces: [surface(ka, ra), surface(kb, rb)],
                    faces: [fa as usize, fb as usize],
                },
            )
            .collect())
    }

    fn round_end_edges(
        &self,
        shape: &OcctShape,
        rounds: &[usize],
        open: &[usize],
    ) -> Result<Vec<usize>, KernelError> {
        ffi::bridge::round_end_edges(shape.inner(), rounds, open)
            .map_err(|e| occt_err("round_end_edges".into(), e, ""))
    }

    fn tangent_junctions(&self, shape: &OcctShape) -> Result<Vec<TangentJunction>, KernelError> {
        let raw = ffi::bridge::tangent_junctions(shape.inner())
            .map_err(|e| occt_err("tangent_junctions".into(), e, ""))?;
        Ok(raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[x, y, z, flush]| TangentJunction {
                point: [x, y, z],
                flush: flush != 0.0,
            })
            .collect())
    }

    fn face_neighbours(&self, shape: &OcctShape, face: usize) -> Result<Vec<usize>, KernelError> {
        ffi::bridge::face_neighbours(shape.inner(), face)
            .map_err(|e| user_or_occt_err(format!("face_neighbours(face {face})"), e, ""))
    }

    fn face_edges(&self, shape: &OcctShape, face: usize) -> Result<Vec<usize>, KernelError> {
        ffi::bridge::face_edges(shape.inner(), face)
            .map_err(|e| user_or_occt_err(format!("face_edges(face {face})"), e, ""))
    }

    fn narrow_gaps(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<EdgeGap>, KernelError> {
        let raw = ffi::bridge::narrow_gaps(shape.inner(), edges, max)
            .map_err(|e| user_or_occt_err("narrow_gaps".into(), e, ""))?;
        Ok(raw
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&[a, b, distance]| EdgeGap {
                edges: [a as usize, b as usize],
                distance,
            })
            .collect())
    }

    fn end_ledges(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<EndLedge>, KernelError> {
        let raw = ffi::bridge::end_ledges(shape.inner(), edges, max)
            .map_err(|e| user_or_occt_err("end_ledges".into(), e, ""))?;
        Ok(raw
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&[edge, face, width]| EndLedge {
                edge: edge as usize,
                face: face as usize,
                width,
            })
            .collect())
    }

    fn blocked_corners(
        &self,
        shape: &OcctShape,
        edges: &[usize],
    ) -> Result<Vec<UnmetCorner>, KernelError> {
        let raw = ffi::bridge::blocked_corners(shape.inner(), edges)
            .map_err(|e| user_or_occt_err("blocked_corners".into(), e, ""))?;
        Ok(raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[x, y, z, upright]| UnmetCorner {
                point: [x, y, z],
                upright: upright != 0.0,
            })
            .collect())
    }

    fn end_walls(&self, shape: &OcctShape, edges: &[usize]) -> Result<Vec<EndWall>, KernelError> {
        let raw = ffi::bridge::end_walls(shape.inner(), edges)
            .map_err(|e| user_or_occt_err("end_walls".into(), e, ""))?;
        Ok(raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[face, x, y, z]| EndWall {
                face: face as usize,
                point: [x, y, z],
            })
            .collect())
    }

    fn side_widths(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        max: f64,
    ) -> Result<Vec<SideWidth>, KernelError> {
        let raw = ffi::bridge::side_widths(shape.inner(), edges, max)
            .map_err(|e| user_or_occt_err("side_widths".into(), e, ""))?;
        Ok(raw
            .as_chunks::<6>()
            .0
            .iter()
            .map(|&[edge, face, width, x, y, z]| SideWidth {
                edge: edge as usize,
                face: face as usize,
                width,
                point: [x, y, z],
            })
            .collect())
    }

    fn fillet(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        radius: f64,
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        self.edge_feature(shape, edges, radius, false, tag)
    }

    fn fillet_relieved(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        radius: f64,
        relieved: &[usize],
        relief: f64,
        tag: &str,
    ) -> Result<RelievedFillet<OcctShape>, KernelError> {
        let mut picked = edges.to_vec();
        picked.sort_unstable();
        picked.dedup();
        let op = format!(
            "fillet(radius {radius:?}, {} edges, {} of them with radius {relief:?})",
            picked.len(),
            relieved.len()
        );
        let positive = |r: f64| r.is_finite() && r > 0.0;
        if picked.is_empty() || !positive(radius) || !positive(relief) {
            return Err(KernelError {
                op,
                message: "at least one edge and positive finite radii are needed.".into(),
            });
        }
        let (mut corner, mut meeting) = (Vec::new(), Vec::new());
        let built = ffi::bridge::fillet_relieved(
            shape.inner(),
            &picked,
            radius,
            relieved,
            relief,
            tag,
            &mut corner,
            &mut meeting,
        )
        .map_err(|e| user_or_occt_err(op.clone(), e, "Try a smaller radius or fewer edges."))?;
        if !built.is_null() {
            return Ok(RelievedFillet::Done(OcctShape::new(built)));
        }
        let &[x, y, z] = corner.as_slice() else {
            return Err(KernelError {
                op,
                message: "OCCT returned no shape".into(),
            });
        };
        Ok(RelievedFillet::Blocked(BlockedCorner {
            point: [x, y, z],
            edges: meeting,
        }))
    }

    fn chamfer(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        distance: f64,
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        self.edge_feature(shape, edges, distance, true, tag)
    }

    fn spline_end_direction(&self, from: [f64; 2], seg: &Segment) -> Result<[f64; 2], KernelError> {
        let op = "spline_end_direction".to_string();
        let Segment::Spline {
            through,
            to,
            tangents,
        } = seg
        else {
            return Err(KernelError {
                op,
                message: "the piece is not a spline.".into(),
            });
        };
        let raw = spline_segment(0, from, through, *to, tangents.as_ref()).map_err(|message| {
            KernelError {
                op: op.clone(),
                message,
            }
        })?;
        let v = ffi::bridge::spline_end_direction(from, &raw)
            .map_err(|e| user_or_occt_err(op, e, "Check the spline points."))?;
        Ok([v[0], v[1]])
    }

    fn spline_samples(
        &self,
        from: [f64; 2],
        seg: &Segment,
        n: u32,
    ) -> Result<Vec<[f64; 2]>, KernelError> {
        let op = "spline_samples".to_string();
        let Segment::Spline {
            through,
            to,
            tangents,
        } = seg
        else {
            return Err(KernelError {
                op,
                message: "the piece is not a spline.".into(),
            });
        };
        let raw = spline_segment(0, from, through, *to, tangents.as_ref()).map_err(|message| {
            KernelError {
                op: op.clone(),
                message,
            }
        })?;
        let v = ffi::bridge::spline_samples(from, &raw, n.max(2))
            .map_err(|e| user_or_occt_err(op, e, "Check the spline points."))?;
        Ok(v.as_chunks::<2>().0.to_vec())
    }

    fn make_profile(
        &self,
        plane: &Plane,
        start: [f64; 2],
        segments: &[Segment],
    ) -> Result<OcctShape, KernelError> {
        let n = segments.len();
        let op = format!("make_profile({n} segment{})", if n == 1 { "" } else { "s" });
        let fail = |message: String| KernelError {
            op: op.clone(),
            message,
        };
        let raw_plane = raw_plane(&op, plane)?;
        if n < 2 {
            return Err(fail(format!(
                "the path has {n} segment{}; a closed profile needs at least 2 (3 for \
                 straight sides only).",
                if n == 1 { "" } else { "s" }
            )));
        }
        let (raw, points) = raw_segments(start, segments).map_err(fail)?;
        if !start.iter().all(|v| v.is_finite()) {
            return Err(fail(format!(
                "the start point {start:?} has a non-finite coordinate. Use finite numbers."
            )));
        }
        let from = segments[n - 1].end();
        if dist2(from, start) > 1e-7 {
            return Err(fail(format!(
                "the path is open: it starts at {} but ends at {}. A profile must be closed; \
                 end it at its first point.",
                fmt2(start),
                fmt2(from)
            )));
        }
        // Corners: the start and every segment end but the last (which closes at the start).
        let corners: Vec<[f64; 2]> = std::iter::once(start)
            .chain(segments[..n - 1].iter().map(Segment::end))
            .collect();
        for (i, a) in corners.iter().enumerate() {
            if let Some(j) = corners[i + 1..].iter().position(|b| dist2(*a, *b) <= 1e-7) {
                return Err(fail(format!(
                    "the path touches itself: it visits {} twice (points {} and {}), so the \
                     profile is not one simple region. Use each corner once; draw separate \
                     regions as separate profiles.",
                    fmt2(*a),
                    i + 1,
                    i + j + 2
                )));
            }
        }
        if collinear(&points) {
            return Err(fail(
                "all points of the path lie on one line, so the profile has zero area. Give \
                 points that enclose a region."
                    .into(),
            ));
        }
        let built = ffi::bridge::make_profile(&raw_plane, start, &raw);
        let has_spline = segments.iter().any(|s| matches!(s, Segment::Spline { .. }));
        self.profile_result(op.clone(), built).map_err(|mut e| {
            if has_spline && e.message.contains("crosses itself") {
                e.message.push_str(
                    " A spline bulges between its points: move its points, add a point where \
                     it swings out, or check that `tangents=` point along the path, not back.",
                );
            }
            e
        })
    }

    fn rib_body(
        &self,
        plane: &Plane,
        start: [f64; 2],
        path: &[Segment],
        dir: [f64; 2],
        depth: f64,
        thickness: f64,
        draft_deg: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("rib_body({} segments)", path.len());
        let fail = |message: String| KernelError {
            op: op.clone(),
            message,
        };
        let raw_plane = raw_plane(&op, plane)?;
        check_finite(&op, "start", &start)?;
        check_finite(&op, "dir", &dir)?;
        check_sizes(&op, &[("depth", depth), ("thickness", thickness)])?;
        if path.is_empty() {
            return Err(fail("the path has no segment.".into()));
        }
        if !(0.0..45.0).contains(&draft_deg) {
            return Err(fail(format!(
                "draft = {draft_deg:?} degrees is outside 0 <= draft < 45."
            )));
        }
        let (raw, _) = raw_segments(start, path).map_err(fail)?;
        let tan = draft_deg.to_radians().tan();
        match ffi::bridge::rib_body(&raw_plane, start, &raw, dir, depth, thickness, tan) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(op, e, "")),
        }
    }

    fn solids(&self, shape: &OcctShape) -> Result<Vec<OcctShape>, KernelError> {
        let op = "solids".to_string();
        let n = ffi::bridge::solid_count(shape.inner())
            .map_err(|e| user_or_occt_err(op.clone(), e, ""))?;
        (0..n)
            .map(|i| {
                ffi::bridge::solid_at(shape.inner(), i)
                    .map(OcctShape::new)
                    .map_err(|e| user_or_occt_err(op.clone(), e, ""))
            })
            .collect()
    }

    fn make_circle_profile(
        &self,
        plane: &Plane,
        center: [f64; 2],
        radius: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("make_circle_profile(radius {radius:?})");
        let raw_plane = raw_plane(&op, plane)?;
        check_finite(&op, "center", &center)?;
        if !radius.is_finite() || radius <= 1e-7 {
            return Err(KernelError {
                op,
                message: format!(
                    "radius = {radius:?} is not valid. The radius must be a positive finite \
                     number."
                ),
            });
        }
        let built = ffi::bridge::make_circle_profile(&raw_plane, center, radius);
        self.profile_result(op, built)
    }

    fn make_ellipse_profile(
        &self,
        plane: &Plane,
        center: [f64; 2],
        rx: f64,
        ry: f64,
        angle_deg: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("make_ellipse_profile(rx {rx:?}, ry {ry:?})");
        let raw_plane = raw_plane(&op, plane)?;
        check_finite(&op, "center", &center)?;
        check_finite(&op, "angle", &[angle_deg])?;
        for (name, v) in [("rx", rx), ("ry", ry)] {
            if !v.is_finite() || v <= 1e-7 {
                return Err(KernelError {
                    op,
                    message: format!(
                        "{name} = {v:?} is not valid. A semi-axis must be a positive finite \
                         number."
                    ),
                });
            }
        }
        let built = ffi::bridge::make_ellipse_profile(&raw_plane, center, rx, ry, angle_deg);
        self.profile_result(op, built)
    }

    fn face_profile(&self, shape: &OcctShape, face: usize) -> Result<OcctShape, KernelError> {
        let op = format!("face_profile(face {face})");
        let built = ffi::bridge::face_profile(shape.inner(), face);
        match built {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(
                op,
                e,
                "Pick one planar face, e.g. `part.face(\">Z\")`.",
            )),
        }
    }

    fn offset_profile(
        &self,
        profile: &OcctShape,
        distance: f64,
        round: bool,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("offset_profile({distance:?})");
        if !distance.is_finite() || distance.abs() <= 1e-7 {
            return Err(KernelError {
                op,
                message: format!(
                    "distance = {distance:?} is not valid. Give a non-zero finite distance: \
                     positive grows the profile, negative shrinks it."
                ),
            });
        }
        match ffi::bridge::offset_profile(profile.inner(), distance, round) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(
                op,
                e,
                "Try a smaller distance, or the other corner join.",
            )),
        }
    }

    fn profile_boolean(
        &self,
        a: &OcctShape,
        b: &OcctShape,
        op: ProfileOp,
    ) -> Result<OcctShape, KernelError> {
        let (code, name) = match op {
            ProfileOp::Union => (0, "union"),
            ProfileOp::Difference => (1, "difference"),
            ProfileOp::Intersection => (2, "intersection"),
        };
        let op = format!("profile {name}");
        match ffi::bridge::profile_boolean(a.inner(), b.inner(), code) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(
                op,
                e,
                "Check that the profiles lie on one plane.",
            )),
        }
    }

    fn profile_corners(&self, profile: &OcctShape) -> Result<Vec<[f64; 3]>, KernelError> {
        let flat = ffi::bridge::profile_corners(profile.inner()).map_err(|e| {
            user_or_occt_err(
                "profile_corners".into(),
                e,
                "Pass a planar profile, e.g. `rect(60, 40)`.",
            )
        })?;
        Ok(flat.as_chunks::<3>().0.to_vec())
    }

    fn fillet_profile(
        &self,
        profile: &OcctShape,
        radius: f64,
        corners: &[usize],
    ) -> Result<OcctShape, KernelError> {
        let op = format!("fillet_profile({radius:?})");
        if !radius.is_finite() || radius <= 0.0 {
            return Err(KernelError {
                op,
                message: format!("radius = {radius:?} is not a positive size."),
            });
        }
        match ffi::bridge::fillet_profile(profile.inner(), radius, corners) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(op, e, "Use a smaller radius.")),
        }
    }

    fn extrude(&self, profile: &OcctShape, vector: [f64; 3]) -> Result<OcctShape, KernelError> {
        let [x, y, z] = vector;
        let op = format!("extrude([{x:?}, {y:?}, {z:?}])");
        check_finite(&op, "vector", &vector)?;
        if (x * x + y * y + z * z).sqrt() <= 1e-7 {
            return Err(KernelError {
                op,
                message: "the extrude vector has zero length. Give a non-zero distance.".into(),
            });
        }
        match ffi::bridge::extrude(profile.inner(), x, y, z) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(op, e, "")),
        }
    }

    fn revolve(
        &self,
        profile: &OcctShape,
        origin: [f64; 3],
        axis: [f64; 3],
        angle_deg: f64,
    ) -> Result<OcctShape, KernelError> {
        let op = format!("revolve(origin {origin:?}, axis {axis:?}, angle {angle_deg:?})");
        check_finite(&op, "origin", &origin)?;
        check_finite(&op, "axis", &axis)?;
        check_finite(&op, "angle", &[angle_deg])?;
        if axis.iter().map(|c| c * c).sum::<f64>().sqrt() <= 1e-12 {
            return Err(KernelError {
                op,
                message: "axis is a zero vector, so it has no direction. Give a non-zero axis, \
                          e.g. [0, 0, 1] for the Z axis."
                    .into(),
            });
        }
        if angle_deg.abs() <= 1e-9 || angle_deg.abs() > 360.0 + 1e-9 {
            return Err(KernelError {
                op,
                message: format!(
                    "angle = {angle_deg} degrees is not valid. Give an angle with \
                     0 < |angle| <= 360 (360 = full turn; negative turns the other way)."
                ),
            });
        }
        let rad = angle_deg.clamp(-360.0, 360.0).to_radians();
        match ffi::bridge::revolve(profile.inner(), origin, axis, rad) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(op, e, "")),
        }
    }

    fn farthest_distance(&self, shape: &OcctShape, point: [f64; 3]) -> Result<f64, KernelError> {
        let op = format!("farthest_distance(point {point:?})");
        check_finite(&op, "point", &point)?;
        ffi::bridge::farthest_distance(shape.inner(), point).map_err(|e| occt_err(op, e, ""))
    }

    fn min_distance(
        &self,
        a: &OcctShape,
        a_part: DistPart,
        b: &OcctShape,
        b_part: DistPart,
    ) -> Result<f64, KernelError> {
        let raw = |p: DistPart| match p {
            DistPart::Whole => (0u8, 0usize),
            DistPart::Face(i) => (1, i),
            DistPart::Edge(i) => (2, i),
        };
        let ((ak, ai), (bk, bi)) = (raw(a_part), raw(b_part));
        ffi::bridge::min_distance(a.inner(), ak, ai, b.inner(), bk, bi).map_err(|e| {
            user_or_occt_err(
                format!("distance({a_part:?}, {b_part:?})"),
                e,
                "Measure between other faces or edges, or between the whole parts.",
            )
        })
    }

    fn make_vertex(&self, point: [f64; 3]) -> Result<OcctShape, KernelError> {
        check_finite("make_vertex", "point", &point)?;
        let op = format!("make_vertex({point:?})");
        ffi::bridge::make_vertex(point)
            .map(OcctShape::new)
            .map_err(|e| occt_err(op, e, ""))
    }

    fn sweep(
        &self,
        profile: &OcctShape,
        start: [f64; 3],
        path: &[PathSegment],
    ) -> Result<OcctShape, KernelError> {
        let op = format!("sweep(start {start:?}, {} path pieces)", path.len());
        check_finite(&op, "start", &start)?;
        let raw: Vec<ffi::bridge::RawPathSegment> = path
            .iter()
            .map(|s| match *s {
                PathSegment::Line(to) => ffi::bridge::RawPathSegment {
                    kind: 0,
                    through: to,
                    to,
                    helix: [0.0; 4],
                },
                PathSegment::Arc { through, to } => ffi::bridge::RawPathSegment {
                    kind: 1,
                    through,
                    to,
                    helix: [0.0; 4],
                },
                PathSegment::Helix {
                    base,
                    pitch,
                    height,
                    radius,
                    left_hand,
                } => ffi::bridge::RawPathSegment {
                    kind: 2,
                    through: base,
                    to: s.end(),
                    helix: [pitch, height, radius, if left_hand { -1.0 } else { 1.0 }],
                },
            })
            .collect();
        for s in &raw {
            check_finite(&op, "path point", &s.through)?;
            check_finite(&op, "path point", &s.to)?;
            check_finite(&op, "helix size", &s.helix)?;
            if s.kind == 2 && s.helix[..3].iter().any(|&v| v <= 0.0) {
                return Err(KernelError {
                    op: op.clone(),
                    message: format!(
                        "the helix pitch, height and radius must be positive, got {:?}.",
                        &s.helix[..3]
                    ),
                });
            }
        }
        match ffi::bridge::sweep(profile.inner(), start, &raw) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(op, e, "")),
        }
    }

    fn profile_holes(&self, profile: &OcctShape) -> Result<usize, KernelError> {
        ffi::bridge::profile_holes(profile.inner())
            .map_err(|e| user_or_occt_err("profile_holes".into(), e, ""))
    }

    fn extent(
        &self,
        shape: &OcctShape,
        origin: [f64; 3],
        dir: [f64; 3],
    ) -> Result<[f64; 2], KernelError> {
        let op = format!("extent(origin {origin:?}, dir {dir:?})");
        check_finite(&op, "origin", &origin)?;
        check_finite(&op, "dir", &dir)?;
        ffi::bridge::extent(shape.inner(), origin, dir).map_err(|e| user_or_occt_err(op, e, ""))
    }

    fn loft(&self, profiles: &[&OcctShape], ruled: bool) -> Result<OcctShape, KernelError> {
        let op = format!("loft({} sections, ruled={ruled})", profiles.len());
        let mut sections = ffi::bridge::loft_new(ruled);
        for p in profiles {
            ffi::bridge::loft_push(sections.pin_mut(), p.inner())
                .map_err(|e| user_or_occt_err(op.clone(), e, ""))?;
        }
        match ffi::bridge::loft_build(&sections) {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(op, e, "")),
        }
    }

    fn shell(
        &self,
        shape: &OcctShape,
        faces: &[usize],
        thickness: f64,
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        let mut picked = faces.to_vec();
        picked.sort_unstable();
        picked.dedup();
        let plural = if picked.len() == 1 { "" } else { "s" };
        let op = format!(
            "shell(thickness {thickness:?}, {} open face{plural})",
            picked.len()
        );
        let fail = |message: String| KernelError {
            op: op.clone(),
            message,
        };
        if !thickness.is_finite() || thickness <= 1e-7 {
            return Err(fail(format!(
                "thickness = {thickness:?} is not valid. The wall thickness must be a positive \
                 finite number; the walls grow inward from the faces."
            )));
        }
        if picked.is_empty() {
            return Err(fail(
                "no open faces given. Select the faces to remove, e.g. the top face `>Z`.".into(),
            ));
        }
        let count = self.faces(shape)?.len();
        if let Some(&bad) = picked.iter().find(|&&i| i >= count) {
            return Err(fail(format!(
                "face index {bad} is out of range; the shape has {count} faces \
                 (indices 0 to {}).",
                count.saturating_sub(1)
            )));
        }
        let bbox = self.metrics(shape)?.bbox;
        let size = (0..3)
            .map(|i| bbox.max[i] - bbox.min[i])
            .fold(0.0f64, f64::max);
        let smallest = (0..3)
            .map(|i| bbox.max[i] - bbox.min[i])
            .fold(f64::INFINITY, f64::min);
        // The caller names a found obstacle; the generic guess would then be false.
        let hint = || -> Result<String, KernelError> {
            if thickness < 1e-4 * size {
                return Ok(format!(
                    "The thickness {thickness} is tiny next to the part size {size}; the \
                     offset cannot resolve walls that thin. Use a practical wall thickness."
                ));
            }
            if self.shell_obstacle(shape, &picked, thickness)?.is_some() {
                return Ok(String::new());
            }
            // Walls that may meet across the part leave the thickness a likely cause.
            let thinner = thickness / 4.0;
            if 2.0 * thickness < smallest
                && thinner >= 1e-4 * size
                && !self.shell_builds(shape, &picked, thinner)?
            {
                return Ok(shell_not_thickness(thinner));
            }
            Ok(shell_guess(thickness))
        };
        let built = match ffi::bridge::shell(shape.inner(), &picked, thickness, tag) {
            Ok(ptr) => self.checked(op.clone(), ptr),
            Err(e) if e.what().contains("OSD_SIG") => {
                let text = format!(
                    "the offset crashed inside the OCCT kernel on this part (the fault was \
                     caught). {}",
                    hint()?
                );
                return Err(fail(text.trim_end().to_string()));
            }
            Err(e) => return Err(user_or_occt_err(op.clone(), e, &hint()?)),
        };
        let built = match built {
            Ok(b) => b,
            Err(e) => {
                let text = format!("{} {}", e.message, hint()?);
                return Err(fail(text.trim_end().to_string()));
            }
        };
        let m = self.metrics(&built)?;
        let before = self.volume(shape)?;
        // An offset that left the part unchanged differs from it only by noise.
        if m.solids != 1 || !(m.volume > 0.0 && m.volume < before * (1.0 - 1e-6)) {
            let text = format!(
                "the result is not one hollow solid ({} solids, volume {} of the original {}). \
                 {}",
                m.solids,
                m.volume,
                before,
                hint()?
            );
            return Err(fail(text.trim_end().to_string()));
        }
        Ok(built)
    }

    fn shell_obstacle(
        &self,
        shape: &OcctShape,
        faces: &[usize],
        thickness: f64,
    ) -> Result<Option<ShellObstacle>, KernelError> {
        let joins = self.edge_joins(shape)?;
        for &open in faces {
            let open_edges = self.face_edges(shape, open)?;
            for face in self.face_neighbours(shape, open)? {
                if faces.contains(&face) {
                    continue;
                }
                let smooth = self
                    .face_edges(shape, face)?
                    .into_iter()
                    .any(|e| open_edges.contains(&e) && joins.get(e) == Some(&EdgeJoin::Smooth));
                if smooth {
                    return Ok(Some(ShellObstacle::SmoothOpenFace { open, face }));
                }
            }
        }
        let bbox = self.metrics(shape)?.bbox;
        let smallest = (0..3)
            .map(|i| bbox.max[i] - bbox.min[i])
            .fold(f64::INFINITY, f64::min);
        if 2.0 * thickness >= smallest {
            return Ok(None);
        }
        let radii = ffi::bridge::convex_round_radii(shape.inner())
            .map_err(|e| occt_err("convex_round_radii".into(), e, ""))?;
        let rounds: Vec<(usize, f64)> = radii
            .into_iter()
            .enumerate()
            .filter(|&(i, r)| r > 0.0 && r <= thickness + 1e-7 && !faces.contains(&i))
            .collect();
        // The rounds are the cause only if a wall just below the smallest of them works
        // (the shell remakes plain fillets r <= t itself, so their presence proves nothing).
        let Some(smallest_r) = rounds.iter().map(|&(_, r)| r).reduce(f64::min) else {
            return Ok(None);
        };
        let below = 0.95 * smallest_r;
        if below <= 1e-7 || self.shell(shape, faces, below, "").is_err() {
            return Ok(None);
        }
        Ok(Some(ShellObstacle::SmallRounds(rounds)))
    }

    fn draft(
        &self,
        shape: &OcctShape,
        faces: &[usize],
        angle_deg: f64,
        neutral: &Plane,
        pull: [f64; 3],
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        let mut picked = faces.to_vec();
        picked.sort_unstable();
        picked.dedup();
        let plural = if picked.len() == 1 { "" } else { "s" };
        let op = format!("draft(angle {angle_deg:?}, {} face{plural})", picked.len());
        let fail = |message: String| KernelError {
            op: op.clone(),
            message,
        };
        if !(angle_deg.is_finite() && angle_deg != 0.0 && angle_deg.abs() < 90.0) {
            return Err(fail(format!(
                "angle = {angle_deg:?} degrees is not valid. Give a draft angle with \
                 0 < |angle| < 90, e.g. 5 (negative tilts the faces the other way)."
            )));
        }
        if picked.is_empty() {
            return Err(fail(
                "no faces given. Select the faces to draft, e.g. the side walls `#Z`.".into(),
            ));
        }
        let count = self.faces(shape)?.len();
        if let Some(&bad) = picked.iter().find(|&&i| i >= count) {
            return Err(fail(format!(
                "face index {bad} is out of range; the shape has {count} faces \
                 (indices 0 to {}).",
                count.saturating_sub(1)
            )));
        }
        let len = (pull[0] * pull[0] + pull[1] * pull[1] + pull[2] * pull[2]).sqrt();
        if !(len.is_finite() && len > 1e-12) {
            return Err(fail(format!(
                "pull = {pull:?} is the zero vector. Give a pull direction, e.g. [0, 0, 1]."
            )));
        }
        let pull = [pull[0] / len, pull[1] / len, pull[2] / len];
        let n = neutral.normal;
        if (pull[0] * n[0] + pull[1] * n[1] + pull[2] * n[2]).abs() < 1e-6 {
            return Err(fail(format!(
                "pull = {pull:?} is parallel to the neutral plane (normal {n:?}). Give a pull \
                 that crosses the plane, e.g. its normal."
            )));
        }
        let built = ffi::bridge::draft(
            shape.inner(),
            &picked,
            angle_deg.to_radians(),
            neutral.origin,
            neutral.normal,
            pull,
            tag,
        )
        .map_err(|e| {
            user_or_occt_err(
                op.clone(),
                e,
                "Try a smaller angle, or draft before fillets and chamfers.",
            )
        })?;
        let built = self.checked(op.clone(), built)?;
        let m = self.metrics(&built)?;
        if m.solids != 1 || m.volume <= 0.0 {
            return Err(fail(format!(
                "the result is not one solid ({} solids, volume {}). The tilted faces cross \
                 other faces of the part: use a smaller angle or move the neutral plane.",
                m.solids, m.volume
            )));
        }
        Ok(built)
    }

    fn export_step(&self, shape: &OcctShape, path: &Path) -> Result<(), KernelError> {
        let op = format!("export_step({})", path.display());
        let p = writable_path(&op, path)?;
        ffi::bridge::export_step(shape.inner(), p).map_err(|e| user_or_occt_err(op, e, ""))
    }

    fn import_step(&self, path: &Path) -> Result<OcctShape, KernelError> {
        let op = format!("import_step({})", path.display());
        let fail = |message: String| KernelError {
            op: op.clone(),
            message,
        };
        if !path.is_file() {
            return Err(fail(format!(
                "the file {} does not exist (or is not a file). Check the path.",
                path.display()
            )));
        }
        let p = path_str(&op, path)?;
        let built = ffi::bridge::import_step(p).map_err(|e| {
            user_or_occt_err(op.clone(), e, "Check that the file is a valid STEP file.")
        })?;
        self.checked(op.clone(), built)
    }

    fn mesh_deflected(&self, shape: &OcctShape, d: Deflection) -> Result<Mesh, KernelError> {
        let op = deflection_op("mesh", d);
        check_deflection(&op, d)?;
        let raw = ffi::bridge::mesh(shape.inner(), d.linear, d.angular)
            .map_err(|e| user_or_occt_err(op, e, "Try a larger tolerance."))?;
        Ok(Mesh::from_raw(&raw))
    }

    fn mesh_solids_deflected(
        &self,
        shape: &OcctShape,
        d: Deflection,
    ) -> Result<Vec<Mesh>, KernelError> {
        let op = deflection_op("mesh_solids", d);
        check_deflection(&op, d)?;
        let raw = ffi::bridge::mesh_solids(shape.inner(), d.linear, d.angular)
            .map_err(|e| user_or_occt_err(op, e, "Try a larger tolerance."))?;
        Ok(raw.iter().map(Mesh::from_raw).collect())
    }

    fn face_meshes(&self, shape: &OcctShape, tolerance: f64) -> Result<Vec<Mesh>, KernelError> {
        let op = format!("face_meshes(tolerance {tolerance:?})");
        check_mesh_tolerance(&op, tolerance)?;
        let raw = ffi::bridge::face_meshes(shape.inner(), tolerance)
            .map_err(|e| user_or_occt_err(op, e, "Try a larger tolerance."))?;
        Ok(raw.iter().map(Mesh::from_raw).collect())
    }

    fn edge_lines(
        &self,
        shape: &OcctShape,
        tolerance: f64,
    ) -> Result<Vec<Vec<[f64; 3]>>, KernelError> {
        let op = format!("edge_lines(tolerance {tolerance:?})");
        check_mesh_tolerance(&op, tolerance)?;
        let raw = ffi::bridge::edge_lines(shape.inner(), tolerance)
            .map_err(|e| user_or_occt_err(op, e, "Try a larger tolerance."))?;
        Ok(lines_from_raw(&raw))
    }

    fn mesh_with_edges_deflected(
        &self,
        shape: &OcctShape,
        d: Deflection,
    ) -> Result<MeshEdges, KernelError> {
        let op = deflection_op("mesh_with_edges", d);
        check_deflection(&op, d)?;
        let raw = ffi::bridge::mesh_with_edges(shape.inner(), d.linear, d.angular)
            .map_err(|e| user_or_occt_err(op, e, "Try a larger tolerance."))?;
        Ok((Mesh::from_raw(&raw.mesh), lines_from_raw(&raw.lines)))
    }
}

/// Operation name of a mesh call: `name(tolerance T)`, plus the angle when it is not the
/// default.
fn deflection_op(name: &str, d: Deflection) -> String {
    if d.angular == Deflection::DEFAULT_ANGULAR {
        format!("{name}(tolerance {:?})", d.linear)
    } else {
        format!(
            "{name}(tolerance {:?}, angle {:?} rad)",
            d.linear, d.angular
        )
    }
}

/// [`check_mesh_tolerance`] of the linear deflection; the angular one must lie in (0, π].
fn check_deflection(op: &str, d: Deflection) -> Result<(), KernelError> {
    check_mesh_tolerance(op, d.linear)?;
    if d.angular.is_finite() && d.angular > 0.0 && d.angular <= std::f64::consts::PI {
        return Ok(());
    }
    Err(KernelError {
        op: op.into(),
        message: format!(
            "angle = {:?} rad is not valid. The angular deflection (largest angle between \
             neighbouring triangles) must lie in (0, π], e.g. 0.1.",
            d.angular
        ),
    })
}

fn lines_from_raw(raw: &ffi::bridge::RawLines) -> Vec<Vec<[f64; 3]>> {
    let points = raw.points.as_chunks::<3>().0;
    let mut start = 0;
    raw.counts
        .iter()
        .map(|&n| {
            let line = points[start..start + n as usize].to_vec();
            start += n as usize;
            line
        })
        .collect()
}

impl Mesh {
    fn from_raw(raw: &ffi::bridge::RawMesh) -> Mesh {
        Mesh {
            positions: raw.positions.as_chunks::<3>().0.to_vec(),
            triangles: raw.triangles.as_chunks::<3>().0.to_vec(),
        }
    }
}

fn check_mesh_tolerance(op: &str, tolerance: f64) -> Result<(), KernelError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        return Ok(());
    }
    Err(KernelError {
        op: op.into(),
        message: format!(
            "tolerance = {tolerance:?} is not valid. The mesh tolerance (largest distance \
             between mesh and surface) must be a positive finite number, e.g. 0.01 for a part \
             in mm."
        ),
    })
}

/// `path` as UTF-8 (the shim takes UTF-8 strings).
fn path_str<'p>(op: &str, path: &'p Path) -> Result<&'p str, KernelError> {
    path.to_str().ok_or_else(|| KernelError {
        op: op.into(),
        message: format!(
            "the path {} is not valid UTF-8. Use a path with UTF-8 characters only.",
            path.display()
        ),
    })
}

/// `path` as UTF-8, after checking that its directory exists (an empty parent is the current
/// directory) and that the path itself is not a directory.
pub(crate) fn writable_path<'p>(op: &str, path: &'p Path) -> Result<&'p str, KernelError> {
    if path.is_dir() {
        return Err(KernelError {
            op: op.into(),
            message: format!(
                "{} is a directory; give a file path inside it, e.g. {}.",
                path.display(),
                path.join("part.step").display()
            ),
        });
    }
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        if !dir.is_dir() {
            return Err(KernelError {
                op: op.into(),
                message: format!(
                    "the directory {} does not exist; create it first, or write to an \
                     existing directory.",
                    dir.display()
                ),
            });
        }
    }
    path_str(op, path)
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn fmt2(p: [f64; 2]) -> String {
    format!("[{}, {}]", p[0], p[1])
}

/// Bridge segments of the path from `start` through `segments`, and every point it names
/// (start, arc middles, spline points, ends). The error is the message for the caller's
/// `KernelError`: a non-finite point, a zero-length segment or a straight arc.
fn raw_segments(
    start: [f64; 2],
    segments: &[Segment],
) -> Result<(Vec<ffi::bridge::RawSegment>, Vec<[f64; 2]>), String> {
    let mut points = vec![start];
    let mut raw = Vec::with_capacity(segments.len());
    let mut from = start;
    for (i, seg) in segments.iter().enumerate() {
        let (through, to) = match seg {
            Segment::Line(to) => (None, *to),
            Segment::Arc { through, to } => (Some(*through), *to),
            Segment::Spline {
                through,
                to,
                tangents,
            } => {
                raw.push(spline_segment(i, from, through, *to, tangents.as_ref())?);
                points.extend(through.iter().copied());
                points.push(*to);
                from = *to;
                continue;
            }
        };
        let all: Vec<f64> = [from, to]
            .iter()
            .chain(through.iter())
            .flatten()
            .copied()
            .collect();
        if !all.iter().all(|v| v.is_finite()) {
            return Err(format!(
                "segment {} has a non-finite coordinate ({all:?}). Use finite numbers.",
                i + 1
            ));
        }
        if dist2(from, to) <= 1e-7 {
            return Err(format!(
                "segment {} starts and ends at the same point {}, so it has zero length. \
                 Remove the repeated point.",
                i + 1,
                fmt2(to)
            ));
        }
        if let Some(t) = through {
            let cross = (t[0] - from[0]) * (to[1] - from[1]) - (t[1] - from[1]) * (to[0] - from[0]);
            let scale = dist2(from, to).max(dist2(from, t)).max(dist2(t, to));
            if dist2(from, t) <= 1e-7 || dist2(t, to) <= 1e-7 || cross.abs() <= 1e-9 * scale * scale
            {
                return Err(format!(
                    "the arc of segment {} from {} through {} to {} has its three points on a \
                     line, so no circle passes through them. Move the middle point off the \
                     line, or use a straight segment.",
                    i + 1,
                    fmt2(from),
                    fmt2(t),
                    fmt2(to)
                ));
            }
            points.push(t);
        }
        points.push(to);
        raw.push(ffi::bridge::RawSegment {
            kind: u8::from(through.is_some()),
            through: through.map(Vec::from).unwrap_or_default(),
            to,
            tangents: [0.0; 4],
            has_tangents: false,
        });
        from = to;
    }
    Ok((raw, points))
}

/// Checks the spline piece `i` (0-based) from `from` through `through` to `to` and converts
/// it for the bridge. The error is the message for the caller's `KernelError`.
fn spline_segment(
    i: usize,
    from: [f64; 2],
    through: &[[f64; 2]],
    to: [f64; 2],
    tangents: Option<&[[f64; 2]; 2]>,
) -> Result<ffi::bridge::RawSegment, String> {
    let pts: Vec<[f64; 2]> = std::iter::once(from)
        .chain(through.iter().copied())
        .chain(std::iter::once(to))
        .collect();
    let all = pts.iter().chain(tangents.into_iter().flatten()).flatten();
    if !all.clone().all(|v| v.is_finite()) {
        return Err(format!(
            "the spline of segment {} has a non-finite coordinate. Use finite numbers.",
            i + 1
        ));
    }
    if let Some(k) = pts.windows(2).position(|w| dist2(w[0], w[1]) <= 1e-7) {
        return Err(format!(
            "the spline of segment {} repeats the point {} (spline point {} equals the point \
             before it), so no curve passes through them. Remove the repeated point.",
            i + 1,
            fmt2(pts[k + 1]),
            k + 1
        ));
    }
    if let Some(t) = tangents.and_then(|t| t.iter().find(|t| t[0].hypot(t[1]) <= 1e-12)) {
        return Err(format!(
            "the spline of segment {} has the tangent {}, which has zero length and no \
             direction. Give a direction like [1, 0].",
            i + 1,
            fmt2(*t)
        ));
    }
    Ok(ffi::bridge::RawSegment {
        kind: 2,
        through: through.iter().flatten().copied().collect(),
        to,
        tangents: tangents.map_or([0.0; 4], |t| [t[0][0], t[0][1], t[1][0], t[1][1]]),
        has_tangents: tangents.is_some(),
    })
}

/// `true` if all points lie on one line (within a tolerance relative to their spread).
fn collinear(points: &[[f64; 2]]) -> bool {
    let a = points[0];
    let Some(&b) = points
        .iter()
        .max_by(|p, q| dist2(a, **p).total_cmp(&dist2(a, **q)))
    else {
        return true;
    };
    let len = dist2(a, b);
    if len <= 1e-7 {
        return true;
    }
    points.iter().all(|p| {
        let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        (cross / len).abs() <= 1e-9 * len.max(1.0)
    })
}

/// Checked, normalized plane for the shim.
fn raw_plane(op: &str, plane: &Plane) -> Result<ffi::bridge::RawPlane, KernelError> {
    check_finite(op, "plane origin", &plane.origin)?;
    check_finite(op, "plane x_dir", &plane.x_dir)?;
    check_finite(op, "plane normal", &plane.normal)?;
    let unit = |v: [f64; 3], name: &str| {
        let len = v.iter().map(|c| c * c).sum::<f64>().sqrt();
        if len <= 1e-12 {
            return Err(KernelError {
                op: op.to_string(),
                message: format!("the plane {name} is a zero vector. Give a non-zero direction."),
            });
        }
        Ok(v.map(|c| c / len))
    };
    let x_dir = unit(plane.x_dir, "x_dir")?;
    let normal = unit(plane.normal, "normal")?;
    let dot: f64 = x_dir.iter().zip(&normal).map(|(a, b)| a * b).sum();
    if dot.abs() > 1e-9 {
        return Err(KernelError {
            op: op.to_string(),
            message: format!(
                "the plane x_dir {:?} is not perpendicular to its normal {:?}. Give an x_dir \
                 that lies in the plane.",
                plane.x_dir, plane.normal
            ),
        });
    }
    Ok(ffi::bridge::RawPlane {
        origin: plane.origin,
        x_dir,
        normal,
    })
}

/// A shim error: a user error (prefix `USER_ERROR: `) keeps its message; an OCCT exception
/// gets the usual "OCCT raised" wording.
fn user_or_occt_err(op: String, e: cxx::Exception, hint: &str) -> KernelError {
    match e.what().strip_prefix("USER_ERROR: ") {
        Some(message) => KernelError {
            op,
            message: message.to_string(),
        },
        None => occt_err(op, e, hint),
    }
}

impl OcctKernel {
    /// True if the shell of `shape` with the open `faces` gives one valid hollow solid.
    fn shell_builds(
        &self,
        shape: &OcctShape,
        faces: &[usize],
        thickness: f64,
    ) -> Result<bool, KernelError> {
        let Ok(ptr) = ffi::bridge::shell(shape.inner(), faces, thickness, "") else {
            return Ok(false);
        };
        let Ok(built) = self.checked("shell".into(), ptr) else {
            return Ok(false);
        };
        let m = self.metrics(&built)?;
        let before = self.volume(shape)?;
        Ok(m.solids == 1 && m.volume > 0.0 && m.volume < before * (1.0 - 1e-6))
    }

    fn profile_result(
        &self,
        op: String,
        built: Result<cxx::UniquePtr<ffi::bridge::Shape>, cxx::Exception>,
    ) -> Result<OcctShape, KernelError> {
        match built {
            Ok(ptr) => self.checked(op, ptr),
            Err(e) => Err(user_or_occt_err(
                op,
                e,
                "Check that the profile points are in a practical range and the path does not \
                 touch itself.",
            )),
        }
    }
}

impl OcctKernel {
    /// Fillet (`chamfer = false`, `size` = radius) or chamfer (`size` = distance).
    fn edge_feature(
        &self,
        shape: &OcctShape,
        edges: &[usize],
        size: f64,
        chamfer: bool,
        tag: &str,
    ) -> Result<OcctShape, KernelError> {
        let (name, size_name) = if chamfer {
            ("chamfer", "distance")
        } else {
            ("fillet", "radius")
        };
        let mut picked = edges.to_vec();
        picked.sort_unstable();
        picked.dedup();
        let plural = if picked.len() == 1 { "" } else { "s" };
        let op = format!(
            "{name}({size_name} {size:?}, {} edge{plural})",
            picked.len()
        );
        let fail = |message: String| KernelError {
            op: op.clone(),
            message,
        };
        if !size.is_finite() || size <= 0.0 {
            return Err(fail(format!(
                "{size_name} = {size:?} is not valid. The {size_name} must be a positive finite \
                 number."
            )));
        }
        if picked.is_empty() {
            return Err(fail(format!(
                "no edges given. Select the edges to {name}, e.g. the vertical edges `|Z`."
            )));
        }
        let count = self.edges(shape)?.len();
        if let Some(&bad) = picked.iter().find(|&&i| i >= count) {
            return Err(fail(format!(
                "edge index {bad} is out of range; the shape has {count} edges \
                 (indices 0 to {}).",
                count.saturating_sub(1)
            )));
        }
        let hint = format!(
            "The {size_name} is likely too large for the faces next to the selected edges, or \
             the edges meet at a corner the {name} cannot blend. Try a smaller {size_name} or \
             fewer edges."
        );
        match ffi::bridge::edge_feature(shape.inner(), &picked, size, chamfer, tag) {
            Ok(ptr) => {
                let valid = !ptr.is_null() && ffi::bridge::is_valid(&ptr).unwrap_or(false);
                if valid {
                    Ok(OcctShape::new(ptr))
                } else {
                    Err(fail(format!(
                        "the result fails BRepCheck_Analyzer (invalid topology or geometry). \
                         {hint}"
                    )))
                }
            }
            Err(e) => Err(occt_err(op.clone(), e, &hint)),
        }
    }
}

/// First character of a [`SubShape::made_by`] name in the shim's tag lists. No statement name
/// starts with it.
const MADE_BY_MARK: char = '~';

/// The tags and the [`SubShape::made_by`] names in one tag list of the shim.
fn split_marks(list: Vec<String>) -> (Vec<String>, Vec<String>) {
    let (marks, tags): (Vec<String>, Vec<String>) =
        list.into_iter().partition(|t| t.starts_with(MADE_BY_MARK));
    let names = marks
        .iter()
        .map(|m| m[MADE_BY_MARK.len_utf8()..].to_string())
        .collect();
    (tags, names)
}

fn sub_shapes(shape: &OcctShape, faces: bool) -> Result<Vec<SubShape>, KernelError> {
    let op = if faces { "faces" } else { "edges" };
    let raw =
        ffi::bridge::sub_shapes(shape.inner(), faces).map_err(|e| occt_err(op.into(), e, ""))?;
    Ok(raw
        .into_iter()
        .map(|r| {
            let (tags, made_by) = split_marks(r.tags);
            SubShape {
                kind: ffi::KINDS
                    .get(usize::from(r.kind))
                    .copied()
                    .unwrap_or(GeomKind::Other),
                tags,
                made_by,
                center: r.center,
                size: r.size,
                radius: (!r.radius.is_nan()).then_some(r.radius),
                normal: r.has_normal.then_some(r.normal),
                direction: r.has_direction.then_some(r.direction),
                axis: r.has_axis.then_some(r.axis),
                origin: r.has_origin.then_some(r.origin),
                bbox: BBox {
                    min: r.bbox_min,
                    max: r.bbox_max,
                },
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::INVALID_BOOLEAN;

    /// T072: an invalid boolean result names coincident or tangent faces as a cause, not
    /// only sizes.
    #[test]
    fn invalid_boolean_message_names_coincident_faces() {
        let low = INVALID_BOOLEAN.to_lowercase();
        assert!(low.contains("coincident"), "{INVALID_BOOLEAN}");
        assert!(low.contains("tangent"), "{INVALID_BOOLEAN}");
    }
}
