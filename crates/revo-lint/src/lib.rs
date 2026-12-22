//! Static linter for REVOLANG (`.revo`) ASTs producing actionable warnings.

use revo_ast::{AssignTarget, Block, Expr, ExprKind, Program, Stmt};
use revo_diagnostics::{DiagnosticPhase, RevoDiagnostic};
use revo_source::Span;
use std::collections::{BTreeMap, BTreeSet};

/// Run all lint rules on a parsed `Program`.
pub fn lint_program(program: &Program) -> Vec<RevoDiagnostic> {
    let mut linter = Linter {
        diagnostics: Vec::new(),
        declared: BTreeMap::new(),
        used: BTreeSet::new(),
    };
    linter.check_stmts(&program.statements);

    // Emit unused variable warnings (skip names prefixed with `_`).
    for (name, span) in &linter.declared {
        if !name.starts_with('_') && !linter.used.contains(name) {
            linter.diagnostics.push(
                RevoDiagnostic::warning(
                    "W1001",
                    DiagnosticPhase::Semantic,
                    format!("unused variable or constant `{name}`"),
                    *span,
                )
                .with_help(format!(
                    "Prefix with `_` (i.e. `_{name}`) if intentionally unused."
                )),
            );
        }
    }

    linter.diagnostics
}

struct Linter {
    diagnostics: Vec<RevoDiagnostic>,
    declared: BTreeMap<String, Span>,
    used: BTreeSet<String>,
}

impl Linter {
    fn check_block(&mut self, block: &Block) {
        if block.statements.is_empty() {
            self.diagnostics.push(RevoDiagnostic::warning(
                "W1002",
                DiagnosticPhase::Semantic,
                "empty block `{ }`",
                block.span,
            ));
            return;
        }
        self.check_stmts(&block.statements);
    }

    fn check_stmts(&mut self, stmts: &[Stmt]) {
        let mut terminated = false;
        for stmt in stmts {
            if terminated {
                let sp = stmt_span(stmt);
                self.diagnostics.push(
                    RevoDiagnostic::warning(
                        "W1004",
                        DiagnosticPhase::Semantic,
                        "unreachable statement after `return`, `break`, or `continue`",
                        sp,
                    )
                    .with_help("Remove this unreachable statement."),
                );
                break;
            }
            match stmt {
                Stmt::VarDecl { name, value, .. } => {
                    self.visit_expr(value);
                    self.declared.entry(name.name.clone()).or_insert(name.span);
                }
                Stmt::ConstDecl { name, value, .. } => {
                    self.visit_expr(value);
                    self.declared.entry(name.name.clone()).or_insert(name.span);
                }
                Stmt::Update { target, value, .. } => {
                    match target {
                        AssignTarget::Ident(id) => {
                            self.used.insert(id.name.clone());
                        }
                        AssignTarget::Index { target, index, .. } => {
                            self.visit_expr(target);
                            self.visit_expr(index);
                        }
                        AssignTarget::Member { target, .. } => {
                            self.visit_expr(target);
                        }
                    }
                    self.visit_expr(value);
                }
                Stmt::Show { value, .. } | Stmt::Throw { value, .. } => self.visit_expr(value),
                Stmt::Ask { prompt, .. } => self.visit_expr(prompt),
                Stmt::If {
                    branches,
                    else_body,
                    ..
                } => {
                    for br in branches {
                        self.visit_expr(&br.condition);
                        self.check_block(&br.body);
                    }
                    if let Some(eb) = else_body {
                        self.check_block(eb);
                    }
                }
                Stmt::Match {
                    value,
                    arms,
                    else_body,
                    ..
                } => {
                    self.visit_expr(value);
                    for arm in arms {
                        self.visit_expr(&arm.pattern);
                        self.check_block(&arm.body);
                    }
                    if let Some(eb) = else_body {
                        self.check_block(eb);
                    }
                }
                Stmt::RepeatTimes { count, body, .. } => {
                    self.visit_expr(count);
                    self.check_block(body);
                }
                Stmt::RepeatEach { iterable, body, .. } => {
                    self.visit_expr(iterable);
                    self.check_block(body);
                }
                Stmt::RepeatRange {
                    start,
                    end,
                    step,
                    body,
                    ..
                } => {
                    self.visit_expr(start);
                    self.visit_expr(end);
                    if let Some(sp) = step {
                        self.visit_expr(sp);
                    }
                    self.check_block(body);
                }
                Stmt::While {
                    condition, body, ..
                } => {
                    self.visit_expr(condition);
                    self.check_block(body);
                }
                Stmt::FuncDecl { params, body, .. } => {
                    for p in params {
                        if let Some(def) = &p.default {
                            self.visit_expr(def);
                        }
                    }
                    self.check_block(body);
                }
                Stmt::Try {
                    try_body,
                    catch_clause,
                    finally_body,
                    ..
                } => {
                    self.check_block(try_body);
                    if let Some(cc) = catch_clause {
                        self.check_block(&cc.body);
                    }
                    if let Some(fb) = finally_body {
                        self.check_block(fb);
                    }
                }
                Stmt::Return { value, .. } => {
                    if let Some(e) = value {
                        self.visit_expr(e);
                    }
                    terminated = true;
                }
                Stmt::Break { .. } | Stmt::Continue { .. } => {
                    terminated = true;
                }
                Stmt::Import { .. } => {}
                Stmt::Export { decl, .. } => self.check_stmts(std::slice::from_ref(decl.as_ref())),
                Stmt::ClassDecl {
                    fields,
                    constructor,
                    methods,
                    ..
                } => {
                    for f in fields {
                        self.visit_expr(&f.default);
                    }
                    if let Some(c) = constructor {
                        self.check_block(&c.body);
                    }
                    for m in methods {
                        self.check_block(&m.body);
                    }
                }
                Stmt::Expr { expr, .. } => self.visit_expr(expr),
            }
        }
    }

    fn visit_expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Ident(name) => {
                self.used.insert(name.clone());
            }
            ExprKind::List(items) => {
                for item in items {
                    self.visit_expr(item);
                }
            }
            ExprKind::Map(entries) => {
                for (k, v) in entries {
                    self.visit_expr(k);
                    self.visit_expr(v);
                }
            }
            ExprKind::Group(inner) => self.visit_expr(inner),
            ExprKind::Await(inner) => self.visit_expr(inner),
            ExprKind::Unary { operand, .. } => self.visit_expr(operand),
            ExprKind::Binary { left, right, .. } => {
                self.visit_expr(left);
                self.visit_expr(right);
            }
            ExprKind::Call { callee, args } => {
                self.visit_expr(callee);
                for a in args {
                    self.visit_expr(&a.value);
                }
            }
            ExprKind::Index { target, index } => {
                self.visit_expr(target);
                self.visit_expr(index);
            }
            ExprKind::Member { target, .. } => self.visit_expr(target),
            ExprKind::New { args, .. } => {
                for a in args {
                    self.visit_expr(&a.value);
                }
            }
            ExprKind::This
            | ExprKind::Int(_)
            | ExprKind::Number(_)
            | ExprKind::Text(_)
            | ExprKind::Char(_)
            | ExprKind::Bool(_)
            | ExprKind::Null => {}
        }
    }
}

fn stmt_span(stmt: &Stmt) -> Span {
    match stmt {
        Stmt::VarDecl { span, .. }
        | Stmt::ConstDecl { span, .. }
        | Stmt::Update { span, .. }
        | Stmt::Show { span, .. }
        | Stmt::Ask { span, .. }
        | Stmt::If { span, .. }
        | Stmt::Match { span, .. }
        | Stmt::RepeatTimes { span, .. }
        | Stmt::RepeatEach { span, .. }
        | Stmt::RepeatRange { span, .. }
        | Stmt::While { span, .. }
        | Stmt::FuncDecl { span, .. }
        | Stmt::Try { span, .. }
        | Stmt::Throw { span, .. }
        | Stmt::Return { span, .. }
        | Stmt::Break { span }
        | Stmt::Continue { span }
        | Stmt::Import { span, .. }
        | Stmt::Export { span, .. }
        | Stmt::ClassDecl { span, .. }
        | Stmt::Expr { span, .. } => *span,
    }
}
