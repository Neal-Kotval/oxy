//! Flat, data-oriented arena AST with human-readable S-expression and box-drawing tree views.
//!
//! Internally (Way B), every `Expr` and `Stmt` is a compact `Copy` value stored contiguously
//! in `Vec` arenas and linked by `u32` IDs — zero `Box<Expr>` pointer chasing and zero
//! per-node heap allocations (even for call argument lists and list literals, which share a
//! contiguous `expr_lists` pool).
//!
//! Externally (Way A), `Ast::format_sexpr` and `Ast::format_tree` render clean human views
//! on top of the flat storage.

use std::fmt::Write as _;

use crate::diagnostics::Span;

/// Index into `Ast::exprs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprId(pub u32);

/// Index into `Ast::stmts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StmtId(pub u32);

/// Contiguous slice `[start .. start + len)` into `Ast::expr_lists`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExprRange {
    pub start: u32,
    pub len: u32,
}

impl ExprRange {
    pub const EMPTY: Self = Self { start: 0, len: 0 };

    #[inline]
    pub const fn new(start: u32, len: u32) -> Self {
        Self { start, len }
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UnaryOp {
    Neg,
    Pos,
}

impl UnaryOp {
    pub const fn symbol(self) -> &'static str {
        match self {
            UnaryOp::Neg => "-",
            UnaryOp::Pos => "+",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl BinaryOp {
    pub const fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExprKind {
    /// Numeric literal — text recovered via `expr.span.slice(source)`.
    Number,
    /// Identifier — text recovered via `expr.span.slice(source)`.
    Ident,
    Unary {
        op: UnaryOp,
        operand: ExprId,
    },
    Binary {
        op: BinaryOp,
        lhs: ExprId,
        rhs: ExprId,
    },
    Call {
        callee: Span,
        args: ExprRange,
    },
    List(ExprRange),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StmtKind {
    Let { name: Span, value: ExprId },
    Expr(ExprId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

/// Flat arena owning all AST nodes for a parsed `oxy` program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ast {
    pub stmts: Vec<Stmt>,
    pub exprs: Vec<Expr>,
    pub expr_lists: Vec<ExprId>,
}

impl Ast {
    pub fn with_capacity(stmt_cap: usize, expr_cap: usize, list_cap: usize) -> Self {
        Self {
            stmts: Vec::with_capacity(stmt_cap),
            exprs: Vec::with_capacity(expr_cap),
            expr_lists: Vec::with_capacity(list_cap),
        }
    }

    #[inline]
    pub fn push_expr(&mut self, kind: ExprKind, span: Span) -> ExprId {
        let id = ExprId(self.exprs.len() as u32);
        self.exprs.push(Expr { kind, span });
        id
    }

    #[inline]
    pub fn push_stmt(&mut self, kind: StmtKind, span: Span) -> StmtId {
        let id = StmtId(self.stmts.len() as u32);
        self.stmts.push(Stmt { kind, span });
        id
    }

    #[inline]
    pub fn expr(&self, id: ExprId) -> Expr {
        self.exprs[id.0 as usize]
    }

    #[inline]
    pub fn stmt(&self, id: StmtId) -> Stmt {
        self.stmts[id.0 as usize]
    }

    #[inline]
    pub fn expr_list(&self, range: ExprRange) -> &[ExprId] {
        let start = range.start as usize;
        let end = start + range.len as usize;
        &self.expr_lists[start..end]
    }

    /// Formats the entire program as compact S-expressions (one statement per line).
    pub fn format_sexpr(&self, source: &str) -> String {
        let mut out = String::new();
        for (idx, stmt) in self.stmts.iter().enumerate() {
            if idx > 0 {
                out.push('\n');
            }
            self.write_stmt_sexpr(*stmt, source, &mut out);
        }
        out
    }

    /// Formats a single expression as a compact S-expression (useful for unit tests).
    pub fn format_expr_sexpr(&self, id: ExprId, source: &str) -> String {
        let mut out = String::new();
        self.write_expr_sexpr(id, source, &mut out);
        out
    }

    fn write_stmt_sexpr(&self, stmt: Stmt, source: &str, out: &mut String) {
        match stmt.kind {
            StmtKind::Let { name, value } => {
                let _ = write!(out, "(let {} ", name.slice(source));
                self.write_expr_sexpr(value, source, out);
                out.push(')');
            }
            StmtKind::Expr(expr_id) => {
                self.write_expr_sexpr(expr_id, source, out);
            }
        }
    }

    fn write_expr_sexpr(&self, id: ExprId, source: &str, out: &mut String) {
        let expr = self.expr(id);
        match expr.kind {
            ExprKind::Number | ExprKind::Ident => {
                out.push_str(expr.span.slice(source));
            }
            ExprKind::Unary { op, operand } => {
                let _ = write!(out, "({} ", op.symbol());
                self.write_expr_sexpr(operand, source, out);
                out.push(')');
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let _ = write!(out, "({} ", op.symbol());
                self.write_expr_sexpr(lhs, source, out);
                out.push(' ');
                self.write_expr_sexpr(rhs, source, out);
                out.push(')');
            }
            ExprKind::Call { callee, args } => {
                let _ = write!(out, "(call {}", callee.slice(source));
                for &arg in self.expr_list(args) {
                    out.push(' ');
                    self.write_expr_sexpr(arg, source, out);
                }
                out.push(')');
            }
            ExprKind::List(items) => {
                out.push_str("(list");
                for &item in self.expr_list(items) {
                    out.push(' ');
                    self.write_expr_sexpr(item, source, out);
                }
                out.push(')');
            }
        }
    }

    /// Formats the program as a human-readable box-drawing tree (`--dump-ast`).
    pub fn format_tree(&self, source: &str) -> String {
        let mut out = String::from("Program");
        let count = self.stmts.len();
        for (idx, stmt) in self.stmts.iter().enumerate() {
            let is_last = idx + 1 == count;
            self.write_stmt_tree(*stmt, source, "", is_last, &mut out);
        }
        out
    }

    fn write_stmt_tree(
        &self,
        stmt: Stmt,
        source: &str,
        prefix: &str,
        is_last: bool,
        out: &mut String,
    ) {
        let branch = if is_last { "└── " } else { "├── " };
        let child_prefix = if is_last {
            format!("{prefix}    ")
        } else {
            format!("{prefix}│   ")
        };

        match stmt.kind {
            StmtKind::Let { name, value } => {
                let _ = write!(out, "\n{prefix}{branch}Let(\"{}\")", name.slice(source));
                self.write_expr_tree(value, source, &child_prefix, true, out);
            }
            StmtKind::Expr(expr_id) => {
                let _ = write!(out, "\n{prefix}{branch}ExprStmt");
                self.write_expr_tree(expr_id, source, &child_prefix, true, out);
            }
        }
    }

    fn write_expr_tree(
        &self,
        id: ExprId,
        source: &str,
        prefix: &str,
        is_last: bool,
        out: &mut String,
    ) {
        let branch = if is_last { "└── " } else { "├── " };
        let child_prefix = if is_last {
            format!("{prefix}    ")
        } else {
            format!("{prefix}│   ")
        };

        let expr = self.expr(id);
        match expr.kind {
            ExprKind::Number => {
                let _ = write!(
                    out,
                    "\n{prefix}{branch}Number(\"{}\")",
                    expr.span.slice(source)
                );
            }
            ExprKind::Ident => {
                let _ = write!(
                    out,
                    "\n{prefix}{branch}Ident(\"{}\")",
                    expr.span.slice(source)
                );
            }
            ExprKind::Unary { op, operand } => {
                let _ = write!(out, "\n{prefix}{branch}Unary({})", op.symbol());
                self.write_expr_tree(operand, source, &child_prefix, true, out);
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let _ = write!(out, "\n{prefix}{branch}Binary({})", op.symbol());
                self.write_expr_tree(lhs, source, &child_prefix, false, out);
                self.write_expr_tree(rhs, source, &child_prefix, true, out);
            }
            ExprKind::Call { callee, args } => {
                let _ = write!(out, "\n{prefix}{branch}Call(\"{}\")", callee.slice(source));
                let list = self.expr_list(args);
                for (idx, &arg) in list.iter().enumerate() {
                    self.write_expr_tree(arg, source, &child_prefix, idx + 1 == list.len(), out);
                }
            }
            ExprKind::List(items) => {
                let _ = write!(out, "\n{prefix}{branch}List");
                let list = self.expr_list(items);
                for (idx, &item) in list.iter().enumerate() {
                    self.write_expr_tree(item, source, &child_prefix, idx + 1 == list.len(), out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ast_nodes_are_compact_and_copy() {
        assert_eq!(std::mem::size_of::<ExprId>(), 4);
        assert_eq!(std::mem::size_of::<StmtId>(), 4);
        assert_eq!(std::mem::size_of::<ExprRange>(), 8);
        assert_eq!(std::mem::size_of::<Expr>(), 28);
        assert_eq!(std::mem::size_of::<Stmt>(), 24);
    }
}
