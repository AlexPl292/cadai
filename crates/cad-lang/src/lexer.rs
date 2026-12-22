//! Tokens of the model language. Newlines end statements, except inside `(` `)` and `[` `]`.

use crate::Pos;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tok {
    Ident(String),
    Num(f64),
    /// A string literal in `"..."` or `'...'`, without the quotes.
    Str(String),
    /// A string literal without its closing quote on the same line.
    BadStr(String),
    /// One of `+ - * / & ( ) [ ] , = .`
    Sym(char),
    /// The power operator as written: `**` or `^`.
    Pow(&'static str),
    Newline,
    /// A number literal that does not parse, e.g. `1e`.
    BadNum(String),
    /// A character the language does not use.
    Invalid(char),
    Eof,
}

impl Tok {
    /// Short description for error messages.
    pub(crate) fn describe(&self) -> String {
        match self {
            Tok::Ident(s) => format!("name `{s}`"),
            Tok::Num(n) => format!("number `{n}`"),
            Tok::Str(s) => format!("string `\"{s}\"`"),
            Tok::BadStr(s) => format!("unterminated string `{s}`"),
            Tok::Sym(c) => format!("`{c}`"),
            Tok::Pow(s) => format!("`{s}`"),
            Tok::Newline => "end of line".into(),
            Tok::BadNum(s) => format!("malformed number `{s}`"),
            Tok::Invalid(c) => format!("character `{c}`"),
            Tok::Eof => "end of file".into(),
        }
    }
}

/// Splits `src` into tokens with their positions. Never fails: bad input becomes
/// `Tok::Invalid` / `Tok::BadNum`, which the parser reports at its position.
/// The second vector holds, for each token, whether whitespace or a comment comes
/// right before it.
pub(crate) fn lex(src: &str) -> (Vec<(Tok, Pos)>, Vec<bool>) {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut spaced = Vec::new();
    let mut gap = false;
    let (mut i, mut line, mut col) = (0usize, 1usize, 1usize);
    let mut depth = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let pos = Pos { line, col };
        if c == '\n' {
            if depth == 0 {
                out.push((Tok::Newline, pos));
                spaced.push(gap);
            }
            gap = true;
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if c.is_whitespace() {
            gap = true;
            i += 1;
            col += 1;
            continue;
        }
        if c == '#' {
            gap = true;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        let start = i;
        let next_is_digit = chars.get(i + 1).is_some_and(|d| d.is_ascii_digit());
        let tok = if c.is_ascii_digit() || (c == '.' && next_is_digit) {
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                i += 1;
                if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                    i += 1;
                }
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            // A literal glued to a name (`2x`) is malformed too.
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            match text.parse::<f64>() {
                Ok(n) if n.is_finite() => Tok::Num(n),
                _ => Tok::BadNum(text),
            }
        } else if c == '"' || c == '\'' {
            i += 1;
            while i < chars.len() && chars[i] != c && chars[i] != '\n' {
                i += 1;
            }
            if i < chars.len() && chars[i] == c {
                i += 1;
                Tok::Str(chars[start + 1..i - 1].iter().collect())
            } else {
                Tok::BadStr(chars[start..i].iter().collect())
            }
        } else if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            Tok::Ident(chars[start..i].iter().collect())
        } else {
            i += 1;
            match c {
                '(' | '[' => {
                    depth += 1;
                    Tok::Sym(c)
                }
                ')' | ']' => {
                    depth = depth.saturating_sub(1);
                    Tok::Sym(c)
                }
                '^' => Tok::Pow("^"),
                '*' if chars.get(i) == Some(&'*') => {
                    i += 1;
                    Tok::Pow("**")
                }
                '+' | '-' | '*' | '/' | '&' | ',' | '=' | '.' => Tok::Sym(c),
                _ => Tok::Invalid(c),
            }
        };
        col += i - start;
        out.push((tok, pos));
        spaced.push(gap);
        gap = false;
    }
    out.push((Tok::Eof, Pos { line, col }));
    spaced.push(gap);
    (out, spaced)
}
