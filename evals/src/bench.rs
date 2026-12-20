//! Live benchmark runner for the outer loop (`scripts/bench.sh`): isolated agent sessions,
//! host-side measurement, scoring and publication.
//!
//! Each session runs in a fresh directory under the system temp dir that holds only the agent
//! input (the task prompt, or the ModelMania task text and drawings). The host measures the
//! model files the agent leaves there and scores them against the trusted corpus.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cad_kernel::{Kernel, OcctKernel};
use serde_json::{json, Value};

use crate::mania_inputs::{self, Sessions};
use crate::speaker_mount;
use crate::trace;
use crate::usage::{codex_usage, Usage};
use crate::{
    benchmark_jobs_for, face_types_as_cadai, load_reference, score_solid, Backend, SolidMeasurement,
};

/// Measure the `result` of a cadai model file in the JSON shape of `oracle/measure.py`.
pub fn measure_cad(path: &Path) -> Result<Value, String> {
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into(),
    );
    let src = fs::read_to_string(path).map_err(|e| format!("{name}: cannot read ({e})"))?;
    let kernel = OcctKernel;
    let model = cad_lang::eval(&kernel, &src).map_err(|e| {
        format!(
            "{name}:{}:{}: {} Hint: {}",
            e.line, e.col, e.message, e.hint
        )
    })?;
    let m = kernel
        .metrics(model.result())
        .map_err(|e| format!("{name}: metrics: {e}"))?;
    let c = &m.face_types;
    let face_types: BTreeMap<&str, usize> = [
        ("PLANE", c.plane),
        ("CYLINDER", c.cylinder),
        ("CONE", c.cone),
        ("SPHERE", c.sphere),
        ("TORUS", c.torus),
        ("BSPLINE", c.spline),
        ("OTHER", c.other),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .collect();
    Ok(json!({
        "volume": m.volume, "area": m.area,
        "bbox": {"min": m.bbox.min, "max": m.bbox.max},
        "face_count": m.faces, "edge_count": m.edges, "vertex_count": m.vertices,
        "solids": m.solids, "is_valid": m.valid, "face_types": face_types,
    }))
}

/// Aggregate usage from one Claude Code `--output-format stream-json` session: the final
/// `result` event. Input counts fresh, cache-creation and cache-read tokens.
///
/// The `result` usage is the main agent's session total; it leaves out subagent messages
/// (`parent_tool_use_id` set). Tool calls have the same scope: the main agent's `tool_use`
/// blocks.
pub fn claude_usage(events: &str) -> Result<Usage, String> {
    let mut usage: Option<Usage> = None;
    let mut calls = 0;
    for (index, line) in events.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let error = |reason: &str| format!("Claude line {}: {reason}", index + 1);
        let event: Value = serde_json::from_str(line).map_err(|e| error(&e.to_string()))?;
        if event["type"] == "assistant" && event["parent_tool_use_id"].is_null() {
            calls += event["message"]["content"].as_array().map_or(0, |blocks| {
                blocks.iter().filter(|b| b["type"] == "tool_use").count()
            });
        }
        if event["type"] != "result" {
            continue;
        }
        let count = |key: &str| event["usage"][key].as_u64();
        let need = |key: &str| count(key).ok_or_else(|| error(&format!("expected usage.{key}")));
        usage = Some(Usage {
            turns: event["num_turns"]
                .as_u64()
                .ok_or_else(|| error("expected num_turns"))? as usize,
            tool_calls: 0, // counted over all events below
            input: need("input_tokens")?
                + count("cache_creation_input_tokens").unwrap_or(0)
                + count("cache_read_input_tokens").unwrap_or(0),
            output: need("output_tokens")?,
        });
    }
    let mut usage = usage.ok_or("Claude EOF: expected a result event with usage")?;
    usage.tool_calls = calls;
    Ok(usage)
}

/// Host settings of one benchmark run.
pub struct Config {
    /// Repository root with `bench/tasks` and `bench/modelmania`.
    pub root: PathBuf,
    /// `claude`, `codex` or `fake`.
    pub agent: String,
    /// Program that starts one agent session in its working directory (`scripts/bench-agent.sh`).
    pub agent_cmd: PathBuf,
    /// Program that measures a build123d script (`scripts/bench-measure.sh`).
    pub measure_py: PathBuf,
    /// This program; `measure-cad` measures cadai models in a subprocess.
    pub measure_cad: PathBuf,
    pub timeout: Duration,
    /// Session cap of the run. A unit (one task or one ModelMania year) takes one session per
    /// backend. Limited runs continue after the units of the previous limited run
    /// (`bench/results/cursor.json`) and publish partial results.
    pub limit: Option<usize>,
    pub date: String,
    /// Codex home with the session rollouts (`CODEX_HOME`, default `~/.codex`).
    pub codex_home: PathBuf,
    /// Backends of each unit, cadai first (`--backends`, default cadai and build123d).
    pub backends: Vec<Backend>,
    /// The text-to-cad install (`BENCH_T2C_HOME`); its `version` file is the pin that every
    /// text-to-cad row records as `backend_version`.
    pub t2c_home: Option<PathBuf>,
}

/// Checks a suite name against the backends; returns (tasks, ModelMania) of the suite.
/// `bench_run check` runs it before `bench.sh` installs a backend.
pub fn check_suite(suite: &str, backends: &[Backend]) -> Result<(bool, bool), String> {
    let (want_tasks, want_mania) = match suite {
        "tasks" => (true, false),
        "modelmania" => (false, true),
        "all" => (true, true),
        _ => {
            return Err(format!(
                "unknown suite {suite:?}; use tasks, modelmania or all"
            ))
        }
    };
    if want_mania && backends.contains(&Backend::TextToCad) {
        return Err(format!(
            "suite {suite}: the text-to-cad backend runs only the tasks suite (ModelMania for \
             text-to-cad is task T164); use --suite tasks or leave text-to-cad out of --backends"
        ));
    }
    Ok((want_tasks, want_mania))
}

/// The file the host measures and the file it keeps as the row `source`, for the model
/// `stem` of `backend`. text-to-cad scripts do not bind `result`: the session exports the
/// part as STEP beside the script.
fn model_files(backend: Backend, stem: &str) -> (String, String) {
    match backend {
        Backend::Cadai => (format!("{stem}.cad"), format!("{stem}.cad")),
        Backend::Build123d => (format!("{stem}.py"), format!("{stem}.py")),
        Backend::TextToCad => (format!("{stem}.step"), format!("{stem}.py")),
    }
}

/// Outcome of one run.
pub enum Outcome {
    /// Summary line, e.g. `tasks cadai 3/15, build123d 9/15; modelmania phase1 1/4, phase2 0/4`.
    Ran(String),
    /// A result file for this date exists.
    Skipped(PathBuf),
}

/// One benchmark unit: a task pair (index into the task pairs) or a ModelMania year.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Unit {
    Task(usize),
    Year(u64),
}

/// Writes a new result file; never overwrites.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|_| fs::File::create_new(path))
        .and_then(|mut file| file.write_all(bytes))
        .map_err(|e| format!("publish {}: {e}", path.display()))
}

/// One finished agent session: stdout events, wall time, and the session error if any.
struct Session {
    events: String,
    wall: Duration,
    error: Option<String>,
    timed_out: bool,
}

/// A job directory: `work/` is the agent's cwd; logs stay beside it, outside the agent input.
struct JobDir {
    base: PathBuf,
}

impl JobDir {
    fn new(label: &str, files: &[(PathBuf, Vec<u8>)]) -> Result<JobDir, String> {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let base =
            std::env::temp_dir().join(format!("cadai-job-{}-{n}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let dir = JobDir { base };
        for (path, bytes) in files {
            let target = dir.work().join(path);
            fs::create_dir_all(target.parent().unwrap_or(&dir.work()))
                .and_then(|_| fs::write(&target, bytes))
                .map_err(|e| format!("create {}: {e}", target.display()))?;
        }
        Ok(dir)
    }

    fn work(&self) -> PathBuf {
        self.base.join("work")
    }
}

impl Drop for JobDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// Runs `command` in its own process group; kills the group on timeout.
/// Returns `Err((message, timed_out))` on a failed exit or a timeout.
fn run_limited(
    mut command: Command,
    timeout: Duration,
    out: &Path,
    err: &Path,
) -> Result<(), (String, bool)> {
    use std::os::unix::process::CommandExt;
    let io = |e: std::io::Error| (format!("start: {e}"), false);
    command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(File::create(out).map_err(io)?)
        .stderr(File::create(err).map_err(io)?);
    let mut child = command.spawn().map_err(io)?;
    let kill_group = |pid: u32| {
        let _ = Command::new("kill")
            .args(["-KILL", &format!("-{pid}")])
            .stderr(Stdio::null())
            .status();
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                kill_group(child.id());
                if status.success() {
                    return Ok(());
                }
                let text = fs::read_to_string(err).unwrap_or_default();
                let tail: String = text
                    .chars()
                    .rev()
                    .take(500)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                return Err((format!("{status}: {}", tail.trim()), false));
            }
            Ok(None) => {}
            Err(e) => return Err((format!("wait: {e}"), false)),
        }
        if start.elapsed() >= timeout {
            kill_group(child.id());
            let _ = child.wait();
            return Err((format!("timeout after {} s", timeout.as_secs()), true));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

impl Config {
    /// `outputs`: STL files the task asks for (`BENCH_OUTPUTS`, space-separated); `parts`: the
    /// model file stems of a multi-part task (`BENCH_PARTS`). Both are empty for a single-model
    /// task. Appends the session's trace (`unit`: task name or year) to `traces`.
    fn session(
        &self,
        (suite, unit, backend): (&str, &str, &str),
        job: &JobDir,
        (outputs, parts): (&[String], &[String]),
        traces: &mut Vec<Value>,
    ) -> Session {
        let mut command = Command::new(&self.agent_cmd);
        command
            .current_dir(job.work())
            .env("BENCH_AGENT", &self.agent)
            .env("BENCH_SUITE", suite)
            .env("BENCH_BACKEND", backend)
            .env_remove("BENCH_OUTPUTS")
            .env_remove("BENCH_PARTS");
        if !outputs.is_empty() {
            command.env("BENCH_OUTPUTS", outputs.join(" "));
        }
        if !parts.is_empty() {
            command.env("BENCH_PARTS", parts.join(" "));
        }
        let out = job.base.join("events.jsonl");
        let start = Instant::now();
        let result = run_limited(command, self.timeout, &out, &job.base.join("agent.err"));
        let wall = start.elapsed();
        let (error, timed_out) = match result {
            Ok(()) => (None, false),
            Err((e, t)) => (Some(format!("agent: {e}")), t),
        };
        let events = fs::read_to_string(&out).unwrap_or_default();
        let (calls, trace_error) = match self.agent.as_str() {
            "claude" => match trace::claude_trace(&events) {
                Ok(calls) => (calls, None),
                Err(e) => (Vec::new(), Some(e)),
            },
            _ => match trace::codex_trace(&events) {
                Ok(mut calls) => {
                    let error = self.join_rollout(&events, &mut calls).err();
                    (calls, error.map(|e| format!("rollout: {e}")))
                }
                Err(e) => (Vec::new(), Some(e)),
            },
        };
        traces.push(json!({
            "suite": suite, "unit": unit, "backend": backend,
            "calls": calls.iter().map(trace::Call::to_json).collect::<Vec<_>>(),
            "error": trace_error,
        }));
        Session {
            events,
            wall,
            error,
            timed_out,
        }
    }

    /// Fills the per-call input tokens of a Codex session from its rollout under `codex_home`.
    /// A stream without `thread.started` (no Codex thread) is left as it is.
    fn join_rollout(&self, events: &str, calls: &mut [trace::Call]) -> Result<(), String> {
        let Some(thread) = trace::codex_thread(events) else {
            return Ok(());
        };
        let path = trace::find_rollout(&self.codex_home, &thread)?;
        let rollout = fs::read_to_string(&path)
            .map_err(|e| format!("read the rollout of thread {thread}: {}", e.kind()))?;
        trace::join_rollout(events, &rollout, calls)
    }

    /// Writes the session traces of this run to `trace-<date>.json`, after the other sessions of
    /// an earlier run of the same date (another suite, or a failed run).
    fn publish_traces(&self, results: &Path, traces: Vec<Value>) -> Result<(), String> {
        if traces.is_empty() {
            return Ok(());
        }
        let path = results.join(format!("trace-{}.json", self.date));
        let mut sessions = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
                .ok()
                .and_then(|v| v["sessions"].as_array().cloned())
                .ok_or_else(|| format!("{}: expected a `sessions` array", path.display()))?,
            Err(_) => Vec::new(),
        };
        // A rerun of a session (after a failed run) replaces its earlier entry.
        let key = |s: &Value| (s["suite"].clone(), s["unit"].clone(), s["backend"].clone());
        let fresh: Vec<_> = traces.iter().map(key).collect();
        sessions.retain(|s| !fresh.contains(&key(s)));
        sessions.extend(traces);
        let bytes =
            serde_json::to_vec(&json!({ "sessions": sessions })).map_err(|e| e.to_string())?;
        fs::create_dir_all(results)
            .and_then(|_| fs::write(&path, bytes))
            .map_err(|e| format!("publish {}: {e}", path.display()))?;
        eprintln!("bench: wrote {}", path.display());
        Ok(())
    }

    fn usage(&self, events: &str) -> Result<Usage, String> {
        match self.agent.as_str() {
            "claude" => claude_usage(events),
            _ => codex_usage(events),
        }
    }

    /// Measures `file` (`.cad`, `.py` or `.step`) in a subprocess; `source_file` is the model
    /// source the row keeps (the file itself, or the script of a STEP export). Returns (valid,
    /// measurement, source).
    fn measure(
        &self,
        job: &JobDir,
        (file, source_file): (&str, &str),
    ) -> Result<(bool, SolidMeasurement, String), (String, Option<String>)> {
        let path = job.work().join(file);
        let source = fs::read_to_string(job.work().join(source_file));
        if let Err(e) = fs::metadata(&path) {
            return Err((format!("agent wrote no {file} ({e})"), source.ok()));
        }
        let source = source.map_err(|e| (format!("agent wrote no {source_file} ({e})"), None))?;
        let mut command = if file.ends_with(".cad") {
            let mut c = Command::new(&self.measure_cad);
            c.arg("measure-cad");
            c
        } else {
            Command::new(&self.measure_py)
        };
        command.arg(&path).current_dir(job.work());
        let out = job.base.join(format!("{file}.measure.json"));
        let fail = |e: String| (format!("measure {file}: {e}"), Some(source.clone()));
        run_limited(command, self.timeout, &out, &job.base.join("measure.err"))
            .map_err(|(e, _)| fail(e))?;
        let data: Value = serde_json::from_slice(&fs::read(&out).unwrap_or_default())
            .map_err(|e| fail(format!("expected measurement JSON: {e}")))?;
        // A benchmark part is one valid solid; a measurement without a solid count fails.
        let valid = data["is_valid"] == true && data["solids"] == 1;
        // `load_reference` follows `oracle` links; a measurement must not point at a reference.
        if data.get("oracle").is_some() {
            return Err(fail("unexpected `oracle` key in the measurement".into()));
        }
        let measured = load_reference(&out).map_err(fail)?;
        Ok((valid, measured, source))
    }

    /// Runs `suite` (`tasks`, `modelmania` or `all`) and publishes `bench/results/<date>.json`
    /// (task rows) and `bench/results/modelmania-<date>.json`. Tasks come first, then
    /// ModelMania years. Returns `Err` after publishing what ran if the ModelMania data fails.
    pub fn run(&self, suite: &str) -> Result<Outcome, String> {
        let (want_tasks, want_mania) = check_suite(suite, &self.backends)?;
        let results = self.root.join("bench/results");
        let tasks_file = results.join(format!("{}.json", self.date));
        let mania_file = results.join(format!("modelmania-{}.json", self.date));
        for (want, path) in [(want_tasks, &tasks_file), (want_mania, &mania_file)] {
            if want && path.exists() {
                return Ok(Outcome::Skipped(path.clone()));
            }
        }
        let corpus = self.root.join("bench/tasks");
        let jobs = if want_tasks {
            benchmark_jobs_for(&corpus, &self.backends)?
        } else {
            Vec::new()
        };
        let pairs: Vec<&[crate::Job]> = jobs.chunks(self.backends.len()).collect();
        let mania = want_mania.then(|| self.mania_data());
        let mut units: Vec<Unit> = (0..pairs.len()).map(Unit::Task).collect();
        if let Some(Ok((_, bundles))) = &mania {
            units.extend(bundles.keys().map(|y| Unit::Year(*y)));
        }
        if units.is_empty() {
            return Err(mania
                .and_then(Result::err)
                .unwrap_or_else(|| "nothing to run".into()));
        }
        let (selected, cursor) = self.select(suite, &units)?;

        let mut summary = Vec::new();
        let mut traces = Vec::new();
        if want_tasks {
            let mut rows = Vec::new();
            for unit in &selected {
                if let Unit::Task(i) = unit {
                    for job in pairs[*i] {
                        rows.push(self.task_row(&corpus, job, &mut traces)?);
                    }
                }
            }
            let count = |backend: &str| {
                let of: Vec<_> = rows.iter().filter(|r| r["backend"] == backend).collect();
                let passed = of.iter().filter(|r| row_passed(r)).count();
                format!("{passed}/{}", of.len())
            };
            let counts: Vec<String> = self
                .backends
                .iter()
                .map(|b| format!("{} {}", b.name(), count(b.name())))
                .collect();
            summary.push(format!("tasks {}", counts.join(", ")));
            if rows.len() == jobs.len() {
                crate::publish_reports_for(&corpus, &self.backends, &results, &self.date, &rows)?;
            } else if !rows.is_empty() {
                let bytes = serde_json::to_vec(&rows).map_err(|e| e.to_string())?;
                write_new(&tasks_file, &bytes)?;
            }
            if !rows.is_empty() {
                eprintln!("bench: wrote {}", tasks_file.display());
            }
        }
        let mut failure = None;
        match mania {
            None => {}
            Some(Err(e)) => {
                summary.push("modelmania failed".into());
                failure = Some(format!("modelmania: {e}"));
            }
            Some(Ok((manifest, bundles))) => {
                let years: Vec<u64> = selected
                    .iter()
                    .filter_map(|u| match u {
                        Unit::Year(y) => Some(*y),
                        Unit::Task(_) => None,
                    })
                    .collect();
                match self.run_years(&manifest, &bundles, &years, &results, &mut traces) {
                    Ok(line) => summary.push(line),
                    Err(e) => failure = Some(e),
                }
                if failure.is_none() && !years.is_empty() {
                    eprintln!("bench: wrote {}", mania_file.display());
                }
            }
        }
        self.publish_traces(&results, traces)?;
        if let Some(e) = failure {
            return Err(e);
        }
        if let Some((path, cursor)) = cursor {
            fs::create_dir_all(&results)
                .and_then(|_| fs::write(&path, format!("{cursor}\n")))
                .map_err(|e| format!("write {}: {e}", path.display()))?;
        }
        Ok(Outcome::Ran(summary.join("; ")))
    }

    /// The manifest and the agent bundles of the ModelMania years with at least one scored phase.
    fn mania_data(&self) -> Result<(Value, BTreeMap<u64, mania_inputs::Bundle>), String> {
        let dataset = self.root.join("bench/modelmania");
        let bytes = fs::read(dataset.join("manifest.json"))
            .map_err(|e| format!("check manifest.json: {e}"))?;
        let manifest =
            serde_json::from_slice(&bytes).map_err(|e| format!("check manifest.json: {e}"))?;
        Ok((manifest, mania_inputs::prepare(&dataset)?))
    }

    /// Units of this run in corpus order. A limited run takes the next `limit / 2` units after
    /// the cursor of `suite` in `bench/results/cursor.json`. Also returns the advanced cursor
    /// file content; the caller writes it only after a successful run.
    #[allow(clippy::type_complexity)]
    fn select(
        &self,
        suite: &str,
        units: &[Unit],
    ) -> Result<(Vec<Unit>, Option<(PathBuf, Value)>), String> {
        let Some(limit) = self.limit else {
            return Ok((units.to_vec(), None));
        };
        let sessions = self.backends.len();
        let count = limit / sessions;
        if count == 0 {
            return Err(format!(
                "--limit {limit}: supply at least {sessions} (one task or year with each of the \
                 {sessions} backends)"
            ));
        }
        let path = self.root.join("bench/results/cursor.json");
        let mut cursor: Value = fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        let start = cursor[suite].as_u64().unwrap_or(0) as usize % units.len();
        let count = count.min(units.len());
        let mut selected: Vec<Unit> = (0..count)
            .map(|i| units[(start + i) % units.len()])
            .collect();
        selected.sort();
        cursor[suite] = json!((start + count) % units.len());
        Ok((selected, Some((path, cursor))))
    }

    /// One task session, measured and scored against the task reference.
    fn task_row(
        &self,
        corpus: &Path,
        job: &crate::Job,
        traces: &mut Vec<Value>,
    ) -> Result<Value, String> {
        let backend = job.backend.name();
        let unit = ("tasks", job.task.as_str(), backend);
        let (file, source_file) = model_files(job.backend, "model");
        eprintln!("bench: tasks {} ({backend})", job.task);
        let dir = JobDir::new(
            &job.task,
            &[("prompt.md".into(), job.prompt.clone().into_bytes())],
        )?;
        let reference = corpus.join(&job.task).join("reference.json");
        if job.task == speaker_mount::TASK {
            let outputs = speaker_mount::outputs(&reference)?;
            let session = self.session(unit, &dir, (&outputs, &[]), traces);
            return Ok(self.mount_row(job, &dir, &source_file, &reference, session));
        }
        if let Some(parts) = crate::load_parts(&reference)? {
            let names: Vec<String> = parts.iter().map(|(n, _)| n.clone()).collect();
            let session = self.session(unit, &dir, (&[], &names), traces);
            return Ok(self.parts_row(job, &dir, &parts, session));
        }
        let session = self.session(unit, &dir, (&[], &[]), traces);
        let mut errors: Vec<String> = session.error.iter().cloned().collect();
        let mut row = json!({
            "task": job.task, "backend": backend,
            "valid": false, "volume": false, "bbox": false, "face_types": false,
            "turns": null, "tool_calls": null, "input_tokens": null, "output_tokens": null,
            "wall_ms": session.wall.as_millis() as u64, "source": null, "error": null,
        });
        self.add_usage(&mut row, &session.events, &mut errors);
        self.add_version(&mut row, job.backend, &mut errors);
        if !session.timed_out {
            match self.measure(&dir, (&file, &source_file)) {
                Ok((valid, measured, source)) => {
                    row["source"] = json!(source);
                    match load_reference(&reference)
                        .and_then(|r| score_solid(valid, &normalized(&measured), &normalized(&r)))
                    {
                        Ok(s) => {
                            for (key, value) in [
                                ("valid", s.valid),
                                ("volume", s.volume),
                                ("bbox", s.bbox),
                                ("face_types", s.face_types),
                            ] {
                                row[key] = json!(value);
                            }
                        }
                        Err(e) => errors.push(format!("score: {e}")),
                    }
                }
                Err((e, source)) => {
                    row["source"] = json!(source);
                    errors.push(e);
                }
            }
        }
        if !errors.is_empty() {
            row["error"] = json!(errors.join("; "));
        }
        Ok(row)
    }

    /// Sets the session cost fields of a task row, or records why the usage is missing.
    fn add_usage(&self, row: &mut Value, events: &str, errors: &mut Vec<String>) {
        match self.usage(events) {
            Ok(u) => {
                row["turns"] = json!(u.turns);
                row["tool_calls"] = json!(u.tool_calls);
                row["input_tokens"] = json!(u.input);
                row["output_tokens"] = json!(u.output);
            }
            Err(e) => errors.push(format!("usage: {e}")),
        }
    }

    /// Sets `backend_version` on a text-to-cad row: the pin in `<t2c_home>/version`.
    fn add_version(&self, row: &mut Value, backend: Backend, errors: &mut Vec<String>) {
        if backend != Backend::TextToCad {
            return;
        }
        let version = self
            .t2c_home
            .as_ref()
            .ok_or_else(|| "set BENCH_T2C_HOME".to_owned())
            .and_then(|home| {
                let path = home.join("version");
                fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))
            });
        match version {
            Ok(v) => row["backend_version"] = json!(v.trim()),
            Err(e) => {
                row["backend_version"] = Value::Null;
                errors.push(format!(
                    "text-to-cad version: {e}; install it with scripts/bench-text-to-cad.sh"
                ));
            }
        }
    }

    /// The row of a multi-part task: each part's model file (`<name>.cad` or `<name>.py`)
    /// scored against its own reference. A row flag is true when it is true for every part;
    /// `parts` keeps the flags per part, and `source` joins the part files under a
    /// `# <file>` line each.
    fn parts_row(
        &self,
        job: &crate::Job,
        dir: &JobDir,
        parts: &[(String, SolidMeasurement)],
        session: Session,
    ) -> Value {
        const FLAGS: [&str; 4] = ["valid", "volume", "bbox", "face_types"];
        let backend = job.backend.name();
        let mut errors: Vec<String> = session.error.iter().cloned().collect();
        let mut row = json!({
            "task": job.task, "backend": backend,
            "valid": false, "volume": false, "bbox": false, "face_types": false, "parts": [],
            "turns": null, "tool_calls": null, "input_tokens": null, "output_tokens": null,
            "wall_ms": session.wall.as_millis() as u64, "source": null, "error": null,
        });
        self.add_usage(&mut row, &session.events, &mut errors);
        self.add_version(&mut row, job.backend, &mut errors);
        let mut sources = Vec::new();
        let mut scored = Vec::new();
        for (name, reference) in parts {
            let (file, source_file) = model_files(job.backend, name);
            let mut part = json!({
                "name": name, "valid": false, "volume": false, "bbox": false, "face_types": false,
            });
            if !session.timed_out {
                let measured = self.measure(dir, (&file, &source_file));
                let source = match &measured {
                    Ok((_, _, source)) => Some(source.clone()),
                    Err((_, source)) => source.clone(),
                };
                if let Some(source) = source {
                    sources.push(format!("# {source_file}\n{source}"));
                }
                match measured {
                    Ok((valid, measured, _)) => {
                        match score_solid(valid, &normalized(&measured), &normalized(reference)) {
                            Ok(s) => {
                                for (key, value) in
                                    FLAGS
                                        .into_iter()
                                        .zip([s.valid, s.volume, s.bbox, s.face_types])
                                {
                                    part[key] = json!(value);
                                }
                            }
                            Err(e) => errors.push(format!("score {file}: {e}")),
                        }
                    }
                    Err((e, _)) => errors.push(e),
                }
            }
            scored.push(part);
        }
        for key in FLAGS {
            row[key] = json!(scored.iter().all(|p| p[key] == true));
        }
        row["parts"] = json!(scored);
        if !sources.is_empty() {
            row["source"] = json!(sources.join("\n"));
        }
        if !errors.is_empty() {
            row["error"] = json!(errors.join("; "));
        }
        row
    }

    /// The speaker-wall-mount row: the six STL outputs scored by `speaker_mount::check`.
    /// `face_types` is null (STL has no B-Rep faces); `orientation` covers pz, normal and angle.
    fn mount_row(
        &self,
        job: &crate::Job,
        dir: &JobDir,
        file: &str,
        reference: &Path,
        session: Session,
    ) -> Value {
        let mut errors: Vec<String> = session.error.iter().cloned().collect();
        let mut row = json!({
            "task": job.task, "backend": job.backend.name(),
            "valid": false, "volume": false, "bbox": false, "orientation": false,
            "face_types": null, "outputs": null,
            "turns": null, "tool_calls": null, "input_tokens": null, "output_tokens": null,
            "wall_ms": session.wall.as_millis() as u64,
            "source": fs::read_to_string(dir.work().join(file)).ok(), "error": null,
        });
        self.add_usage(&mut row, &session.events, &mut errors);
        self.add_version(&mut row, job.backend, &mut errors);
        if !session.timed_out {
            match speaker_mount::check(reference, &dir.work()) {
                Ok(score) => {
                    for (key, value) in [
                        ("valid", score.valid),
                        ("volume", score.volume),
                        ("bbox", score.bbox),
                        ("orientation", score.orientation),
                    ] {
                        row[key] = json!(value);
                    }
                    errors.extend(
                        score
                            .outputs
                            .iter()
                            .filter_map(|o| o["error"].as_str().map(str::to_owned)),
                    );
                    row["outputs"] = json!(score.outputs);
                }
                Err(e) => errors.push(format!("score: {e}")),
            }
        }
        if !errors.is_empty() {
            row["error"] = json!(errors.join("; "));
        }
        row
    }

    /// Runs `years` with both backends, one session per year and backend (Phase 2 edits
    /// Phase 1 in the same session), and publishes them. The summary counts cadai.
    fn run_years(
        &self,
        manifest: &Value,
        bundles: &BTreeMap<u64, mania_inputs::Bundle>,
        years: &[u64],
        results: &Path,
        traces: &mut Vec<Value>,
    ) -> Result<String, String> {
        let mut sessions =
            BTreeMap::from([("cadai", Sessions::new()), ("build123d", Sessions::new())]);
        let mut counts = [0usize; 2];
        let mut totals = [0usize; 2];
        let mut rows = Vec::new();
        for year in years {
            let row = manifest["years"]
                .as_array()
                .and_then(|rows| rows.iter().find(|r| r["year"] == *year))
                .ok_or_else(|| format!("{year}: missing manifest row"))?;
            rows.push(row.clone());
            let files: Vec<(PathBuf, Vec<u8>)> = bundles[year]
                .iter()
                .map(|(p, b)| (p.clone(), b.clone()))
                .collect();
            for backend in ["cadai", "build123d"] {
                eprintln!("bench: modelmania {year} ({backend})");
                let dir = JobDir::new(&year.to_string(), &files)?;
                let mut report = self.mania_session(row, (*year, backend), &dir, traces);
                if backend == "cadai" {
                    let passed = mania_inputs::score_year(row, &report)?;
                    for (i, pass) in passed.into_iter().enumerate() {
                        if let Some(pass) = pass {
                            counts[i] += usize::from(pass);
                            totals[i] += 1;
                        }
                    }
                }
                let wall = Duration::from_millis(report["wall_ms"].as_u64().unwrap_or(0));
                if let Some(map) = report.as_object_mut() {
                    map.remove("wall_ms");
                }
                sessions
                    .get_mut(backend)
                    .expect("known backend")
                    .insert(*year, (report.to_string().into_bytes(), wall));
            }
        }
        if !years.is_empty() {
            // Publish only the years of this run.
            mania_inputs::publish(
                results,
                &self.date,
                &json!({ "years": rows }),
                &sessions["cadai"],
                &sessions["build123d"],
            )?;
        }
        Ok(format!(
            "modelmania {}",
            mania_inputs::phase_summary(counts, totals)
        ))
    }

    /// One ModelMania session; the report has `phase1`, `phase2`, `turns`, `tool_calls`,
    /// `tokens`, `error`. An unscored phase (no official answer) is not measured and is `null`.
    fn mania_session(
        &self,
        row: &Value,
        (year, backend): (u64, &str),
        dir: &JobDir,
        traces: &mut Vec<Value>,
    ) -> Value {
        let unit = year.to_string();
        let session = self.session(("modelmania", &unit, backend), dir, (&[], &[]), traces);
        let mut errors: Vec<String> = session.error.iter().cloned().collect();
        let (turns, tokens, split, tool_calls) = match self.usage(&session.events) {
            Ok(u) => (
                u.turns as u64,
                u.input + u.output,
                Some((u.input, u.output)),
                Some(u.tool_calls),
            ),
            Err(e) => {
                errors.push(format!("usage: {e}"));
                (0, 0, None, None)
            }
        };
        let density = mass_per_mm3(row);
        let ext = if backend == "cadai" { "cad" } else { "py" };
        let mut report = json!({
            "turns": turns, "tool_calls": tool_calls, "tokens": tokens,
            "wall_ms": session.wall.as_millis() as u64,
            "input_tokens": split.map(|s| s.0), "output_tokens": split.map(|s| s.1),
        });
        for phase in mania_inputs::PHASES {
            if !mania_inputs::scored(row, phase) {
                report[phase] = Value::Null;
                continue;
            }
            let mut result =
                json!({"valid": false, "mass_g": null, "volume_mm3": null, "source": null});
            // A volume answer needs no density (years without material), but mm drawings:
            // the measured volume is in mm³.
            let volume_only = row["units"]["length"] == "mm"
                && mania_inputs::answer(row, phase).is_ok_and(|a| a["quantity"] != "mass");
            if !session.timed_out {
                let file = format!("{phase}.{ext}");
                match (self.measure(dir, (&file, &file)), &density) {
                    (Ok((valid, measured, source)), Ok(density)) => {
                        result["source"] = json!(source);
                        result["volume_mm3"] = json!(measured.volume);
                        result["mass_g"] = json!(measured.volume * density);
                        result["valid"] = json!(valid);
                    }
                    (Ok((valid, measured, source)), Err(_)) if volume_only => {
                        result["source"] = json!(source);
                        result["volume_mm3"] = json!(measured.volume);
                        result["valid"] = json!(valid);
                    }
                    (Ok((_, _, source)), Err(e)) => {
                        result["source"] = json!(source);
                        errors.push(format!("{phase}: {e}"));
                    }
                    (Err((e, source)), _) => {
                        result["source"] = json!(source);
                        errors.push(format!("{phase}: {e}"));
                    }
                }
            }
            report[phase] = result;
        }
        report["error"] = if errors.is_empty() {
            Value::Null
        } else {
            json!(errors.join("; "))
        };
        report
    }
}

/// A task row passes when all its score flags are true. The speaker mount scores
/// `orientation` instead of `face_types`.
pub fn row_passed(row: &Value) -> bool {
    let flags = if row["task"] == speaker_mount::TASK {
        ["valid", "volume", "bbox", "orientation"]
    } else {
        ["valid", "volume", "bbox", "face_types"]
    };
    flags.iter().all(|k| row[*k] == true)
}

/// Grams per mm³ from the manifest material density: 1 kg/m³ = 1e-6 g/mm³,
/// 1 g/cm³ = 1e-3 g/mm³.
pub fn mass_per_mm3(row: &Value) -> Result<f64, String> {
    if row["units"]["length"] != "mm" {
        return Err(format!(
            "expected length unit mm, got {}",
            row["units"]["length"]
        ));
    }
    let density = &row["material"]["density"];
    let factor = match density["unit"].as_str() {
        Some("kg/m^3") => 1e-6,
        Some("g/cm^3") => 1e-3,
        _ => {
            return Err(format!(
                "expected density in kg/m^3 or g/cm^3, got {}",
                density["unit"]
            ))
        }
    };
    density["value"]
        .as_f64()
        .filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| v * factor)
        .ok_or_else(|| "expected a positive density value".into())
}

/// Face type names through cadai's counters, so `BEZIER`/`BSPLINE` and the non-analytic kinds
/// compare equal on both sides.
fn normalized(m: &SolidMeasurement) -> SolidMeasurement {
    let c = face_types_as_cadai(&m.face_types);
    let face_types = [
        ("PLANE", c.plane),
        ("CYLINDER", c.cylinder),
        ("CONE", c.cone),
        ("SPHERE", c.sphere),
        ("TORUS", c.torus),
        ("BSPLINE", c.spline),
        ("OTHER", c.other),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(k, n)| (k.to_owned(), n))
    .collect();
    SolidMeasurement {
        face_types,
        ..m.clone()
    }
}
