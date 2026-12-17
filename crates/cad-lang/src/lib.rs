//! Text model language: parser, evaluator, error messages, grammar.
//!
//! A `.cad` file is a list of statements `name = expr`, one per line. See `grammar/cad.ebnf`.

use std::fmt;

use cad_kernel::Kernel;

/// A language error at a source position. Written for an LLM reader.
#[derive(Debug, Clone, PartialEq)]
pub struct LangError {
    /// 1-based line.
    pub line: usize,
    /// 1-based column, in characters.
    pub col: usize,
    /// What failed.
    pub message: String,
    /// What to try.
    pub hint: String,
}

impl fmt::Display for LangError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, col {}: {} Hint: {}",
            self.line, self.col, self.message, self.hint
        )
    }
}

impl std::error::Error for LangError {}

/// Parsed program.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {}

/// Parses a `.cad` source without evaluating it.
pub fn parse(_src: &str) -> Result<Program, LangError> {
    todo!()
}

/// Result of evaluating a `.cad` source.
pub struct Model<S> {
    /// Named shapes in order of first assignment, each with its final value.
    pub parts: Vec<(String, S)>,
    /// Name of the output part: `result` if assigned, else the last assigned shape.
    pub result_name: String,
}

impl<S> Model<S> {
    /// The output part.
    pub fn result(&self) -> &S {
        &self
            .parts
            .iter()
            .find(|(n, _)| *n == self.result_name)
            .expect("result_name names a part")
            .1
    }
}

/// Parses and evaluates a `.cad` source with `kernel`.
pub fn eval<K: Kernel>(_kernel: &K, _src: &str) -> Result<Model<K::Shape>, LangError> {
    todo!()
}
