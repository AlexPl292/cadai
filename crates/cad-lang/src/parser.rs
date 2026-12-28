//! Recursive-descent parser. Grammar: `grammar/cad.ebnf`.

use crate::lexer::{lex, Tok};
use crate::{Arg, BinOp, Expr, ExprKind, LangError, Pos, Program, Stmt};

/// Limit for the depth of an expression tree and for the parser's own recursion
/// (parentheses, brackets, unary minus, exponents). Long operator and method chains build deep trees
/// too. Deeper input is an error, so neither parsing, evaluating nor dropping the tree can
/// overflow the stack.
const MAX_DEPTH: usize = 100;

/// What to write instead of a Python loop or list comprehension.
const NO_LOOPS_HINT: &str = "For copies of a shape use `pattern_linear(shape, direction, count, \
     spacing)` or `pattern_circular(shape, count)` for polar copies (alias `polar_pattern`; \
     there is no `pattern_polar`; see `cad spec patterns`). Else write the items out in an \
     explicit list, e.g. `[a.move(0, 0, 0), a.move(10, 0, 0)]`.";

/// Functions that form a statement without `name =`: they check or describe the model and
/// have no value.
pub(crate) const BARE_STATEMENTS: &[&str] = &["expect", "material"];

/// An expression with the depth of its tree.
type Parsed = Result<(Expr, usize), LangError>;

pub(crate) fn parse(src: &str) -> Result<Program, LangError> {
    let (toks, spaced) = lex(src);
    let mut p = Parser {
        toks,
        spaced,
        i: 0,
        depth: 0,
    };
    let mut statements = Vec::new();
    loop {
        while p.peek() == &Tok::Newline {
            p.i += 1;
        }
        if p.peek() == &Tok::Eof {
            break;
        }
        statements.push(p.statement()?);
        match p.peek() {
            Tok::Newline | Tok::Eof => {}
            t => {
                return Err(p.error_here(
                    format!("unexpected {} after the expression.", t.describe()),
                    "Write one statement `name = expression` per line; join shapes with \
                     `+`, `-` or `&`."
                        .into(),
                ))
            }
        }
    }
    Ok(Program { statements })
}

/// Parses `src` as one expression on one line.
pub(crate) fn parse_expr(src: &str) -> Result<Expr, LangError> {
    let (toks, spaced) = lex(src);
    let mut p = Parser {
        toks,
        spaced,
        i: 0,
        depth: 0,
    };
    let (e, _) = p.expr()?;
    match p.peek() {
        Tok::Eof => Ok(e),
        t => Err(p.error_here(
            format!("unexpected {} after the expression.", t.describe()),
            "Write one expression.".into(),
        )),
    }
}

struct Parser {
    toks: Vec<(Tok, Pos)>,
    /// Per token: whitespace or a comment comes right before it.
    spaced: Vec<bool>,
    i: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        self.toks.get(self.i).map(|(t, _)| t).unwrap_or(&Tok::Eof)
    }

    fn pos(&self) -> Pos {
        self.toks
            .get(self.i)
            .or(self.toks.last())
            .map(|(_, p)| *p)
            .unwrap_or(Pos { line: 1, col: 1 })
    }

    fn bump(&mut self) -> (Tok, Pos) {
        let pos = self.pos();
        let tok = self.peek().clone();
        if self.i < self.toks.len() {
            self.i += 1;
        }
        (tok, pos)
    }

    fn error_here(&self, message: String, hint: String) -> LangError {
        let pos = self.pos();
        let (message, hint) = match self.peek() {
            Tok::Invalid(c) => (
                format!("unexpected character `{c}`."),
                "Operators are `+` (union), `-` (difference), `&` (intersection), `*`, `/` and \
                 `**` (power; numbers only); comments start with `#`."
                    .into(),
            ),
            Tok::BadStr(s) => (
                format!("unterminated string `{s}`: the closing quote is missing."),
                "Close the string on the same line with the quote it starts with, e.g. \
                 `\">Z\"`."
                    .into(),
            ),
            Tok::BadNum(s) => (
                format!("malformed number `{s}`."),
                "Write numbers like `5`, `2.5` or `1e-3`; multiply with `*`, e.g. `2 * x`.".into(),
            ),
            _ => (message, hint),
        };
        LangError {
            line: pos.line,
            col: pos.col,
            message,
            hint,
        }
    }

    fn expect_sym(&mut self, c: char, context: &str) -> Result<(), LangError> {
        if self.peek() == &Tok::Sym(c) {
            self.i += 1;
            return Ok(());
        }
        let found = self.peek().describe();
        Err(self.error_here(
            format!("expected `{c}` {context}, found {found}."),
            format!("Add the missing `{c}`."),
        ))
    }

    fn statement(&mut self) -> Result<Stmt, LangError> {
        let pos = self.pos();
        let assign_hint = "Every statement assigns a name: `name = expression`, e.g. \
                           `result = box(10, 10, 10)`.";
        let name = match self.peek().clone() {
            Tok::Ident(n) => n,
            t => {
                return Err(self.error_here(
                    format!("expected a statement `name = ...`, found {}.", t.describe()),
                    assign_hint.into(),
                ))
            }
        };
        if let Some(check) = self.bare_call() {
            let (value, _) = self.expr()?;
            let whole = matches!(
                &value.kind,
                ExprKind::Call { name, .. } | ExprKind::Method { name, .. }
                    if name.to_lowercase() == check
            );
            if !whole {
                return Err(LangError {
                    line: value.pos.line,
                    col: value.pos.col,
                    message: format!(
                        "`{check}(...)` is a statement on its own line; it has no value to \
                         combine."
                    ),
                    hint: format!(
                        "Write the `{check}(...)` call alone on its line, e.g. \
                         `expect(result, volume=1000)`."
                    ),
                });
            }
            return Ok(Stmt {
                name: None,
                pos,
                value,
            });
        }
        if self.toks.get(self.i + 1).map(|(t, _)| t) != Some(&Tok::Sym('=')) {
            if name == "for" {
                return Err(LangError {
                    line: pos.line,
                    col: pos.col,
                    message: "cad has no loops: a `for` statement is Python syntax.".into(),
                    hint: NO_LOOPS_HINT.into(),
                });
            }
            return Err(LangError {
                line: pos.line,
                col: pos.col,
                message: format!(
                    "this statement does not assign a name with `=` (starts with `{name}`)."
                ),
                hint: assign_hint.into(),
            });
        }
        self.i += 2;
        let (value, _) = self.expr()?;
        Ok(Stmt {
            name: Some(name),
            pos,
            value,
        })
    }

    /// The statement function (`expect` or `material`) of a bare statement that starts at the
    /// current token: `expect(` or `name.expect(`.
    fn bare_call(&self) -> Option<&'static str> {
        let tok = |k: usize| self.toks.get(self.i + k).map(|(t, _)| t);
        let check = |k: usize| match tok(k) {
            Some(Tok::Ident(n)) => {
                let lower = n.to_lowercase();
                BARE_STATEMENTS.iter().copied().find(|s| *s == lower)
            }
            _ => None,
        };
        if tok(1) == Some(&Tok::Sym('(')) {
            return check(0);
        }
        if tok(1) == Some(&Tok::Sym('.')) && tok(3) == Some(&Tok::Sym('(')) {
            return check(2);
        }
        None
    }

    fn too_deep(pos: Pos) -> LangError {
        LangError {
            line: pos.line,
            col: pos.col,
            message: format!(
                "expression is nested deeper than {MAX_DEPTH} levels (long operator or method \
                 chains count as nesting)."
            ),
            hint: "Split it into several named statements, e.g. `a = p + q` then \
                   `b = a + r`."
                .into(),
        }
    }

    /// Builds a node whose tree depth is `depth`; rejects trees deeper than `MAX_DEPTH`.
    fn node(kind: ExprKind, pos: Pos, depth: usize) -> Parsed {
        if depth > MAX_DEPTH {
            return Err(Self::too_deep(pos));
        }
        Ok((Expr { kind, pos }, depth))
    }

    /// Runs `f` one parser recursion level deeper.
    fn nested(&mut self, f: fn(&mut Parser) -> Parsed) -> Parsed {
        if self.depth >= MAX_DEPTH {
            return Err(Self::too_deep(self.pos()));
        }
        self.depth += 1;
        let r = f(self);
        self.depth -= 1;
        r
    }

    fn expr(&mut self) -> Parsed {
        self.nested(Parser::and_expr)
    }

    fn binary(&mut self, ops: &[(char, BinOp)], next: fn(&mut Parser) -> Parsed) -> Parsed {
        let (mut left, mut depth) = next(self)?;
        while let Tok::Sym(c) = self.peek() {
            let Some(&(_, op)) = ops.iter().find(|(s, _)| s == c) else {
                break;
            };
            let (_, pos) = self.bump();
            let (right, rd) = next(self)?;
            (left, depth) = Self::node(
                ExprKind::Bin(op, Box::new(left), Box::new(right)),
                pos,
                1 + depth.max(rd),
            )?;
        }
        Ok((left, depth))
    }

    fn and_expr(&mut self) -> Parsed {
        self.binary(&[('&', BinOp::And)], Parser::sum)
    }

    fn sum(&mut self) -> Parsed {
        self.binary(&[('+', BinOp::Add), ('-', BinOp::Sub)], Parser::term)
    }

    fn term(&mut self) -> Parsed {
        self.binary(&[('*', BinOp::Mul), ('/', BinOp::Div)], Parser::unary)
    }

    fn unary(&mut self) -> Parsed {
        while self.peek() == &Tok::Sym('+') {
            self.i += 1;
        }
        if self.peek() == &Tok::Sym('-') {
            let (_, pos) = self.bump();
            let (inner, d) = self.nested(Parser::unary)?;
            return Self::node(ExprKind::Neg(Box::new(inner)), pos, d + 1);
        }
        self.power()
    }

    /// `x ** y`: the exponent is a `unary`, so it may have a sign and `**` groups from right
    /// to left.
    fn power(&mut self) -> Parsed {
        let (base, depth) = self.postfix()?;
        if !matches!(self.peek(), Tok::Pow(_)) {
            return Ok((base, depth));
        }
        let (_, pos) = self.bump();
        let (exponent, ed) = self.nested(Parser::unary)?;
        Self::node(
            ExprKind::Bin(BinOp::Pow, Box::new(base), Box::new(exponent)),
            pos,
            1 + depth.max(ed),
        )
    }

    fn postfix(&mut self) -> Parsed {
        let (mut e, mut depth) = self.primary()?;
        loop {
            if self.peek() == &Tok::Sym('[') {
                let prev_line = self.toks[self.i - 1].1.line;
                if self.pos().line != prev_line {
                    return Err(self.error_here(
                        "`[` at the start of a line follows a value, so it reads as an index \
                         into that value."
                            .into(),
                        "If `[` starts a new list item, add a `,` after the item before it. \
                         To index, put `[` on the same line as the value."
                            .into(),
                    ));
                }
                if self.spaced.get(self.i) == Some(&true) {
                    return Err(self.error_here(
                        "a space before `[` after a value: an index `[i]` touches its value."
                            .into(),
                        "If `[` starts a new list item, add a `,` before it. To index, remove \
                         the space: `v[i]`."
                            .into(),
                    ));
                }
                let (_, pos) = self.bump();
                let (index, id) = self.expr()?;
                if self.peek() == &Tok::Sym(',') {
                    return Err(self.error_here(
                        "an index `[i]` takes one number, found `,`.".into(),
                        "If `[` starts a new list item, add a `,` before that `[`. To index a \
                         list twice, write `p[1][0]`."
                            .into(),
                    ));
                }
                self.expect_sym(']', "to close the index `[`")?;
                (e, depth) = Self::node(
                    ExprKind::Index {
                        recv: Box::new(e),
                        index: Box::new(index),
                    },
                    pos,
                    1 + depth.max(id),
                )?;
                continue;
            }
            if self.peek() != &Tok::Sym('.') {
                break;
            }
            self.i += 1;
            let pos = self.pos();
            let name = match self.peek().clone() {
                Tok::Ident(n) => n,
                t => {
                    return Err(self.error_here(
                        format!("expected a method name after `.`, found {}.", t.describe()),
                        "Call a method like `part.move(1, 2, 3)`.".into(),
                    ))
                }
            };
            self.i += 1;
            self.expect_sym('(', &format!("after method name `{name}`"))?;
            let (args, ad) = self.args(&name)?;
            (e, depth) = Self::node(
                ExprKind::Method {
                    recv: Box::new(e),
                    name,
                    args,
                },
                pos,
                1 + depth.max(ad),
            )?;
        }
        Ok((e, depth))
    }

    fn primary(&mut self) -> Parsed {
        let pos = self.pos();
        match self.peek().clone() {
            Tok::Num(n) => {
                self.i += 1;
                Self::node(ExprKind::Num(n), pos, 1)
            }
            Tok::Str(s) => {
                self.i += 1;
                Self::node(ExprKind::Str(s), pos, 1)
            }
            Tok::Ident(name) => {
                self.i += 1;
                if self.peek() == &Tok::Sym('(') {
                    self.i += 1;
                    let (args, ad) = self.args(&name)?;
                    Self::node(ExprKind::Call { name, args }, pos, 1 + ad)
                } else {
                    Self::node(ExprKind::Var(name), pos, 1)
                }
            }
            Tok::Sym('(') => {
                self.i += 1;
                let e = self.expr()?;
                self.expect_sym(')', "to close `(`")?;
                Ok(e)
            }
            Tok::Sym('[') => {
                self.i += 1;
                let mut items = Vec::new();
                let mut depth = 0;
                while self.peek() != &Tok::Sym(']') {
                    let (item, d) = self.expr()?;
                    items.push(item);
                    depth = depth.max(d);
                    if self.peek() == &Tok::Sym(',') {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
                if matches!(self.peek(), Tok::Ident(n) if n == "for") {
                    return Err(self.error_here(
                        "cad has no list comprehensions or loops: `[... for ...]` is Python \
                         syntax."
                            .into(),
                        NO_LOOPS_HINT.into(),
                    ));
                }
                self.expect_sym(']', "to close the vector `[`")?;
                Self::node(ExprKind::Vector(items), pos, 1 + depth)
            }
            t => Err(self.error_here(
                format!("expected a value, found {}.", t.describe()),
                "A value is a number, a string like `\">Z\"`, a name, a call like \
                 `box(1, 2, 3)`, `[x, y, z]` or `( ... )`."
                    .into(),
            )),
        }
    }

    /// Arguments after the opening `(` up to and including `)`, with the deepest argument
    /// tree depth.
    fn args(&mut self, callee: &str) -> Result<(Vec<Arg>, usize), LangError> {
        let mut args: Vec<Arg> = Vec::new();
        let mut depth = 0;
        while self.peek() != &Tok::Sym(')') {
            let pos = self.pos();
            let is_kw = matches!(self.peek(), Tok::Ident(_))
                && self.toks.get(self.i + 1).map(|(t, _)| t) == Some(&Tok::Sym('='));
            if is_kw {
                let Tok::Ident(name) = self.peek().clone() else {
                    unreachable!("checked by is_kw")
                };
                self.i += 2;
                let (value, d) = self.expr()?;
                depth = depth.max(d);
                args.push(Arg {
                    keyword: Some(name),
                    pos,
                    value,
                });
            } else {
                if args.iter().any(|a| a.keyword.is_some()) {
                    return Err(LangError {
                        line: pos.line,
                        col: pos.col,
                        message: format!(
                            "positional argument after a keyword argument in `{callee}(...)`."
                        ),
                        hint: "Put positional arguments first, or name this one too \
                               (e.g. `h=2`)."
                            .into(),
                    });
                }
                let (value, d) = self.expr()?;
                depth = depth.max(d);
                args.push(Arg {
                    keyword: None,
                    pos,
                    value,
                });
            }
            if self.peek() == &Tok::Sym(',') {
                self.i += 1;
            } else {
                break;
            }
        }
        self.expect_sym(')', &format!("to close the arguments of `{callee}(`"))?;
        Ok((args, depth))
    }
}
