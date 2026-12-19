//! Agent session: atomic evaluation, undo, checkpoints, observation of each change.

use std::fmt;
use std::rc::Rc;

use cad_core::observe::{num, observe, Snapshot};
use cad_kernel::{Kernel, KernelError};

use crate::{Check, LangError, Model};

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

/// Report lines of the `expect` checks, each after a line feed: one `expect ok: ...` line
/// that names the passed quantities, then one `expect FAILED ...` line per failed check.
fn check_lines(checks: &[Check]) -> String {
    let mut ok: Vec<&str> = Vec::new();
    for c in checks.iter().filter(|c| c.passed()) {
        let q = c.quantity.split(' ').next().unwrap_or(&c.quantity);
        if !ok.contains(&q) {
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
        let program = crate::parse(src)?;
        let model = crate::eval::run(self.kernel, &program)?;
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
        let checks = check_lines(&model.checks);
        let warnings: String = model
            .warnings
            .iter()
            .map(|w| format!("\nwarning: {w}"))
            .collect();
        let text = self.commit(Rc::new(State {
            source: src.to_string(),
            model,
            snapshot,
        }));
        Ok(text + &checks + &warnings)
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
