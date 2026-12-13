//! Handwritten Pratt parser for `oxy` v0.1 producing a flat arena `Ast`.
//!
//! Notice `parse(tokens)` does not even need the source `&str` — it operates purely on
//! the contiguous `12`-byte `Token` slice and writes compact `Copy` nodes into `Ast`.

use std::fmt;

use crate::diagnostics::{Diagnostic, Span};
use crate::frontend::ast::{Ast, BinaryOp, ExprId, ExprKind, ExprRange, StmtKind, UnaryOp};
use crate::frontend::lexer::{Token, TokenKind};

/// Guard against stack overflow on pathologically nested input (e.g. thousands of `(`).
const MAX_RECURSION_DEPTH: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseErrorKind {
    ExpectedToken {
        expected: &'static str,
        found: TokenKind,
    },
    ExpectedExpr {
        found: TokenKind,
    },
    RecursionLimitExceeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub span: Span,
}

impl ParseError {
    pub fn to_diagnostic(self) -> Diagnostic {
        match self.kind {
            ParseErrorKind::ExpectedToken { expected, found } => Diagnostic::error(
                format!("expected {expected}, found {}", token_description(found)),
                self.span,
            ),
            ParseErrorKind::ExpectedExpr { found } => Diagnostic::error(
                format!("expected expression, found {}", token_description(found)),
                self.span,
            ),
            ParseErrorKind::RecursionLimitExceeded => {
                Diagnostic::error("expression nesting depth exceeds limit", self.span)
            }
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ParseErrorKind::ExpectedToken { expected, found } => write!(
                f,
                "expected {expected}, found {} at bytes {}..{}",
                token_description(found),
                self.span.start,
                self.span.end
            ),
            ParseErrorKind::ExpectedExpr { found } => write!(
                f,
                "expected expression, found {} at bytes {}..{}",
                token_description(found),
                self.span.start,
                self.span.end
            ),
            ParseErrorKind::RecursionLimitExceeded => write!(
                f,
                "expression nesting depth exceeds limit at bytes {}..{}",
                self.span.start, self.span.end
            ),
        }
    }
}

impl std::error::Error for ParseError {}

/// Result of parsing a token stream in a single pass with statement-level error recovery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOutput {
    pub ast: Ast,
    pub errors: Vec<ParseError>,
}

impl ParseOutput {
    #[inline]
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn into_result(self) -> Result<Ast, Vec<ParseError>> {
        if self.errors.is_empty() {
            Ok(self.ast)
        } else {
            Err(self.errors)
        }
    }
}

/// Parses a slice of `Token`s into a flat arena `Ast`, recovering at `;` on syntax errors.
pub fn parse(tokens: &[Token]) -> ParseOutput {
    Parser::new(tokens).parse_program()
}

pub struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    ast: Ast,
    errors: Vec<ParseError>,
    /// Reusable stack for collecting nested call arguments / list elements without
    /// interleaving ranges in `ast.expr_lists` and without per-node heap allocations.
    arg_scratch: Vec<ExprId>,
    depth: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        let n = tokens.len();
        Self {
            tokens,
            pos: 0,
            ast: Ast::with_capacity(n / 8 + 1, n / 2 + 1, n / 4 + 1),
            errors: Vec::new(),
            arg_scratch: Vec::with_capacity(16),
            depth: 0,
        }
    }

    pub fn parse_program(mut self) -> ParseOutput {
        while !self.at(TokenKind::Eof) {
            let before = self.pos;
            if self.parse_stmt().is_err() {
                self.synchronize(before);
            }
        }

        ParseOutput {
            ast: self.ast,
            errors: self.errors,
        }
    }

    fn parse_stmt(&mut self) -> Result<(), ()> {
        if self.at(TokenKind::Let) {
            self.parse_let_stmt()
        } else {
            self.parse_expr_stmt()
        }
    }

    fn parse_let_stmt(&mut self) -> Result<(), ()> {
        let let_tok = self.advance();
        let name_tok = self.expect(TokenKind::Ident, "identifier")?;
        self.expect(TokenKind::Equal, "'='")?;
        let value = self.parse_expr(0)?;
        let semi_tok = self.expect(TokenKind::Semicolon, "';'")?;

        let stmt_span = Span::new(let_tok.span.start, semi_tok.span.end);
        self.ast.push_stmt(
            StmtKind::Let {
                name: name_tok.span,
                value,
            },
            stmt_span,
        );
        Ok(())
    }

    fn parse_expr_stmt(&mut self) -> Result<(), ()> {
        let expr_id = self.parse_expr(0)?;
        let semi_tok = self.expect(TokenKind::Semicolon, "';'")?;

        let start = self.ast.expr(expr_id).span.start;
        let stmt_span = Span::new(start, semi_tok.span.end);
        self.ast.push_stmt(StmtKind::Expr(expr_id), stmt_span);
        Ok(())
    }

    /// Pratt expression parser with minimum binding power `min_bp`.
    fn parse_expr(&mut self, min_bp: u8) -> Result<ExprId, ()> {
        if self.depth >= MAX_RECURSION_DEPTH {
            let tok = self.current();
            self.errors.push(ParseError {
                kind: ParseErrorKind::RecursionLimitExceeded,
                span: tok.span,
            });
            return Err(());
        }

        self.depth += 1;
        let result = self.parse_expr_inner(min_bp);
        self.depth -= 1;
        result
    }

    fn parse_expr_inner(&mut self, min_bp: u8) -> Result<ExprId, ()> {
        let mut lhs = self.parse_prefix()?;

        while let Some((op, l_bp, r_bp)) = infix_binding_power(self.current().kind) {
            if l_bp < min_bp {
                break;
            }
            self.advance();
            let rhs = self.parse_expr(r_bp)?;
            let span = Span::new(self.ast.expr(lhs).span.start, self.ast.expr(rhs).span.end);
            lhs = self.ast.push_expr(ExprKind::Binary { op, lhs, rhs }, span);
        }

        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<ExprId, ()> {
        let tok = self.current();
        match tok.kind {
            TokenKind::Number => {
                self.advance();
                Ok(self.ast.push_expr(ExprKind::Number, tok.span))
            }
            TokenKind::Ident => {
                self.advance();
                if self.at(TokenKind::LParen) {
                    self.parse_call(tok.span)
                } else {
                    Ok(self.ast.push_expr(ExprKind::Ident, tok.span))
                }
            }
            TokenKind::Minus => {
                self.advance();
                let operand = self.parse_expr(PREFIX_BP)?;
                let span = Span::new(tok.span.start, self.ast.expr(operand).span.end);
                Ok(self.ast.push_expr(
                    ExprKind::Unary {
                        op: UnaryOp::Neg,
                        operand,
                    },
                    span,
                ))
            }
            TokenKind::Plus => {
                self.advance();
                let operand = self.parse_expr(PREFIX_BP)?;
                let span = Span::new(tok.span.start, self.ast.expr(operand).span.end);
                Ok(self.ast.push_expr(
                    ExprKind::Unary {
                        op: UnaryOp::Pos,
                        operand,
                    },
                    span,
                ))
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.parse_expr(0)?;
                self.expect(TokenKind::RParen, "')'")?;
                Ok(inner)
            }
            TokenKind::LBracket => self.parse_list(),
            other => {
                self.errors.push(ParseError {
                    kind: ParseErrorKind::ExpectedExpr { found: other },
                    span: tok.span,
                });
                Err(())
            }
        }
    }

    fn parse_call(&mut self, callee: Span) -> Result<ExprId, ()> {
        self.expect(TokenKind::LParen, "'('")?;
        let (args, close_tok) = self.parse_delimited_exprs(TokenKind::RParen, "')'")?;
        let span = Span::new(callee.start, close_tok.span.end);
        Ok(self.ast.push_expr(ExprKind::Call { callee, args }, span))
    }

    fn parse_list(&mut self) -> Result<ExprId, ()> {
        let open_tok = self.expect(TokenKind::LBracket, "'['")?;
        let (items, close_tok) = self.parse_delimited_exprs(TokenKind::RBracket, "']'")?;
        let span = Span::new(open_tok.span.start, close_tok.span.end);
        Ok(self.ast.push_expr(ExprKind::List(items), span))
    }

    /// Parses comma-separated expressions with optional trailing comma until `close_kind`.
    fn parse_delimited_exprs(
        &mut self,
        close_kind: TokenKind,
        close_label: &'static str,
    ) -> Result<(ExprRange, Token), ()> {
        let mark = self.arg_scratch.len();

        while !self.at(close_kind) && !self.at(TokenKind::Eof) {
            match self.parse_expr(0) {
                Ok(expr_id) => self.arg_scratch.push(expr_id),
                Err(()) => {
                    self.arg_scratch.truncate(mark);
                    return Err(());
                }
            }

            if self.at(TokenKind::Comma) {
                self.advance();
                // Allow trailing comma right before closing delimiter.
                if self.at(close_kind) {
                    break;
                }
            } else {
                break;
            }
        }

        let close_tok = match self.expect(close_kind, close_label) {
            Ok(tok) => tok,
            Err(()) => {
                self.arg_scratch.truncate(mark);
                return Err(());
            }
        };

        let start = self.ast.expr_lists.len() as u32;
        self.ast.expr_lists.extend(self.arg_scratch.drain(mark..));
        let len = self.ast.expr_lists.len() as u32 - start;
        Ok((ExprRange::new(start, len), close_tok))
    }

    /// Advances past the next `;` (or stops before the next `let` or `Eof`) so parsing
    /// can continue after a syntax error. Always guarantees forward progress.
    fn synchronize(&mut self, start_pos: usize) {
        if self.pos == start_pos && !self.at(TokenKind::Eof) {
            self.advance();
        }

        while !self.at(TokenKind::Eof) {
            match self.current().kind {
                TokenKind::Semicolon => {
                    self.advance();
                    return;
                }
                TokenKind::Let => return,
                _ => {
                    self.advance();
                }
            }
        }
    }

    #[inline]
    fn current(&self) -> Token {
        self.tokens
            .get(self.pos)
            .copied()
            .unwrap_or_else(|| Token::new(TokenKind::Eof, Span::new(0, 0)))
    }

    #[inline]
    fn at(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }

    #[inline]
    fn advance(&mut self) -> Token {
        let tok = self.current();
        if self.pos < self.tokens.len() && tok.kind != TokenKind::Eof {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: TokenKind, label: &'static str) -> Result<Token, ()> {
        let tok = self.current();
        if tok.kind == expected {
            self.advance();
            Ok(tok)
        } else {
            self.errors.push(ParseError {
                kind: ParseErrorKind::ExpectedToken {
                    expected: label,
                    found: tok.kind,
                },
                span: tok.span,
            });
            Err(())
        }
    }
}

const PREFIX_BP: u8 = 30;

/// Returns `(BinaryOp, left_binding_power, right_binding_power)` for left-associative ops.
#[inline]
const fn infix_binding_power(kind: TokenKind) -> Option<(BinaryOp, u8, u8)> {
    match kind {
        TokenKind::Plus => Some((BinaryOp::Add, 10, 11)),
        TokenKind::Minus => Some((BinaryOp::Sub, 10, 11)),
        TokenKind::Star => Some((BinaryOp::Mul, 20, 21)),
        TokenKind::Slash => Some((BinaryOp::Div, 20, 21)),
        _ => None,
    }
}

const fn token_description(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::Let => "'let'",
        TokenKind::Ident => "identifier",
        TokenKind::Number => "number",
        TokenKind::Plus => "'+'",
        TokenKind::Minus => "'-'",
        TokenKind::Star => "'*'",
        TokenKind::Slash => "'/'",
        TokenKind::Equal => "'='",
        TokenKind::LParen => "'('",
        TokenKind::RParen => "')'",
        TokenKind::LBracket => "'['",
        TokenKind::RBracket => "']'",
        TokenKind::Comma => "','",
        TokenKind::Semicolon => "';'",
        TokenKind::Eof => "end of file",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::render_diagnostic;
    use crate::frontend::lexer::tokenize;

    fn parse_ok(source: &str) -> Ast {
        let lex = tokenize(source);
        assert!(!lex.has_errors(), "lex errors: {:?}", lex.errors);
        let parsed = parse(&lex.tokens);
        assert!(!parsed.has_errors(), "parse errors: {:?}", parsed.errors);
        parsed.ast
    }

    #[test]
    fn parses_v0_1_target_program_to_sexpr_and_tree() {
        let source = "\
let a = tensor([1, 2, 3, 4]);
let b = tensor([5, 6, 7, 8]);
let c = (a + b) * 2;
print(c);";

        let ast = parse_ok(source);
        assert_eq!(
            ast.format_sexpr(source),
            "\
(let a (call tensor (list 1 2 3 4)))
(let b (call tensor (list 5 6 7 8)))
(let c (* (+ a b) 2))
(call print c)"
        );

        let small = "let c = (a + b) * 2;\nprint(c);";
        let small_ast = parse_ok(small);
        let expected_tree = "\
Program
├── Let(\"c\")
│   └── Binary(*)
│       ├── Binary(+)
│       │   ├── Ident(\"a\")
│       │   └── Ident(\"b\")
│       └── Number(\"2\")
└── ExprStmt
    └── Call(\"print\")
        └── Ident(\"c\")";
        assert_eq!(small_ast.format_tree(small), expected_tree);
    }

    #[test]
    fn enforces_operator_precedence_associativity_and_unary_ops() {
        let cases = [
            ("a + b * c;", "(+ a (* b c))"),
            ("(a + b) * c;", "(* (+ a b) c)"),
            ("a - b - c;", "(- (- a b) c)"),
            ("a / b * c;", "(* (/ a b) c)"),
            ("-a * b;", "(* (- a) b)"),
            ("+a + -b;", "(+ (+ a) (- b))"),
            ("--a;", "(- (- a))"),
            ("-(a + b);", "(- (+ a b))"),
        ];

        for (src, expected) in cases {
            let ast = parse_ok(src);
            assert_eq!(ast.format_sexpr(src), expected, "source: {src}");
        }
    }

    #[test]
    fn supports_trailing_commas_empty_lists_and_nested_calls() {
        let source = "let x = f(g([1, 2,]), [], h());";
        let ast = parse_ok(source);
        assert_eq!(
            ast.format_sexpr(source),
            "(let x (call f (call g (list 1 2)) (list) (call h)))"
        );
    }

    #[test]
    fn recovers_at_semicolons_to_report_multiple_syntax_errors() {
        let source = "\
let a = 1 + ;
let ok = 2 * 3;
let b = ;
print(ok);";

        let lex = tokenize(source);
        assert!(!lex.has_errors());
        let out = parse(&lex.tokens);

        assert_eq!(out.errors.len(), 2, "errors: {:?}", out.errors);
        assert_eq!(
            out.ast.format_sexpr(source),
            "(let ok (* 2 3))\n(call print ok)"
        );

        let rendered = render_diagnostic(source, "bad.oxy", &out.errors[0].to_diagnostic());
        assert!(rendered.contains("bad.oxy:1:13"));
        assert!(rendered.contains("expected expression, found ';'"));
    }

    #[test]
    fn rejects_missing_semicolon_and_pathological_nesting_without_panicking() {
        let missing_semi = "let a = 1";
        let lex = tokenize(missing_semi);
        let out = parse(&lex.tokens);
        assert_eq!(out.errors.len(), 1);
        assert_eq!(
            out.errors[0].kind,
            ParseErrorKind::ExpectedToken {
                expected: "';'",
                found: TokenKind::Eof,
            }
        );

        // Deeply nested parentheses must return an error, never stack overflow.
        let deep = format!("{}1{};", "(".repeat(300), ")".repeat(300));
        let deep_lex = tokenize(&deep);
        let deep_out = parse(&deep_lex.tokens);
        assert!(
            deep_out
                .errors
                .iter()
                .any(|e| e.kind == ParseErrorKind::RecursionLimitExceeded)
        );
    }
}
