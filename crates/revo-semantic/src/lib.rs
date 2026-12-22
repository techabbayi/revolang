//! Name resolution, scope management, and static type checking for REVOLANG v0.1.

use revo_ast::{
    AssignTarget, BinOp, Block, Expr, ExprKind, MutationOp, Program, Stmt, TypeExpr, UnaryOp,
};
use revo_diagnostics::{DiagnosticPhase, RevoDiagnostic};
use revo_source::Span;
use revo_types::Type;
use std::collections::HashMap;

const MAX_CHECK_DEPTH: usize = 128;

/// Metadata for a declared symbol in a lexical scope.
#[derive(Debug, Clone)]
pub struct Symbol {
    /// Symbol name.
    pub name: String,
    /// Inferred or declared static type.
    pub ty: Type,
    /// `true` for `remember`, `false` for `define`.
    pub mutable: bool,
    /// Declaration span.
    pub span: Span,
}

/// Output of semantic analysis.
#[derive(Debug, Clone)]
pub struct SemanticOutput {
    /// All semantic errors and warnings collected.
    pub diagnostics: Vec<RevoDiagnostic>,
}

impl SemanticOutput {
    /// Returns `true` if no hard errors were emitted.
    pub fn is_ok(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| d.severity == revo_diagnostics::Severity::Error)
    }
}

/// Validate a parsed REVOLANG program.
pub fn analyze(program: &Program) -> SemanticOutput {
    let mut checker = Checker::new();
    checker.register_builtins();
    // Forward-declare top-level functions and classes so mutual recursion and forward refs resolve cleanly.
    for stmt in &program.statements {
        let actual = match stmt {
            Stmt::Export { decl, .. } => decl.as_ref(),
            other => other,
        };
        if let Stmt::ClassDecl { name, span, .. } = actual {
            let sym = Symbol {
                name: name.name.clone(),
                ty: Type::Any,
                mutable: false,
                span: *span,
            };
            checker.classes.insert(name.name.clone());
            checker.scopes[0].entry(name.name.clone()).or_insert(sym);
        }
        if let Stmt::FuncDecl {
            name,
            params,
            return_type,
            span,
            ..
        } = actual
        {
            let param_types: Vec<Type> = params
                .iter()
                .map(|p| {
                    p.ty.as_ref()
                        .map(|t| checker.resolve_type(t))
                        .unwrap_or(Type::Any)
                })
                .collect();
            let ret = return_type
                .as_ref()
                .map(|t| checker.resolve_type(t))
                .unwrap_or(Type::Any);
            let sym = Symbol {
                name: name.name.clone(),
                ty: Type::Function {
                    params: param_types,
                    ret: Box::new(ret),
                },
                mutable: false,
                span: *span,
            };
            if checker.scopes[0].contains_key(&name.name) {
                checker.error(
                    "E2001",
                    format!("duplicate declaration of `{}` in this scope", name.name),
                    name.span,
                );
            } else {
                checker.scopes[0].insert(name.name.clone(), sym);
            }
        }
    }

    for stmt in &program.statements {
        checker.check_stmt(stmt, true);
    }

    SemanticOutput {
        diagnostics: checker.diagnostics,
    }
}

struct Checker {
    scopes: Vec<HashMap<String, Symbol>>,
    classes: std::collections::HashSet<String>,
    class_depth: usize,
    diagnostics: Vec<RevoDiagnostic>,
    loop_depth: usize,
    fn_return_stack: Vec<Option<Type>>,
    depth: usize,
}

impl Checker {
    fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            classes: std::collections::HashSet::new(),
            class_depth: 0,
            diagnostics: Vec::new(),
            loop_depth: 0,
            fn_return_stack: Vec::new(),
            depth: 0,
        }
    }

    fn register_builtins(&mut self) {
        for &name in revo_stdlib::STDLIB_FUNCTIONS {
            self.scopes[0].insert(
                name.to_string(),
                Symbol {
                    name: name.to_string(),
                    ty: Type::Any,
                    mutable: false,
                    span: Span::default(),
                },
            );
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    fn define_symbol(&mut self, sym: Symbol) {
        let scope = self
            .scopes
            .last_mut()
            .expect("at least global scope exists");
        if scope.contains_key(&sym.name) {
            self.error(
                "E2001",
                format!("`{}` is already declared in this scope", sym.name),
                sym.span,
            );
            return;
        }
        scope.insert(sym.name.clone(), sym);
    }

    fn lookup(&self, name: &str) -> Option<&Symbol> {
        for scope in self.scopes.iter().rev() {
            if let Some(sym) = scope.get(name) {
                return Some(sym);
            }
        }
        None
    }

    fn error(&mut self, code: &str, message: impl Into<String>, span: Span) {
        self.diagnostics.push(RevoDiagnostic::error(
            code,
            DiagnosticPhase::Semantic,
            message,
            span,
        ));
    }

    fn resolve_type(&mut self, te: &TypeExpr) -> Type {
        let base = match te.name.as_str() {
            "Integer" => Type::Integer,
            "Number" => Type::Number,
            "Text" => Type::Text,
            "Character" => Type::Char,
            "Boolean" => Type::Boolean,
            "Null" => Type::Null,
            "Any" => Type::Any,
            "Error" => Type::Error,
            "List" => {
                let inner = te
                    .args
                    .first()
                    .map(|a| self.resolve_type(a))
                    .unwrap_or(Type::Any);
                Type::List(Box::new(inner))
            }
            "Map" => {
                let k = te
                    .args
                    .first()
                    .map(|a| self.resolve_type(a))
                    .unwrap_or(Type::Any);
                let v = te
                    .args
                    .get(1)
                    .map(|a| self.resolve_type(a))
                    .unwrap_or(Type::Any);
                Type::Map(Box::new(k), Box::new(v))
            }
            other => {
                self.error("E2002", format!("unknown type `{other}`"), te.span);
                Type::Unknown
            }
        };
        if te.nullable {
            Type::Nullable(Box::new(base))
        } else {
            base
        }
    }

    fn check_block(&mut self, block: &Block) {
        if self.depth >= MAX_CHECK_DEPTH {
            self.error(
                "E2099",
                "maximum nesting depth exceeded during semantic analysis",
                block.span,
            );
            return;
        }
        self.depth += 1;
        self.push_scope();
        for stmt in &block.statements {
            self.check_stmt(stmt, false);
        }
        self.pop_scope();
        self.depth -= 1;
    }

    fn check_stmt(&mut self, stmt: &Stmt, is_top_level: bool) {
        match stmt {
            Stmt::VarDecl {
                name, ty, value, ..
            } => {
                let inferred = self.check_expr(value);
                let final_ty = if let Some(ann) = ty {
                    let expected = self.resolve_type(ann);
                    if !inferred.is_assignable_to(&expected) {
                        self.error(
                            "E2003",
                            format!(
                                "type mismatch for `{}`: expected `{expected}`, found `{inferred}`",
                                name.name
                            ),
                            value.span,
                        );
                    }
                    expected
                } else {
                    inferred
                };
                self.define_symbol(Symbol {
                    name: name.name.clone(),
                    ty: final_ty,
                    mutable: true,
                    span: name.span,
                });
            }
            Stmt::ConstDecl {
                name, ty, value, ..
            } => {
                let inferred = self.check_expr(value);
                let final_ty = if let Some(ann) = ty {
                    let expected = self.resolve_type(ann);
                    if !inferred.is_assignable_to(&expected) {
                        self.error(
                            "E2003",
                            format!(
                                "type mismatch for constant `{}`: expected `{expected}`, found `{inferred}`",
                                name.name
                            ),
                            value.span,
                        );
                    }
                    expected
                } else {
                    inferred
                };
                self.define_symbol(Symbol {
                    name: name.name.clone(),
                    ty: final_ty,
                    mutable: false,
                    span: name.span,
                });
            }
            Stmt::Update {
                target, op, value, ..
            } => {
                let rhs_ty = self.check_expr(value);
                match target {
                    AssignTarget::Ident(ident) => {
                        let Some(sym) = self.lookup(&ident.name).cloned() else {
                            self.error(
                                "E2004",
                                format!("cannot update undeclared variable `{}`", ident.name),
                                ident.span,
                            );
                            return;
                        };
                        if !sym.mutable {
                            self.error(
                                "E2005",
                                format!("cannot mutate constant `{}`", ident.name),
                                ident.span,
                            );
                            return;
                        }
                        if let Some(mop) = op {
                            let valid = match mop {
                                MutationOp::Add => {
                                    (sym.ty.is_numeric() && rhs_ty == sym.ty)
                                        || (sym.ty == Type::Text && rhs_ty == Type::Text)
                                        || sym.ty == Type::Any
                                        || rhs_ty == Type::Any
                                        || sym.ty == Type::Unknown
                                        || rhs_ty == Type::Unknown
                                }
                                MutationOp::Sub | MutationOp::Mul | MutationOp::Div => {
                                    (sym.ty.is_numeric() && rhs_ty == sym.ty)
                                        || sym.ty == Type::Any
                                        || rhs_ty == Type::Any
                                        || sym.ty == Type::Unknown
                                        || rhs_ty == Type::Unknown
                                }
                            };
                            if !valid {
                                self.error(
                                    "E2006",
                                    format!(
                                        "invalid mutation operator `{mop:?}` between `{}` and `{rhs_ty}`",
                                        sym.ty
                                    ),
                                    value.span,
                                );
                            }
                        } else if !rhs_ty.is_assignable_to(&sym.ty) {
                            self.error(
                                "E2003",
                                format!(
                                    "cannot assign value of type `{rhs_ty}` to `{}` of type `{}`",
                                    ident.name, sym.ty
                                ),
                                value.span,
                            );
                        }
                    }
                    AssignTarget::Index { target, index, .. } => {
                        self.check_expr(target);
                        self.check_expr(index);
                    }
                    AssignTarget::Member { target, .. } => {
                        self.check_expr(target);
                    }
                }
            }
            Stmt::Show { value, .. } => {
                self.check_expr(value);
            }
            Stmt::Ask { target, prompt, .. } => {
                let p_ty = self.check_expr(prompt);
                if !p_ty.is_assignable_to(&Type::Text) && p_ty != Type::Any {
                    self.error(
                        "E2003",
                        format!("`ask` prompt must be `Text`, found `{p_ty}`"),
                        prompt.span,
                    );
                }
                if self.lookup(&target.name).is_none() {
                    self.define_symbol(Symbol {
                        name: target.name.clone(),
                        ty: Type::Text,
                        mutable: true,
                        span: target.span,
                    });
                }
            }
            Stmt::If {
                branches,
                else_body,
                ..
            } => {
                for br in branches {
                    let c_ty = self.check_expr(&br.condition);
                    if !matches!(c_ty, Type::Boolean | Type::Any | Type::Unknown) {
                        self.error(
                            "E2007",
                            format!("`if` condition must be `Boolean`, found `{c_ty}`"),
                            br.condition.span,
                        );
                    }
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
                let _ = self.check_expr(value);
                for arm in arms {
                    let _ = self.check_expr(&arm.pattern);
                    self.check_block(&arm.body);
                }
                if let Some(eb) = else_body {
                    self.check_block(eb);
                }
            }
            Stmt::RepeatTimes { count, body, .. } => {
                let c_ty = self.check_expr(count);
                if !matches!(c_ty, Type::Integer | Type::Any | Type::Unknown) {
                    self.error(
                        "E2008",
                        format!("`repeat ... times` count must be `Integer`, found `{c_ty}`"),
                        count.span,
                    );
                }
                self.loop_depth += 1;
                self.check_block(body);
                self.loop_depth -= 1;
            }
            Stmt::RepeatEach {
                item,
                iterable,
                body,
                ..
            } => {
                let iter_ty = self.check_expr(iterable);
                let elem_ty = match iter_ty {
                    Type::List(t) => *t,
                    Type::Text => Type::Char,
                    Type::Any | Type::Unknown => Type::Any,
                    other => {
                        self.error(
                            "E2009",
                            format!("cannot iterate over value of type `{other}`"),
                            iterable.span,
                        );
                        Type::Unknown
                    }
                };
                self.push_scope();
                self.define_symbol(Symbol {
                    name: item.name.clone(),
                    ty: elem_ty,
                    mutable: false,
                    span: item.span,
                });
                self.loop_depth += 1;
                for s in &body.statements {
                    self.check_stmt(s, false);
                }
                self.loop_depth -= 1;
                self.pop_scope();
            }
            Stmt::RepeatRange {
                var,
                start,
                end,
                step,
                body,
                ..
            } => {
                let st = self.check_expr(start);
                let en = self.check_expr(end);
                if !matches!(st, Type::Integer | Type::Any | Type::Unknown) {
                    self.error(
                        "E2008",
                        format!("range start must be `Integer`, found `{st}`"),
                        start.span,
                    );
                }
                if !matches!(en, Type::Integer | Type::Any | Type::Unknown) {
                    self.error(
                        "E2008",
                        format!("range end must be `Integer`, found `{en}`"),
                        end.span,
                    );
                }
                if let Some(sp) = step {
                    let spty = self.check_expr(sp);
                    if !matches!(spty, Type::Integer | Type::Any | Type::Unknown) {
                        self.error(
                            "E2008",
                            format!("range step must be `Integer`, found `{spty}`"),
                            sp.span,
                        );
                    }
                }
                self.push_scope();
                if let Some(v) = var {
                    self.define_symbol(Symbol {
                        name: v.name.clone(),
                        ty: Type::Integer,
                        mutable: false,
                        span: v.span,
                    });
                }
                self.loop_depth += 1;
                for s in &body.statements {
                    self.check_stmt(s, false);
                }
                self.loop_depth -= 1;
                self.pop_scope();
            }
            Stmt::While {
                condition, body, ..
            } => {
                let c_ty = self.check_expr(condition);
                if !matches!(c_ty, Type::Boolean | Type::Any | Type::Unknown) {
                    self.error(
                        "E2007",
                        format!("`while` condition must be `Boolean`, found `{c_ty}`"),
                        condition.span,
                    );
                }
                self.loop_depth += 1;
                self.check_block(body);
                self.loop_depth -= 1;
            }
            Stmt::FuncDecl {
                name,
                params,
                return_type,
                body,
                span,
            } => {
                let mut param_types = Vec::with_capacity(params.len());
                let mut param_symbols = Vec::with_capacity(params.len());
                for p in params {
                    let pty =
                        p.ty.as_ref()
                            .map(|t| self.resolve_type(t))
                            .unwrap_or(Type::Any);
                    if let Some(def) = &p.default {
                        let dty = self.check_expr(def);
                        if !dty.is_assignable_to(&pty) {
                            self.error(
                                "E2003",
                                format!(
                                    "default value for parameter `{}` has type `{dty}`, expected `{pty}`",
                                    p.name.name
                                ),
                                def.span,
                            );
                        }
                    }
                    param_types.push(pty.clone());
                    param_symbols.push(Symbol {
                        name: p.name.name.clone(),
                        ty: pty,
                        mutable: true,
                        span: p.name.span,
                    });
                }
                let ret_ty = return_type.as_ref().map(|t| self.resolve_type(t));
                if !is_top_level {
                    self.define_symbol(Symbol {
                        name: name.name.clone(),
                        ty: Type::Function {
                            params: param_types,
                            ret: Box::new(ret_ty.clone().unwrap_or(Type::Any)),
                        },
                        mutable: false,
                        span: *span,
                    });
                }
                self.push_scope();
                for sym in param_symbols {
                    self.define_symbol(sym);
                }
                self.fn_return_stack.push(ret_ty);
                let prev_loop = self.loop_depth;
                self.loop_depth = 0;
                for s in &body.statements {
                    self.check_stmt(s, false);
                }
                self.loop_depth = prev_loop;
                self.fn_return_stack.pop();
                self.pop_scope();
            }
            Stmt::Try {
                try_body,
                catch_clause,
                finally_body,
                ..
            } => {
                self.check_block(try_body);
                if let Some(cc) = catch_clause {
                    self.push_scope();
                    self.define_symbol(Symbol {
                        name: cc.error_name.name.clone(),
                        ty: Type::Error,
                        mutable: false,
                        span: cc.error_name.span,
                    });
                    for s in &cc.body.statements {
                        self.check_stmt(s, false);
                    }
                    self.pop_scope();
                }
                if let Some(fb) = finally_body {
                    self.check_block(fb);
                }
            }
            Stmt::Throw { value, .. } => {
                self.check_expr(value);
            }
            Stmt::Return { value, span } => {
                let Some(expected_opt) = self.fn_return_stack.last().cloned() else {
                    self.error("E2010", "`return` is only allowed inside a function", *span);
                    return;
                };
                match (value, expected_opt) {
                    (Some(expr), Some(expected)) => {
                        let actual = self.check_expr(expr);
                        if !actual.is_assignable_to(&expected) {
                            self.error(
                                "E2003",
                                format!(
                                    "return type mismatch: expected `{expected}`, found `{actual}`"
                                ),
                                expr.span,
                            );
                        }
                    }
                    (Some(expr), None) => {
                        self.check_expr(expr);
                    }
                    (None, Some(expected)) if expected != Type::Null && expected != Type::Any => {
                        self.error(
                            "E2003",
                            format!("function must return a value of type `{expected}`"),
                            *span,
                        );
                    }
                    (None, _) => {}
                }
            }
            Stmt::Break { span } => {
                if self.loop_depth == 0 {
                    self.error("E2011", "`break` is only allowed inside a loop", *span);
                }
            }
            Stmt::Continue { span } => {
                if self.loop_depth == 0 {
                    self.error("E2012", "`continue` is only allowed inside a loop", *span);
                }
            }
            Stmt::Import { .. } => {}
            Stmt::Export { decl, .. } => {
                self.check_stmt(decl, is_top_level);
            }
            Stmt::ClassDecl {
                name,
                parent,
                fields,
                constructor,
                methods,
                ..
            } => {
                self.classes.insert(name.name.clone());
                if let Some(p) = parent {
                    if !self.classes.contains(&p.name) {
                        self.error(
                            "E2020",
                            format!("superclass `{}` is not declared", p.name),
                            p.span,
                        );
                    }
                }
                for f in fields {
                    self.check_expr(&f.default);
                }
                self.class_depth += 1;
                if let Some(ctor) = constructor {
                    self.push_scope();
                    for p in &ctor.params {
                        let pty =
                            p.ty.as_ref()
                                .map(|t| self.resolve_type(t))
                                .unwrap_or(Type::Any);
                        self.define_symbol(Symbol {
                            name: p.name.name.clone(),
                            ty: pty,
                            mutable: true,
                            span: p.name.span,
                        });
                    }
                    self.fn_return_stack.push(None);
                    for s in &ctor.body.statements {
                        self.check_stmt(s, false);
                    }
                    self.fn_return_stack.pop();
                    self.pop_scope();
                }
                for m in methods {
                    self.push_scope();
                    for p in &m.params {
                        let pty =
                            p.ty.as_ref()
                                .map(|t| self.resolve_type(t))
                                .unwrap_or(Type::Any);
                        self.define_symbol(Symbol {
                            name: p.name.name.clone(),
                            ty: pty,
                            mutable: true,
                            span: p.name.span,
                        });
                    }
                    let ret = m.return_type.as_ref().map(|t| self.resolve_type(t));
                    self.fn_return_stack.push(ret);
                    for s in &m.body.statements {
                        self.check_stmt(s, false);
                    }
                    self.fn_return_stack.pop();
                    self.pop_scope();
                }
                self.class_depth -= 1;
            }
            Stmt::Expr { expr, .. } => {
                self.check_expr(expr);
            }
        }
    }

    fn check_expr(&mut self, expr: &Expr) -> Type {
        match &expr.kind {
            ExprKind::Int(_) => Type::Integer,
            ExprKind::Number(_) => Type::Number,
            ExprKind::Text(_) => Type::Text,
            ExprKind::Char(_) => Type::Char,
            ExprKind::Bool(_) => Type::Boolean,
            ExprKind::Null => Type::Null,
            ExprKind::Ident(name) => match self.lookup(name) {
                Some(sym) => sym.ty.clone(),
                None => {
                    self.error(
                        "E2004",
                        format!("undeclared identifier `{name}`"),
                        expr.span,
                    );
                    Type::Unknown
                }
            },
            ExprKind::List(items) => {
                let mut elem_ty = Type::Any;
                for (i, item) in items.iter().enumerate() {
                    let t = self.check_expr(item);
                    if i == 0 {
                        elem_ty = t;
                    } else if elem_ty != t {
                        elem_ty = Type::Any;
                    }
                }
                Type::List(Box::new(elem_ty))
            }
            ExprKind::Map(entries) => {
                for (k, v) in entries {
                    self.check_expr(k);
                    self.check_expr(v);
                }
                Type::Map(Box::new(Type::Any), Box::new(Type::Any))
            }
            ExprKind::Group(inner) => self.check_expr(inner),
            ExprKind::Await(inner) => self.check_expr(inner),
            ExprKind::Unary { op, operand } => {
                let t = self.check_expr(operand);
                match op {
                    UnaryOp::Neg => {
                        if t.is_numeric() || matches!(t, Type::Any | Type::Unknown) {
                            t
                        } else {
                            self.error(
                                "E2013",
                                format!("cannot negate value of type `{t}`"),
                                operand.span,
                            );
                            Type::Unknown
                        }
                    }
                    UnaryOp::Not => {
                        if matches!(t, Type::Boolean | Type::Any | Type::Unknown) {
                            Type::Boolean
                        } else {
                            self.error(
                                "E2014",
                                format!("`not` requires `Boolean`, found `{t}`"),
                                operand.span,
                            );
                            Type::Unknown
                        }
                    }
                }
            }
            ExprKind::Binary { op, left, right } => {
                let lt = self.check_expr(left);
                let rt = self.check_expr(right);
                if matches!(lt, Type::Unknown) || matches!(rt, Type::Unknown) {
                    return Type::Unknown;
                }
                if matches!(lt, Type::Any) || matches!(rt, Type::Any) {
                    return match op {
                        BinOp::Eq
                        | BinOp::NotEq
                        | BinOp::Lt
                        | BinOp::LtEq
                        | BinOp::Gt
                        | BinOp::GtEq
                        | BinOp::And
                        | BinOp::Or => Type::Boolean,
                        _ => Type::Any,
                    };
                }
                match op {
                    BinOp::Add => {
                        if lt == Type::Integer && rt == Type::Integer {
                            Type::Integer
                        } else if lt == Type::Number && rt == Type::Number {
                            Type::Number
                        } else if lt == Type::Text && rt == Type::Text {
                            Type::Text
                        } else {
                            self.error(
                                "E2015",
                                format!(
                                    "cannot apply `plus` to `{lt}` and `{rt}` (no silent type conversions)"
                                ),
                                expr.span,
                            );
                            Type::Unknown
                        }
                    }
                    BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem => {
                        if lt == Type::Integer && rt == Type::Integer {
                            Type::Integer
                        } else if lt == Type::Number && rt == Type::Number {
                            Type::Number
                        } else {
                            self.error(
                                "E2015",
                                format!("cannot apply arithmetic operator to `{lt}` and `{rt}`"),
                                expr.span,
                            );
                            Type::Unknown
                        }
                    }
                    BinOp::Eq | BinOp::NotEq => Type::Boolean,
                    BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => {
                        let ok = lt == rt
                            && matches!(lt, Type::Integer | Type::Number | Type::Text | Type::Char);
                        if !ok {
                            self.error(
                                "E2016",
                                format!("cannot compare `{lt}` and `{rt}` for ordering"),
                                expr.span,
                            );
                            Type::Unknown
                        } else {
                            Type::Boolean
                        }
                    }
                    BinOp::And | BinOp::Or => {
                        if lt == Type::Boolean && rt == Type::Boolean {
                            Type::Boolean
                        } else {
                            self.error(
                                "E2017",
                                format!(
                                    "logical operator requires `Boolean`, found `{lt}` and `{rt}`"
                                ),
                                expr.span,
                            );
                            Type::Unknown
                        }
                    }
                }
            }
            ExprKind::Call { callee, args } => {
                let c_ty = self.check_expr(callee);
                for arg in args {
                    self.check_expr(&arg.value);
                }
                match c_ty {
                    Type::Function { ret, .. } => *ret,
                    Type::Any | Type::Unknown => Type::Any,
                    other => {
                        self.error(
                            "E2018",
                            format!("value of type `{other}` is not callable"),
                            callee.span,
                        );
                        Type::Unknown
                    }
                }
            }
            ExprKind::Index { target, index } => {
                let t = self.check_expr(target);
                self.check_expr(index);
                match t {
                    Type::List(elem) => *elem,
                    Type::Map(_, val) => *val,
                    Type::Text => Type::Char,
                    Type::Any | Type::Unknown => Type::Any,
                    other => {
                        self.error(
                            "E2019",
                            format!("cannot index into value of type `{other}`"),
                            target.span,
                        );
                        Type::Unknown
                    }
                }
            }
            ExprKind::Member { target, .. } => {
                self.check_expr(target);
                Type::Any
            }
            ExprKind::New { class_name, args } => {
                if !self.classes.contains(&class_name.name) {
                    self.error(
                        "E2021",
                        format!("unknown class `{}` in `new` expression", class_name.name),
                        class_name.span,
                    );
                }
                for a in args {
                    self.check_expr(&a.value);
                }
                Type::Any
            }
            ExprKind::This => {
                if self.class_depth == 0 {
                    self.error(
                        "E2022",
                        "`this` can only be used inside a class constructor or method",
                        expr.span,
                    );
                }
                Type::Any
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_silent_int_plus_text() {
        let parsed = revo_parser::parse(r#"remember x as 1 plus "2""#);
        assert!(parsed.diagnostics.is_empty());
        let sem = analyze(&parsed.program);
        assert!(!sem.is_ok());
        assert!(sem.diagnostics.iter().any(|d| d.code == "E2015"));
    }

    #[test]
    fn rejects_mutating_constant() {
        let parsed = revo_parser::parse("define MAX as 5\nupdate MAX to 6");
        let sem = analyze(&parsed.program);
        assert!(!sem.is_ok());
        assert!(sem.diagnostics.iter().any(|d| d.code == "E2005"));
    }

    #[test]
    fn rejects_break_outside_loop() {
        let parsed = revo_parser::parse("break");
        let sem = analyze(&parsed.program);
        assert!(!sem.is_ok());
        assert!(sem.diagnostics.iter().any(|d| d.code == "E2011"));
    }
}
