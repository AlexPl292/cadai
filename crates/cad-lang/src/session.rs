//! Agent session: atomic evaluation, undo, checkpoints, observation of each change.

use std::fmt;
use std::rc::Rc;

use cad_core::observe::Snapshot;
use cad_kernel::Kernel;

use crate::{LangError, Model};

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
        let _ = (self.kernel, src);
        todo!()
    }

    /// Returns to the model before the last commit and returns its observation against the
    /// model it replaces.
    pub fn undo(&mut self) -> Result<String, SessionError> {
        todo!()
    }

    /// Stores the current model under `name` (replaces an earlier checkpoint of that name).
    pub fn checkpoint(&mut self, name: &str) -> Result<(), SessionError> {
        let _ = (name, &self.checkpoints);
        todo!()
    }

    /// Commits the model stored under `name` again and returns its observation against the
    /// model it replaces. [`Session::undo`] reverts a restore.
    pub fn restore(&mut self, name: &str) -> Result<String, SessionError> {
        let _ = name;
        todo!()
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
