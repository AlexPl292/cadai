//! Agent session: atomic evaluation, undo, checkpoints, observation of each change.

use std::fmt;
use std::rc::Rc;

use cad_core::observe::{num, observe, Snapshot};
use cad_kernel::{Kernel, KernelError};

use crate::{Check, Echo, LangError, Model, Program};

/// A session operation that cannot run (nothing to undo, unknown checkpoint, ...).
#[derive(Debug, Clone, PartialEq)]
pub struct SessionError {
    /// What failed.
    pub message: String,
    /// What to try.
    pub hint: String,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} Hint: {}", self.message, self.hint)
    }
}

impl std::error::Error for SessionError {}

/// Why [`Session::eval_with_warnings`] gave no model: the error and the warnings raised
/// before it.
#[derive(Debug, Clone, PartialEq)]
pub struct EvalFailure {
    pub error: LangError,
    /// Warnings raised by the statements evaluated up to the failure (the failing one
    /// included), each once, in program order.
    pub warnings: Vec<LangError>,
}

impl fmt::Display for EvalFailure {
    /// The error, then one `warning: ...` line per warning.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.error, warning_lines(&self.warnings))
    }
}

impl std::error::Error for EvalFailure {}

/// `warnings` with each warning once, in the order first raised.
pub(crate) fn each_once(warnings: &[LangError]) -> Vec<LangError> {
    let mut out: Vec<LangError> = Vec::new();
    for w in warnings {
        if !out.contains(w) {
            out.push(w.clone());
        }
    }
    out
}

/// One `warning: ...` line per warning, each after a line feed.
pub fn warning_lines(warnings: &[LangError]) -> String {
    warnings.iter().map(|w| format!("\nwarning: {w}")).collect()
}

/// Why [`Session::eval_part`] gave no model.
#[derive(Debug, Clone, PartialEq)]
pub struct PartEvalError {
    /// The error text: a [`LangError`] with its position, or that the asked name is no part.
    pub message: String,
    /// The last part finished before the failing statement, when [`Session::eval_part`] can
    /// evaluate it: no later statement assigns its name again.
    pub last_part: Option<String>,
    /// Warnings raised by the statements evaluated up to the failure (the failing one
    /// included), each once, in program order. [`PartEvalError::message`] does not hold them.
    pub warnings: Vec<LangError>,
}

impl fmt::Display for PartEvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PartEvalError {}

/// Report lines of the `expect` checks, each after a line feed: one `expect ok: ...` line
/// that names the quantities whose component checks all passed, then one
/// `expect FAILED ...` line per failed check.
fn check_lines(checks: &[Check]) -> String {
    // A quantity of one `expect` (e.g. `bbox`, checked as `bbox x`, `bbox y`, `bbox z`) is
    // ok only when every component check of it passes.
    let head = |c: &Check| {
        c.quantity
            .split(' ')
            .next()
            .unwrap_or(&c.quantity)
            .to_owned()
    };
    let mut ok: Vec<String> = Vec::new();
    for c in checks {
        let q = head(c);
        let whole = checks
            .iter()
            .filter(|d| d.pos == c.pos && head(d) == q)
            .all(Check::passed);
        if whole && !ok.contains(&q) {
            ok.push(q);
        }
    }
    let mut out = String::new();
    if !ok.is_empty() {
        out.push_str(&format!("\nexpect ok: {}", ok.join(", ")));
    }
    for c in checks.iter().filter(|c| !c.passed()) {
        let diff = c.measured - c.expected;
        let percent = if c.expected == 0.0 {
            String::new()
        } else {
            format!(", {:+.2} %", 100.0 * diff / c.expected.abs())
        };
        out.push_str(&format!(
            "\nexpect FAILED line {}, col {}: {} {}, expected {} (diff {}{percent}; tol {} %)",
            c.pos.line,
            c.pos.col,
            c.quantity,
            num(c.measured),
            num(c.expected),
            num(diff),
            num(100.0 * c.tol)
        ));
    }
    out
}

/// Most selection echo lines in one observation.
const MAX_ECHOES: usize = 3;

/// Token budget of the part observation with its selection echo; the echo fills only the
/// room left. The `expect`, warning and note lines come on top: the program asks for them,
/// or they say that a result was not fully checked.
const OBSERVATION_BUDGET: usize = 150;

/// Conservative token estimate: a punctuation char is 1 token, a letter run ceil(len/4), a
/// digit run ceil(len/3); whitespace is free.
fn tokens(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let (mut n, mut i) = (0, 0);
    while i < chars.len() {
        let c = chars[i];
        let run = |i: &mut usize, f: fn(char) -> bool| {
            let start = *i;
            while *i < chars.len() && f(chars[*i]) {
                *i += 1;
            }
            *i - start
        };
        if c.is_whitespace() {
            i += 1;
        } else if c.is_alphabetic() || c == '_' {
            n += run(&mut i, |c| c.is_alphabetic() || c == '_').div_ceil(4);
        } else if c.is_ascii_digit() {
            n += run(&mut i, |c| c.is_ascii_digit()).div_ceil(3);
        } else {
            n += 1;
            i += 1;
        }
    }
    n
}

/// Selection echo lines, each after a line feed, within `room` tokens: the newest
/// [`MAX_ECHOES`] echoes, each in full or, if that does not fit, without its location;
/// older echoes are counted in one `select: +N earlier` line.
fn echo_lines(echoes: &[Echo], room: usize) -> String {
    let mut shown: Vec<&str> = Vec::new();
    let mut used = 0;
    for e in echoes.iter().rev().take(MAX_ECHOES) {
        let pick = [&e.line, &e.short]
            .into_iter()
            .find(|l| used + tokens(l) <= room);
        let Some(line) = pick else { break };
        used += tokens(line);
        shown.push(line);
    }
    let earlier = |n: usize| format!("select: +{n} earlier");
    // The `+N earlier` line needs room too: drop the oldest shown line (never the newest)
    // until it fits.
    while shown.len() > 1
        && echoes.len() > shown.len()
        && used + tokens(&earlier(echoes.len() - shown.len())) > room
    {
        let Some(line) = shown.pop() else { break };
        used -= tokens(line);
    }
    let mut out = String::new();
    let rest = echoes.len() - shown.len();
    if rest > 0 && used + tokens(&earlier(rest)) <= room {
        out.push('\n');
        out.push_str(&earlier(rest));
    }
    for line in shown.iter().rev() {
        out.push('\n');
        out.push_str(line);
    }
    out
}

/// One committed evaluation.
struct State<S> {
    source: String,
    model: Model<S>,
    snapshot: Snapshot,
}

/// A sequence of committed models. Every evaluation is a transaction: it commits a new model
/// or fails and leaves the session as it was.
pub struct Session<'k, K: Kernel> {
    kernel: &'k K,
    history: Vec<Rc<State<K::Shape>>>,
    checkpoints: Vec<(String, Rc<State<K::Shape>>)>,
}

impl<'k, K: Kernel> Session<'k, K> {
    /// An empty session.
    pub fn new(kernel: &'k K) -> Self {
        Session {
            kernel,
            history: Vec::new(),
            checkpoints: Vec::new(),
        }
    }

    /// Evaluates `src`. On success commits it and returns the observation of the result part
    /// against the previous model. On failure returns the error; the session is unchanged.
    pub fn eval(&mut self, src: &str) -> Result<String, LangError> {
        self.eval_with_warnings(src).map_err(|f| f.error)
    }

    /// [`Session::eval`] whose failure also holds the warnings raised before the error.
    pub fn eval_with_warnings(&mut self, src: &str) -> Result<String, EvalFailure> {
        let bare = |error: LangError| EvalFailure {
            error,
            warnings: Vec::new(),
        };
        let program = crate::parse(src).map_err(bare)?;
        let model = crate::eval::run_warned(self.kernel, &program)?;
        let warnings = each_once(&model.warnings);
        self.commit_model(src, &program, model)
            .map_err(|error| EvalFailure { error, warnings })
    }

    /// [`Session::eval`] of `src` up to the last assignment of `part`, with `part` as the
    /// output part. The later statements are parsed but not evaluated; the model counts them
    /// in [`Model::left_out`]. `None`: the whole program.
    pub fn eval_part(&mut self, src: &str, part: Option<&str>) -> Result<String, PartEvalError> {
        let program = crate::parse(src).map_err(|e| PartEvalError {
            message: e.to_string(),
            last_part: None,
            warnings: Vec::new(),
        })?;
        let model = crate::eval::run_part(self.kernel, &program, part)?;
        let warnings = each_once(&model.warnings);
        self.commit_model(src, &program, model)
            .map_err(|e| PartEvalError {
                message: e.to_string(),
                last_part: None,
                warnings,
            })
    }

    /// Measures and commits `model`, the evaluation of `program` with the text `src`; returns
    /// the observation of its result part against the previous model.
    fn commit_model(
        &mut self,
        src: &str,
        program: &Program,
        model: Model<K::Shape>,
    ) -> Result<String, LangError> {
        let result = model.result();
        let at = program
            .statements
            .iter()
            .rev()
            .find(|s| s.name.as_deref() == Some(model.result_name.as_str()))
            .map_or(crate::Pos { line: 1, col: 1 }, |s| s.pos);
        let measure_err = |e: KernelError| LangError {
            line: at.line,
            col: at.col,
            message: format!(
                "measuring the result part `{}` failed: {e}",
                model.result_name
            ),
            hint: "The model evaluated but cannot be measured; simplify the last feature."
                .to_string(),
        };
        let metrics = self.kernel.metrics(result).map_err(measure_err)?;
        let faces = self.kernel.faces(result).map_err(measure_err)?;
        let order: Vec<String> = program
            .statements
            .iter()
            .filter_map(|s| s.name.clone())
            .collect();
        let snapshot =
            Snapshot::new(&model.result_name, metrics, &faces, &order).with_density(model.density);
        let checks = check_lines(&model.checks)
            + &model
                .printability
                .iter()
                .map(|p| format!("\n{}", p.text))
                .collect::<String>()
            + &model
                .orientations
                .iter()
                .map(|o| format!("\n{}", o.text))
                .collect::<String>();
        let warnings: String = model
            .warnings
            .iter()
            .map(|w| format!("\nwarning: {w}"))
            .chain(model.notes.iter().map(|n| format!("\nnote: {n}")))
            .collect();
        let echoes = model.echoes.clone();
        let text = self.commit(Rc::new(State {
            source: src.to_string(),
            model,
            snapshot,
        }));
        let room = OBSERVATION_BUDGET.saturating_sub(tokens(&text));
        Ok(text + &echo_lines(&echoes, room) + &checks + &warnings)
    }

    /// Returns to the model before the last commit and returns its observation against the
    /// model it replaces.
    pub fn undo(&mut self) -> Result<String, SessionError> {
        if self.history.len() < 2 {
            return Err(SessionError {
                message: format!(
                    "nothing to undo: {} committed.",
                    if self.history.is_empty() {
                        "no model is"
                    } else {
                        "only one model is"
                    }
                ),
                hint: "Evaluate a model first; undo steps back one successful eval.".to_string(),
            });
        }
        let gone = self.history.pop().expect("history has 2 states");
        let now = self.history.last().expect("history has 1 state");
        Ok(observe(Some(&gone.snapshot), &now.snapshot))
    }

    /// Stores the current model under `name` (replaces an earlier checkpoint of that name).
    pub fn checkpoint(&mut self, name: &str) -> Result<(), SessionError> {
        let Some(now) = self.history.last() else {
            return Err(SessionError {
                message: format!("cannot create checkpoint `{name}`: no model is committed."),
                hint: "Evaluate a model first, then create the checkpoint.".to_string(),
            });
        };
        let now = Rc::clone(now);
        match self.checkpoints.iter_mut().find(|(n, _)| n == name) {
            Some(slot) => slot.1 = now,
            None => self.checkpoints.push((name.to_string(), now)),
        }
        Ok(())
    }

    /// Commits the model stored under `name` again and returns its observation against the
    /// model it replaces. [`Session::undo`] reverts a restore.
    pub fn restore(&mut self, name: &str) -> Result<String, SessionError> {
        let Some((_, state)) = self.checkpoints.iter().find(|(n, _)| n == name) else {
            let known: Vec<String> = self
                .checkpoints
                .iter()
                .map(|(n, _)| format!("`{n}`"))
                .collect();
            return Err(SessionError {
                message: format!("no checkpoint named `{name}`."),
                hint: if known.is_empty() {
                    "No checkpoints exist yet; create one with checkpoint(name).".to_string()
                } else {
                    format!("Known checkpoints: {}.", known.join(", "))
                },
            });
        };
        let state = Rc::clone(state);
        Ok(self.commit(state))
    }

    /// Makes `state` the current model and returns its observation against the previous one.
    fn commit(&mut self, state: Rc<State<K::Shape>>) -> String {
        let text = observe(self.snapshot(), &state.snapshot);
        self.history.push(state);
        text
    }

    /// Source of the current model.
    pub fn source(&self) -> Option<&str> {
        self.history.last().map(|s| s.source.as_str())
    }

    /// The current model.
    pub fn model(&self) -> Option<&Model<K::Shape>> {
        self.history.last().map(|s| &s.model)
    }

    /// Snapshot of the current result part.
    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.history.last().map(|s| &s.snapshot)
    }
}
