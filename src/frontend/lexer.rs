//! Zero-allocation, data-oriented lexer for `oxy` v0.1.
//!
//! Tokens are 12-byte `Copy` values (`TokenKind` + `Span`) that slice back into the
//! original source string on demand, avoiding per-token heap allocations.

use std::fmt;

use crate::diagnostics::{Diagnostic, Span};

/// Compact 1-byte token discriminant for `oxy` v0.1.
///
/// Only `let` is a hard keyword in v0.1; built-ins like `tensor` and `print` lex as
/// regular `Ident` tokens and parse through the uniform function-call path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TokenKind {
    // Keywords
    Let,

    // Identifiers and numeric literals (text recovered via `token.span.slice(source)`)
    Ident,
    Number,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Equal,

    // Delimiters
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Semicolon,

    Eof,
}

/// A single lexical token with its source byte span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    #[inline]
    pub const fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }

    #[inline]
    pub fn lexeme(self, source: &str) -> &str {
        self.span.slice(source)
    }
}

/// Specific lexical error categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LexErrorKind {
    UnexpectedChar(char),
    InvalidNumberExponent,
    SourceTooLarge,
}

/// A lexical error with the exact source span where it occurred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LexError {
    pub kind: LexErrorKind,
    pub span: Span,
}

impl LexError {
    pub fn to_diagnostic(self) -> Diagnostic {
        match self.kind {
            LexErrorKind::UnexpectedChar(ch) => {
                Diagnostic::error(format!("unexpected character '{ch}'"), self.span)
            }
            LexErrorKind::InvalidNumberExponent => {
                Diagnostic::error("invalid exponent in number literal", self.span)
                    .with_label("expected at least one digit after exponent")
            }
            LexErrorKind::SourceTooLarge => Diagnostic::error(
                "source file exceeds maximum supported size (4 GiB)",
                self.span,
            ),
        }
    }
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            LexErrorKind::UnexpectedChar(ch) => write!(
                f,
                "unexpected character '{ch}' at bytes {}..{}",
                self.span.start, self.span.end
            ),
            LexErrorKind::InvalidNumberExponent => write!(
                f,
                "invalid exponent in number literal at bytes {}..{}",
                self.span.start, self.span.end
            ),
            LexErrorKind::SourceTooLarge => {
                f.write_str("source file exceeds maximum supported size (4 GiB)")
            }
        }
    }
}

impl std::error::Error for LexError {}

/// Result of lexing a source string in a single pass.
///
/// Collects all lexical errors rather than stopping at the first invalid character.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexOutput {
    pub tokens: Vec<Token>,
    pub errors: Vec<LexError>,
}

impl LexOutput {
    #[inline]
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn into_result(self) -> Result<Vec<Token>, Vec<LexError>> {
        if self.errors.is_empty() {
            Ok(self.tokens)
        } else {
            Err(self.errors)
        }
    }
}

/// Tokenizes `source` into zero-allocation `Copy` tokens and any lexical errors.
pub fn tokenize(source: &str) -> LexOutput {
    Lexer::new(source).tokenize()
}

/// Single-pass byte-oriented UTF-8 lexer.
pub struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            pos: 0,
        }
    }

    pub fn tokenize(&mut self) -> LexOutput {
        if self.source.len() > u32::MAX as usize {
            return LexOutput {
                tokens: Vec::new(),
                errors: vec![LexError {
                    kind: LexErrorKind::SourceTooLarge,
                    span: Span::new(0, 0),
                }],
            };
        }

        // Modest upfront capacity estimate to minimize Vec reallocations on large inputs.
        let mut tokens = Vec::with_capacity(self.bytes.len() / 4 + 2);
        let mut errors = Vec::new();

        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];

            if b.is_ascii_whitespace() {
                self.pos += 1;
                continue;
            }

            let start = self.pos;
            match b {
                b'+' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::Plus, span(start, self.pos)));
                }
                b'-' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::Minus, span(start, self.pos)));
                }
                b'*' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::Star, span(start, self.pos)));
                }
                b'/' => {
                    if self.peek_byte(1) == Some(b'/') {
                        self.pos += 2;
                        self.skip_line_comment();
                    } else {
                        self.pos += 1;
                        tokens.push(Token::new(TokenKind::Slash, span(start, self.pos)));
                    }
                }
                b'=' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::Equal, span(start, self.pos)));
                }
                b'(' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::LParen, span(start, self.pos)));
                }
                b')' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::RParen, span(start, self.pos)));
                }
                b'[' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::LBracket, span(start, self.pos)));
                }
                b']' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::RBracket, span(start, self.pos)));
                }
                b',' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::Comma, span(start, self.pos)));
                }
                b';' => {
                    self.pos += 1;
                    tokens.push(Token::new(TokenKind::Semicolon, span(start, self.pos)));
                }
                b'0'..=b'9' => {
                    if let Some(tok) = self.lex_number(start, &mut errors) {
                        tokens.push(tok);
                    }
                }
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                    tokens.push(self.lex_ident_or_keyword(start));
                }
                _ => {
                    // Fallback to UTF-8 char decoding for non-ASCII whitespace or unexpected chars.
                    let ch = self.source[self.pos..]
                        .chars()
                        .next()
                        .expect("pos is always < bytes.len() and on a UTF-8 char boundary");
                    self.pos += ch.len_utf8();
                    if !ch.is_whitespace() {
                        errors.push(LexError {
                            kind: LexErrorKind::UnexpectedChar(ch),
                            span: span(start, self.pos),
                        });
                    }
                }
            }
        }

        let eof = span(self.pos, self.pos);
        tokens.push(Token::new(TokenKind::Eof, eof));

        LexOutput { tokens, errors }
    }

    #[inline]
    fn peek_byte(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    #[inline]
    fn skip_line_comment(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos] != b'\n' {
            self.pos += 1;
        }
    }

    fn lex_ident_or_keyword(&mut self, start: usize) -> Token {
        self.pos += 1;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_alphanumeric() || b == b'_' {
                self.pos += 1;
            } else {
                break;
            }
        }

        let token_span = span(start, self.pos);
        let kind = if &self.source[start..self.pos] == "let" {
            TokenKind::Let
        } else {
            TokenKind::Ident
        };
        Token::new(kind, token_span)
    }

    fn lex_number(&mut self, start: usize, errors: &mut Vec<LexError>) -> Option<Token> {
        self.consume_digits_and_underscores();

        // Fractional part: `.` followed by an ASCII digit (e.g. `3.14`, `1_000.25_5`).
        if self.peek_byte(0) == Some(b'.') && self.peek_byte(1).is_some_and(|b| b.is_ascii_digit())
        {
            self.pos += 1;
            self.consume_digits_and_underscores();
        }

        // Optional scientific notation exponent: `e`/`E` with optional `+`/`-` and digits.
        if matches!(self.peek_byte(0), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek_byte(0), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let has_exp_digits = self.consume_digits_and_underscores();
            if !has_exp_digits {
                errors.push(LexError {
                    kind: LexErrorKind::InvalidNumberExponent,
                    span: span(start, self.pos),
                });
                return None;
            }
        }

        Some(Token::new(TokenKind::Number, span(start, self.pos)))
    }

    /// Consumes ASCII digits and underscores, returning `true` if at least one digit was seen.
    fn consume_digits_and_underscores(&mut self) -> bool {
        let mut saw_digit = false;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'0'..=b'9' => {
                    saw_digit = true;
                    self.pos += 1;
                }
                b'_' => {
                    self.pos += 1;
                }
                _ => break,
            }
        }
        saw_digit
    }
}

#[inline]
fn span(start: usize, end: usize) -> Span {
    Span::new(start as u32, end as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::render_diagnostic;

    #[test]
    fn token_is_12_bytes_and_copy() {
        assert_eq!(std::mem::size_of::<TokenKind>(), 1);
        assert_eq!(std::mem::size_of::<Token>(), 12);

        let tok = Token::new(TokenKind::Let, Span::new(0, 3));
        let copy = tok;
        assert_eq!(tok, copy);
    }

    #[test]
    fn lexes_v0_1_target_program_with_exact_spans() {
        let source = "\
// Elementwise tensor demo
let a = tensor([1, 2, 3, 4]);
let b = tensor([5, 6, 7, 8]);
let c = (a + b) * 2;
print(c);";

        let out = tokenize(source);
        assert!(!out.has_errors(), "unexpected lex errors: {:?}", out.errors);

        let pairs: Vec<(TokenKind, &str)> = out
            .tokens
            .iter()
            .map(|t| (t.kind, t.lexeme(source)))
            .collect();

        assert_eq!(
            pairs,
            vec![
                (TokenKind::Let, "let"),
                (TokenKind::Ident, "a"),
                (TokenKind::Equal, "="),
                (TokenKind::Ident, "tensor"),
                (TokenKind::LParen, "("),
                (TokenKind::LBracket, "["),
                (TokenKind::Number, "1"),
                (TokenKind::Comma, ","),
                (TokenKind::Number, "2"),
                (TokenKind::Comma, ","),
                (TokenKind::Number, "3"),
                (TokenKind::Comma, ","),
                (TokenKind::Number, "4"),
                (TokenKind::RBracket, "]"),
                (TokenKind::RParen, ")"),
                (TokenKind::Semicolon, ";"),
                (TokenKind::Let, "let"),
                (TokenKind::Ident, "b"),
                (TokenKind::Equal, "="),
                (TokenKind::Ident, "tensor"),
                (TokenKind::LParen, "("),
                (TokenKind::LBracket, "["),
                (TokenKind::Number, "5"),
                (TokenKind::Comma, ","),
                (TokenKind::Number, "6"),
                (TokenKind::Comma, ","),
                (TokenKind::Number, "7"),
                (TokenKind::Comma, ","),
                (TokenKind::Number, "8"),
                (TokenKind::RBracket, "]"),
                (TokenKind::RParen, ")"),
                (TokenKind::Semicolon, ";"),
                (TokenKind::Let, "let"),
                (TokenKind::Ident, "c"),
                (TokenKind::Equal, "="),
                (TokenKind::LParen, "("),
                (TokenKind::Ident, "a"),
                (TokenKind::Plus, "+"),
                (TokenKind::Ident, "b"),
                (TokenKind::RParen, ")"),
                (TokenKind::Star, "*"),
                (TokenKind::Number, "2"),
                (TokenKind::Semicolon, ";"),
                (TokenKind::Ident, "print"),
                (TokenKind::LParen, "("),
                (TokenKind::Ident, "c"),
                (TokenKind::RParen, ")"),
                (TokenKind::Semicolon, ";"),
                (TokenKind::Eof, ""),
            ]
        );
    }

    #[test]
    fn lexes_numeric_formats_and_operators() {
        let source = "1_000_000 + 3.14_15 - 1e-4 / 2.5E+3 * 1e10";
        let out = tokenize(source);
        assert!(!out.has_errors());

        let pairs: Vec<(TokenKind, &str)> = out
            .tokens
            .iter()
            .map(|t| (t.kind, t.lexeme(source)))
            .collect();

        assert_eq!(
            pairs,
            vec![
                (TokenKind::Number, "1_000_000"),
                (TokenKind::Plus, "+"),
                (TokenKind::Number, "3.14_15"),
                (TokenKind::Minus, "-"),
                (TokenKind::Number, "1e-4"),
                (TokenKind::Slash, "/"),
                (TokenKind::Number, "2.5E+3"),
                (TokenKind::Star, "*"),
                (TokenKind::Number, "1e10"),
                (TokenKind::Eof, ""),
            ]
        );
    }

    #[test]
    fn distinguishes_let_keyword_from_identifiers() {
        let source = "let letter let_1 _let";
        let out = tokenize(source);
        assert!(!out.has_errors());

        let kinds: Vec<TokenKind> = out.tokens.iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Ident,
                TokenKind::Ident,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn handles_empty_whitespace_and_comments_without_trailing_newline() {
        assert_eq!(
            tokenize("").into_result().unwrap(),
            vec![Token::new(TokenKind::Eof, Span::new(0, 0))]
        );
        assert_eq!(
            tokenize("  \t\r\n // just a comment")
                .into_result()
                .unwrap(),
            vec![Token::new(TokenKind::Eof, Span::new(23, 23))]
        );
    }

    #[test]
    fn collects_multiple_errors_including_utf8_and_bad_exponents() {
        let source = "let a = @;\nlet b = 1e+ + π;";
        let out = tokenize(source);

        assert_eq!(out.errors.len(), 3);
        assert_eq!(out.errors[0].kind, LexErrorKind::UnexpectedChar('@'));
        assert_eq!(out.errors[0].span.slice(source), "@");

        assert_eq!(out.errors[1].kind, LexErrorKind::InvalidNumberExponent);
        assert_eq!(out.errors[1].span.slice(source), "1e+");

        assert_eq!(out.errors[2].kind, LexErrorKind::UnexpectedChar('π'));
        assert_eq!(out.errors[2].span.slice(source), "π");

        let rendered = render_diagnostic(source, "bad.oxy", &out.errors[2].to_diagnostic());
        assert!(rendered.contains("bad.oxy:2:15"));
        assert!(rendered.contains("unexpected character 'π'"));

        // Valid surrounding tokens were still recovered in the same pass.
        assert!(out.tokens.iter().any(|t| t.lexeme(source) == "a"));
        assert!(out.tokens.iter().any(|t| t.lexeme(source) == "b"));
        assert_eq!(out.tokens.last().unwrap().kind, TokenKind::Eof);
    }
}
