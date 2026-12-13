//! Source spans and handwritten `rustc`-style diagnostic rendering.
//!
//! Note (ADR-0001): `Diagnostic` is intentionally decoupled from `render_diagnostic`
//! so the renderer can be swapped for a richer multi-span crate (e.g. `ariadne` or
//! `miette`) post-v0.1 without changing any compiler data structures.

use std::fmt;

/// Half-open UTF-8 byte offset range `[start, end)` within a source string.
///
/// Uses `u32` offsets (8 bytes total) to keep tokens, AST nodes, and IR nodes compact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    #[inline]
    pub const fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    #[inline]
    pub const fn len(self) -> u32 {
        self.end.saturating_sub(self.start)
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }

    #[inline]
    pub fn slice(self, source: &str) -> &str {
        &source[self.start as usize..self.end as usize]
    }
}

/// 1-based line and character column in a source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineCol {
    pub line: usize,
    pub col: usize,
}

/// Severity level for compiler diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => f.write_str("error"),
        }
    }
}

/// Structured compiler diagnostic decoupled from how it is rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub label: Option<String>,
}

impl Diagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            span,
            label: None,
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Computes the 1-based `(line, col)` and byte bounds of the line containing `byte_offset`.
pub fn line_info(source: &str, byte_offset: usize) -> (LineCol, usize, usize) {
    let offset = clamp_to_char_boundary(source, byte_offset.min(source.len()));
    let prefix = &source[..offset];

    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map_or(0, |idx| idx + 1);
    let col = source[line_start..offset].chars().count() + 1;

    let line_end = source[line_start..]
        .find('\n')
        .map_or(source.len(), |rel| line_start + rel);
    let line_end = if line_end > line_start && source.as_bytes()[line_end - 1] == b'\r' {
        line_end - 1
    } else {
        line_end
    };

    (LineCol { line, col }, line_start, line_end)
}

/// Renders a diagnostic in `rustc`-style with line numbers and a `^^^` caret underline.
pub fn render_diagnostic(source: &str, filename: &str, diag: &Diagnostic) -> String {
    let start = clamp_to_char_boundary(source, (diag.span.start as usize).min(source.len()));
    let end = clamp_to_char_boundary(source, (diag.span.end as usize).min(source.len())).max(start);

    let (loc, line_start, line_end) = line_info(source, start);
    let line_text = &source[line_start..line_end];

    let line_num_str = loc.line.to_string();
    let gutter_width = line_num_str.len();
    let gutter_pad = " ".repeat(gutter_width);

    let highlight_end = end.min(line_end);
    let caret_padding = " ".repeat(loc.col.saturating_sub(1));
    let caret_count = source[start..highlight_end].chars().count().max(1);
    let carets = "^".repeat(caret_count);

    let mut out = String::new();
    out.push_str(&format!("{}: {}\n", diag.severity, diag.message));
    out.push_str(&format!(
        "{gutter_pad}--> {filename}:{}:{}\n",
        loc.line, loc.col
    ));
    out.push_str(&format!("{gutter_pad} |\n"));
    out.push_str(&format!("{line_num_str} | {line_text}\n"));
    out.push_str(&format!("{gutter_pad} | {caret_padding}{carets}"));
    if let Some(label) = &diag.label {
        out.push(' ');
        out.push_str(label);
    }
    out
}

fn clamp_to_char_boundary(source: &str, mut index: usize) -> usize {
    while index > 0 && !source.is_char_boundary(index) {
        index -= 1;
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_is_compact_and_copy() {
        assert_eq!(std::mem::size_of::<Span>(), 8);
        let span = Span::new(4, 9);
        let copy = span;
        assert_eq!(span, copy);
        assert_eq!(span.len(), 5);
        assert!(!span.is_empty());
        assert_eq!(span.slice("let alpha = 1;"), "alpha");
    }

    #[test]
    fn renders_single_char_rustc_style_snippet() {
        let source = "let a = 1;\nlet c = (a + b) * @;\n";
        let at_pos = source.find('@').unwrap() as u32;
        let diag = Diagnostic::error("unexpected character '@'", Span::new(at_pos, at_pos + 1));

        let rendered = render_diagnostic(source, "examples/add.oxy", &diag);
        let expected = "\
error: unexpected character '@'
 --> examples/add.oxy:2:19
  |
2 | let c = (a + b) * @;
  |                   ^";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn renders_multi_char_span_with_label_and_utf8_prefix() {
        let source = "// π\nlet x = 1e+;";
        let start = source.find("1e+").unwrap() as u32;
        let diag = Diagnostic::error(
            "invalid exponent in number literal",
            Span::new(start, start + 3),
        )
        .with_label("expected digits after exponent");

        let rendered = render_diagnostic(source, "test.oxy", &diag);
        let expected = "\
error: invalid exponent in number literal
 --> test.oxy:2:9
  |
2 | let x = 1e+;
  |         ^^^ expected digits after exponent";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn renders_eof_and_crlf_cleanly() {
        let source = "let a = 1;\r\nlet b = 2;";
        let eof = source.len() as u32;
        let diag = Diagnostic::error("unexpected end of input", Span::new(eof, eof));

        let rendered = render_diagnostic(source, "win.oxy", &diag);
        let expected = "\
error: unexpected end of input
 --> win.oxy:2:11
  |
2 | let b = 2;
  |           ^";
        assert_eq!(rendered, expected);
    }
}
