//! REVOIR — Typed Intermediate Representation, verifier, and optimization passes for REVOLANG.

use revo_ast::{AssignTarget, BinOp, Block, Expr, ExprKind, MutationOp, Program, Stmt, UnaryOp};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Static scalar types supported in REVOIR v0.1 (targeted by native Cranelift codegen).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IrType {
    /// 64-bit signed integer.
    I64,
    /// 64-bit IEEE 754 floating-point number.
    F64,
    /// Boolean (lowered as 1-bit/8-bit truth value).
    Bool,
    /// Static UTF-8 string literal handle (index into `IrModule::strings`).
    Text,
    /// Heap-allocated dynamic list of 64-bit integer values.
    List,
    /// Heap-allocated string-keyed map storing 64-bit integer values.
    Map,
    /// Unit / void.
    Void,
}

/// Binary IR operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IrBinOp {
    /// Addition (`+`).
    Add,
    /// Subtraction (`-`).
    Sub,
    /// Multiplication (`*`).
    Mul,
    /// Signed division (`/`).
    Div,
    /// Signed remainder (`%`).
    Rem,
    /// Equality (`==`).
    Eq,
    /// Inequality (`!=`).
    NotEq,
    /// Less than (`<`).
    Lt,
    /// Less than or equal (`<=`).
    LtEq,
    /// Greater than (`>`).
    Gt,
    /// Greater than or equal (`>=`).
    GtEq,
    /// Logical AND (`&&`).
    And,
    /// Logical OR (`||`).
    Or,
}

/// Structured IR expressions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IrExpr {
    /// Integer constant.
    ConstI64(i64),
    /// Floating-point number constant.
    ConstF64(f64),
    /// Boolean constant.
    ConstBool(bool),
    /// Interned string constant index into `IrModule::strings`.
    ConstText(usize),
    /// Local variable load.
    Var(String),
    /// Unary integer negation.
    Neg(Box<IrExpr>),
    /// Logical NOT.
    Not(Box<IrExpr>),
    /// Binary operation.
    Binary {
        /// Operator.
        op: IrBinOp,
        /// Left operand.
        left: Box<IrExpr>,
        /// Right operand.
        right: Box<IrExpr>,
    },
    /// Function call returning `i64`.
    Call {
        /// Target function name.
        callee: String,
        /// Arguments.
        args: Vec<IrExpr>,
    },
    /// Heap-allocated list literal.
    List(Vec<IrExpr>),
    /// Heap-allocated map literal `(key_expr, value_expr)`.
    Map(Vec<(IrExpr, IrExpr)>),
    /// Bounds-checked list index access `target[index]`.
    Index {
        /// List expression.
        target: Box<IrExpr>,
        /// Index expression.
        index: Box<IrExpr>,
    },
    /// Map lookup by string key `target[key]`.
    MapGet {
        /// Map expression.
        target: Box<IrExpr>,
        /// Key expression (string pointer).
        key: Box<IrExpr>,
    },
}

/// Structured IR statements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IrStmt {
    /// Declare or assign a local variable.
    Assign {
        /// Variable name.
        name: String,
        /// Value expression.
        value: IrExpr,
    },
    /// Conditional branch.
    If {
        /// Condition expression.
        cond: IrExpr,
        /// True branch statements.
        then_body: Vec<IrStmt>,
        /// False branch statements.
        else_body: Vec<IrStmt>,
    },
    /// While loop with optional post-iteration step (executed on `continue` as well).
    While {
        /// Loop condition expression.
        cond: IrExpr,
        /// Loop body statements.
        body: Vec<IrStmt>,
        /// Optional step statements executed at end of iteration and on `continue`.
        step: Vec<IrStmt>,
    },
    /// Print an integer, boolean, or interned text constant followed by newline.
    Show {
        /// Value expression.
        value: IrExpr,
        /// Print kind hint.
        kind: IrType,
    },
    /// Protected block with optional `catch` and `finally`.
    Try {
        /// Protected statements.
        try_body: Vec<IrStmt>,
        /// Optional catch variable name receiving the error text pointer.
        catch_var: Option<String>,
        /// Optional catch handler statements.
        catch_body: Vec<IrStmt>,
        /// Optional finally statements.
        finally_body: Vec<IrStmt>,
    },
    /// Raise an error with the given text expression.
    Throw(IrExpr),
    /// Return a value from the current function.
    Return(Option<IrExpr>),
    /// Discard expression result (for side-effecting calls).
    Expr(IrExpr),
    /// Exit innermost loop.
    Break,
    /// Skip to next iteration of innermost loop.
    Continue,
}

/// A lowered REVOIR function.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrFunction {
    /// Function name (`main` for entry point).
    pub name: String,
    /// Parameter names (all `i64` in v0.1 native subset).
    pub params: Vec<String>,
    /// Return type.
    pub ret_type: IrType,
    /// Function body statements.
    pub body: Vec<IrStmt>,
}

/// A complete REVOIR module ready for verification, optimization, and native codegen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrModule {
    /// Interned UTF-8 string literal table.
    pub strings: Vec<String>,
    /// Lowered functions (always contains `main`).
    pub functions: Vec<IrFunction>,
}

/// Errors returned when lowering or verifying REVOIR.
#[derive(Debug, Clone, Error)]
pub enum IrError {
    /// Language feature is supported by the interpreter/VM but not yet in the v0.1 native IR subset.
    #[error("feature not yet supported by native compiler IR v0.1: {0}")]
    UnsupportedFeature(String),
    /// IR verification error.
    #[error("REVOIR verification failed: {0}")]
    VerificationFailed(String),
}

/// Lower a validated AST `Program` into `REVOIR`.
pub fn lower_program(program: &Program) -> Result<IrModule, IrError> {
    let mut lowerer = Lowerer {
        strings: Vec::new(),
        functions: Vec::new(),
    };
    let mut main_body = Vec::new();
    let mut var_types = BTreeMap::new();

    for stmt in &program.statements {
        if let Stmt::FuncDecl {
            name, params, body, ..
        } = stmt
        {
            let pnames: Vec<String> = params.iter().map(|p| p.name.name.clone()).collect();
            let mut fn_vars = BTreeMap::new();
            for p in &pnames {
                fn_vars.insert(p.clone(), IrType::I64);
            }
            let ir_body = lowerer.lower_block(body, &mut fn_vars)?;
            lowerer.functions.push(IrFunction {
                name: name.name.clone(),
                params: pnames,
                ret_type: IrType::I64,
                body: ir_body,
            });
        } else {
            let mut lowered = lowerer.lower_stmt(stmt, &mut var_types)?;
            main_body.append(&mut lowered);
        }
    }

    main_body.push(IrStmt::Return(Some(IrExpr::ConstI64(0))));
    lowerer.functions.push(IrFunction {
        name: "main".to_string(),
        params: Vec::new(),
        ret_type: IrType::I64,
        body: main_body,
    });

    Ok(IrModule {
        strings: lowerer.strings,
        functions: lowerer.functions,
    })
}

/// Verify structural validity of a `REVOIR` module.
pub fn verify_module(module: &IrModule) -> Result<(), IrError> {
    let mut fn_arities = BTreeMap::new();
    for f in &module.functions {
        if fn_arities.insert(f.name.clone(), f.params.len()).is_some() {
            return Err(IrError::VerificationFailed(format!(
                "duplicate function `{}`",
                f.name
            )));
        }
    }
    if !fn_arities.contains_key("main") {
        return Err(IrError::VerificationFailed(
            "module missing `main` function".to_string(),
        ));
    }
    for f in &module.functions {
        verify_stmts(&f.body, &fn_arities, module.strings.len())?;
    }
    Ok(())
}

fn verify_stmts(
    stmts: &[IrStmt],
    arities: &BTreeMap<String, usize>,
    str_len: usize,
) -> Result<(), IrError> {
    for stmt in stmts {
        match stmt {
            IrStmt::Assign { value, .. } => verify_expr(value, arities, str_len)?,
            IrStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                verify_expr(cond, arities, str_len)?;
                verify_stmts(then_body, arities, str_len)?;
                verify_stmts(else_body, arities, str_len)?;
            }
            IrStmt::While { cond, body, step } => {
                verify_expr(cond, arities, str_len)?;
                verify_stmts(body, arities, str_len)?;
                verify_stmts(step, arities, str_len)?;
            }
            IrStmt::Show { value, .. } => verify_expr(value, arities, str_len)?,
            IrStmt::Try {
                try_body,
                catch_body,
                finally_body,
                ..
            } => {
                verify_stmts(try_body, arities, str_len)?;
                verify_stmts(catch_body, arities, str_len)?;
                verify_stmts(finally_body, arities, str_len)?;
            }
            IrStmt::Throw(e) => verify_expr(e, arities, str_len)?,
            IrStmt::Return(Some(e)) | IrStmt::Expr(e) => verify_expr(e, arities, str_len)?,
            IrStmt::Return(None) | IrStmt::Break | IrStmt::Continue => {}
        }
    }
    Ok(())
}

fn verify_expr(
    expr: &IrExpr,
    arities: &BTreeMap<String, usize>,
    str_len: usize,
) -> Result<(), IrError> {
    match expr {
        IrExpr::ConstI64(_) | IrExpr::ConstF64(_) | IrExpr::ConstBool(_) | IrExpr::Var(_) => Ok(()),
        IrExpr::ConstText(idx) => {
            if *idx >= str_len {
                Err(IrError::VerificationFailed(format!(
                    "string literal index {idx} out of bounds ({str_len})"
                )))
            } else {
                Ok(())
            }
        }
        IrExpr::Neg(e) | IrExpr::Not(e) => verify_expr(e, arities, str_len),
        IrExpr::Binary { left, right, .. } => {
            verify_expr(left, arities, str_len)?;
            verify_expr(right, arities, str_len)
        }
        IrExpr::Call { callee, args } => {
            let Some(&expected) = arities.get(callee) else {
                return Err(IrError::VerificationFailed(format!(
                    "call to undefined function `{callee}`"
                )));
            };
            if args.len() != expected {
                return Err(IrError::VerificationFailed(format!(
                    "function `{callee}` expects {expected} arg(s), got {}",
                    args.len()
                )));
            }
            for a in args {
                verify_expr(a, arities, str_len)?;
            }
            Ok(())
        }
        IrExpr::List(items) => {
            for item in items {
                verify_expr(item, arities, str_len)?;
            }
            Ok(())
        }
        IrExpr::Map(entries) => {
            for (k, v) in entries {
                verify_expr(k, arities, str_len)?;
                verify_expr(v, arities, str_len)?;
            }
            Ok(())
        }
        IrExpr::Index { target, index } => {
            verify_expr(target, arities, str_len)?;
            verify_expr(index, arities, str_len)
        }
        IrExpr::MapGet { target, key } => {
            verify_expr(target, arities, str_len)?;
            verify_expr(key, arities, str_len)
        }
    }
}

/// Optimize a `REVOIR` module (constant folding, algebraic simplification, dead-code elimination).
pub fn optimize_module(module: &mut IrModule) -> OptimizationStats {
    let mut stats = OptimizationStats::default();
    for f in &mut module.functions {
        f.body = opt_stmts(std::mem::take(&mut f.body), &mut stats);
    }
    stats
}

/// Counters reporting optimizations performed by `optimize_module`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptimizationStats {
    /// Number of constant expressions folded at compile time.
    pub folded_constants: usize,
    /// Number of unreachable statements removed after `return`/`break`/`continue`.
    pub dead_stmts_removed: usize,
}

fn opt_stmts(stmts: Vec<IrStmt>, stats: &mut OptimizationStats) -> Vec<IrStmt> {
    let mut out = Vec::with_capacity(stmts.len());
    let mut terminated = false;
    for stmt in stmts {
        if terminated {
            stats.dead_stmts_removed += 1;
            continue;
        }
        match stmt {
            IrStmt::Assign { name, value } => out.push(IrStmt::Assign {
                name,
                value: opt_expr(value, stats),
            }),
            IrStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let c = opt_expr(cond, stats);
                match c {
                    IrExpr::ConstBool(true) => {
                        stats.folded_constants += 1;
                        let mut tb = opt_stmts(then_body, stats);
                        if tb.iter().any(|s| {
                            matches!(s, IrStmt::Return(_) | IrStmt::Break | IrStmt::Continue)
                        }) {
                            // Keep conservative termination detection simple.
                        }
                        out.append(&mut tb);
                    }
                    IrExpr::ConstBool(false) => {
                        stats.folded_constants += 1;
                        let mut eb = opt_stmts(else_body, stats);
                        out.append(&mut eb);
                    }
                    other => out.push(IrStmt::If {
                        cond: other,
                        then_body: opt_stmts(then_body, stats),
                        else_body: opt_stmts(else_body, stats),
                    }),
                }
            }
            IrStmt::While { cond, body, step } => {
                let c = opt_expr(cond, stats);
                if c == IrExpr::ConstBool(false) {
                    stats.dead_stmts_removed += body.len() + step.len();
                } else {
                    out.push(IrStmt::While {
                        cond: c,
                        body: opt_stmts(body, stats),
                        step: opt_stmts(step, stats),
                    });
                }
            }
            IrStmt::Show { value, kind } => out.push(IrStmt::Show {
                value: opt_expr(value, stats),
                kind,
            }),
            IrStmt::Try {
                try_body,
                catch_var,
                catch_body,
                finally_body,
            } => {
                out.push(IrStmt::Try {
                    try_body: opt_stmts(try_body, stats),
                    catch_var,
                    catch_body: opt_stmts(catch_body, stats),
                    finally_body: opt_stmts(finally_body, stats),
                });
            }
            IrStmt::Throw(e) => {
                out.push(IrStmt::Throw(opt_expr(e, stats)));
                terminated = true;
            }
            IrStmt::Return(val) => {
                out.push(IrStmt::Return(val.map(|v| opt_expr(v, stats))));
                terminated = true;
            }
            IrStmt::Expr(e) => out.push(IrStmt::Expr(opt_expr(e, stats))),
            IrStmt::Break => {
                out.push(IrStmt::Break);
                terminated = true;
            }
            IrStmt::Continue => {
                out.push(IrStmt::Continue);
                terminated = true;
            }
        }
    }
    out
}

fn opt_expr(expr: IrExpr, stats: &mut OptimizationStats) -> IrExpr {
    match expr {
        IrExpr::Neg(inner) => match opt_expr(*inner, stats) {
            IrExpr::ConstI64(n) => match n.checked_neg() {
                Some(v) => {
                    stats.folded_constants += 1;
                    IrExpr::ConstI64(v)
                }
                None => IrExpr::Neg(Box::new(IrExpr::ConstI64(n))),
            },
            other => IrExpr::Neg(Box::new(other)),
        },
        IrExpr::Not(inner) => match opt_expr(*inner, stats) {
            IrExpr::ConstBool(b) => {
                stats.folded_constants += 1;
                IrExpr::ConstBool(!b)
            }
            other => IrExpr::Not(Box::new(other)),
        },
        IrExpr::Binary { op, left, right } => {
            let l = opt_expr(*left, stats);
            let r = opt_expr(*right, stats);
            match (op, &l, &r) {
                (IrBinOp::Add, IrExpr::ConstI64(a), IrExpr::ConstI64(b)) => {
                    if let Some(v) = a.checked_add(*b) {
                        stats.folded_constants += 1;
                        return IrExpr::ConstI64(v);
                    }
                }
                (IrBinOp::Add, IrExpr::ConstF64(a), IrExpr::ConstF64(b)) => {
                    stats.folded_constants += 1;
                    return IrExpr::ConstF64(a + b);
                }
                (IrBinOp::Sub, IrExpr::ConstF64(a), IrExpr::ConstF64(b)) => {
                    stats.folded_constants += 1;
                    return IrExpr::ConstF64(a - b);
                }
                (IrBinOp::Mul, IrExpr::ConstF64(a), IrExpr::ConstF64(b)) => {
                    stats.folded_constants += 1;
                    return IrExpr::ConstF64(a * b);
                }
                (IrBinOp::Sub, IrExpr::ConstI64(a), IrExpr::ConstI64(b)) => {
                    if let Some(v) = a.checked_sub(*b) {
                        stats.folded_constants += 1;
                        return IrExpr::ConstI64(v);
                    }
                }
                (IrBinOp::Mul, IrExpr::ConstI64(a), IrExpr::ConstI64(b)) => {
                    if let Some(v) = a.checked_mul(*b) {
                        stats.folded_constants += 1;
                        return IrExpr::ConstI64(v);
                    }
                }
                // Algebraic identities
                (IrBinOp::Add, _, IrExpr::ConstI64(0)) | (IrBinOp::Sub, _, IrExpr::ConstI64(0)) => {
                    stats.folded_constants += 1;
                    return l;
                }
                (IrBinOp::Add, IrExpr::ConstI64(0), _) => {
                    stats.folded_constants += 1;
                    return r;
                }
                (IrBinOp::Mul, _, IrExpr::ConstI64(1)) => {
                    stats.folded_constants += 1;
                    return l;
                }
                (IrBinOp::Mul, IrExpr::ConstI64(1), _) => {
                    stats.folded_constants += 1;
                    return r;
                }
                (IrBinOp::Eq, IrExpr::ConstI64(a), IrExpr::ConstI64(b)) => {
                    stats.folded_constants += 1;
                    return IrExpr::ConstBool(a == b);
                }
                (IrBinOp::Lt, IrExpr::ConstI64(a), IrExpr::ConstI64(b)) => {
                    stats.folded_constants += 1;
                    return IrExpr::ConstBool(a < b);
                }
                (IrBinOp::Gt, IrExpr::ConstI64(a), IrExpr::ConstI64(b)) => {
                    stats.folded_constants += 1;
                    return IrExpr::ConstBool(a > b);
                }
                _ => {}
            }
            IrExpr::Binary {
                op,
                left: Box::new(l),
                right: Box::new(r),
            }
        }
        IrExpr::Call { callee, args } => IrExpr::Call {
            callee,
            args: args.into_iter().map(|a| opt_expr(a, stats)).collect(),
        },
        IrExpr::List(items) => {
            IrExpr::List(items.into_iter().map(|a| opt_expr(a, stats)).collect())
        }
        IrExpr::Map(entries) => IrExpr::Map(
            entries
                .into_iter()
                .map(|(k, v)| (opt_expr(k, stats), opt_expr(v, stats)))
                .collect(),
        ),
        IrExpr::Index { target, index } => IrExpr::Index {
            target: Box::new(opt_expr(*target, stats)),
            index: Box::new(opt_expr(*index, stats)),
        },
        IrExpr::MapGet { target, key } => IrExpr::MapGet {
            target: Box::new(opt_expr(*target, stats)),
            key: Box::new(opt_expr(*key, stats)),
        },
        other => other,
    }
}

/// Collect all local variable names assigned in a statement slice (for Cranelift `Variable` declarations).
pub fn collect_locals(stmts: &[IrStmt], out: &mut BTreeSet<String>) {
    for stmt in stmts {
        match stmt {
            IrStmt::Assign { name, .. } => {
                out.insert(name.clone());
            }
            IrStmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_locals(then_body, out);
                collect_locals(else_body, out);
            }
            IrStmt::While { body, step, .. } => {
                collect_locals(body, out);
                collect_locals(step, out);
            }
            IrStmt::Try {
                try_body,
                catch_var,
                catch_body,
                finally_body,
            } => {
                collect_locals(try_body, out);
                if let Some(v) = catch_var {
                    out.insert(v.clone());
                }
                collect_locals(catch_body, out);
                collect_locals(finally_body, out);
            }
            _ => {}
        }
    }
}

struct Lowerer {
    strings: Vec<String>,
    functions: Vec<IrFunction>,
}

impl Lowerer {
    fn intern(&mut self, s: &str) -> usize {
        if let Some(pos) = self.strings.iter().position(|e| e == s) {
            return pos;
        }
        let idx = self.strings.len();
        self.strings.push(s.to_string());
        idx
    }

    fn lower_block(
        &mut self,
        block: &Block,
        vars: &mut BTreeMap<String, IrType>,
    ) -> Result<Vec<IrStmt>, IrError> {
        let mut out = Vec::new();
        for s in &block.statements {
            out.append(&mut self.lower_stmt(s, vars)?);
        }
        Ok(out)
    }

    fn lower_stmt(
        &mut self,
        stmt: &Stmt,
        vars: &mut BTreeMap<String, IrType>,
    ) -> Result<Vec<IrStmt>, IrError> {
        match stmt {
            Stmt::VarDecl { name, value, .. } | Stmt::ConstDecl { name, value, .. } => {
                let (e, ty) = self.lower_expr(value, vars)?;
                vars.insert(name.name.clone(), ty);
                Ok(vec![IrStmt::Assign {
                    name: name.name.clone(),
                    value: e,
                }])
            }
            Stmt::Update {
                target, op, value, ..
            } => {
                let AssignTarget::Ident(ident) = target else {
                    return Err(IrError::UnsupportedFeature(
                        "indexed/member assignment".to_string(),
                    ));
                };
                let (rhs, _) = self.lower_expr(value, vars)?;
                let expr = if let Some(mop) = op {
                    let bop = match mop {
                        MutationOp::Add => IrBinOp::Add,
                        MutationOp::Sub => IrBinOp::Sub,
                        MutationOp::Mul => IrBinOp::Mul,
                        MutationOp::Div => IrBinOp::Div,
                    };
                    IrExpr::Binary {
                        op: bop,
                        left: Box::new(IrExpr::Var(ident.name.clone())),
                        right: Box::new(rhs),
                    }
                } else {
                    rhs
                };
                Ok(vec![IrStmt::Assign {
                    name: ident.name.clone(),
                    value: expr,
                }])
            }
            Stmt::Show { value, .. } => {
                let (e, ty) = self.lower_expr(value, vars)?;
                Ok(vec![IrStmt::Show { value: e, kind: ty }])
            }
            Stmt::If {
                branches,
                else_body,
                ..
            } => {
                let mut current_else = if let Some(eb) = else_body {
                    self.lower_block(eb, vars)?
                } else {
                    Vec::new()
                };
                for br in branches.iter().rev() {
                    let (cond, _) = self.lower_expr(&br.condition, vars)?;
                    let then_body = self.lower_block(&br.body, vars)?;
                    current_else = vec![IrStmt::If {
                        cond,
                        then_body,
                        else_body: current_else,
                    }];
                }
                Ok(current_else)
            }
            Stmt::Match {
                value,
                arms,
                else_body,
                span,
            } => {
                let subj_name = format!("__ir_match_{}", span.start);
                let (subj_expr, subj_ty) = self.lower_expr(value, vars)?;
                vars.insert(subj_name.clone(), subj_ty);
                let mut current_else = if let Some(eb) = else_body {
                    self.lower_block(eb, vars)?
                } else {
                    Vec::new()
                };
                for arm in arms.iter().rev() {
                    let (pat_expr, _) = self.lower_expr(&arm.pattern, vars)?;
                    let then_body = self.lower_block(&arm.body, vars)?;
                    current_else = vec![IrStmt::If {
                        cond: IrExpr::Binary {
                            op: IrBinOp::Eq,
                            left: Box::new(IrExpr::Var(subj_name.clone())),
                            right: Box::new(pat_expr),
                        },
                        then_body,
                        else_body: current_else,
                    }];
                }
                let mut out = vec![IrStmt::Assign {
                    name: subj_name,
                    value: subj_expr,
                }];
                out.append(&mut current_else);
                Ok(out)
            }
            Stmt::While {
                condition, body, ..
            } => {
                let (cond, _) = self.lower_expr(condition, vars)?;
                let ir_body = self.lower_block(body, vars)?;
                Ok(vec![IrStmt::While {
                    cond,
                    body: ir_body,
                    step: Vec::new(),
                }])
            }
            Stmt::RepeatTimes { count, body, span } => {
                let counter = format!("__ir_rep_{}", span.start);
                let (c, _) = self.lower_expr(count, vars)?;
                vars.insert(counter.clone(), IrType::I64);
                let ir_body = self.lower_block(body, vars)?;
                let step = vec![IrStmt::Assign {
                    name: counter.clone(),
                    value: IrExpr::Binary {
                        op: IrBinOp::Sub,
                        left: Box::new(IrExpr::Var(counter.clone())),
                        right: Box::new(IrExpr::ConstI64(1)),
                    },
                }];
                Ok(vec![
                    IrStmt::Assign {
                        name: counter.clone(),
                        value: c,
                    },
                    IrStmt::While {
                        cond: IrExpr::Binary {
                            op: IrBinOp::Gt,
                            left: Box::new(IrExpr::Var(counter)),
                            right: Box::new(IrExpr::ConstI64(0)),
                        },
                        body: ir_body,
                        step,
                    },
                ])
            }
            Stmt::RepeatRange {
                var,
                start,
                end,
                step,
                body,
                span,
            } => {
                let cur = var
                    .as_ref()
                    .map(|v| v.name.clone())
                    .unwrap_or_else(|| format!("__ir_rng_{}", span.start));
                let end_var = format!("__ir_end_{}", span.start);
                let (st, _) = self.lower_expr(start, vars)?;
                let (en, _) = self.lower_expr(end, vars)?;
                let sp = if let Some(s) = step {
                    self.lower_expr(s, vars)?.0
                } else {
                    IrExpr::ConstI64(1)
                };
                vars.insert(cur.clone(), IrType::I64);
                vars.insert(end_var.clone(), IrType::I64);
                let ir_body = self.lower_block(body, vars)?;
                let step_stmt = vec![IrStmt::Assign {
                    name: cur.clone(),
                    value: IrExpr::Binary {
                        op: IrBinOp::Add,
                        left: Box::new(IrExpr::Var(cur.clone())),
                        right: Box::new(sp),
                    },
                }];
                Ok(vec![
                    IrStmt::Assign {
                        name: cur.clone(),
                        value: st,
                    },
                    IrStmt::Assign {
                        name: end_var.clone(),
                        value: en,
                    },
                    IrStmt::While {
                        cond: IrExpr::Binary {
                            op: IrBinOp::LtEq,
                            left: Box::new(IrExpr::Var(cur)),
                            right: Box::new(IrExpr::Var(end_var)),
                        },
                        body: ir_body,
                        step: step_stmt,
                    },
                ])
            }
            Stmt::Return { value, .. } => {
                let v = match value {
                    Some(e) => Some(self.lower_expr(e, vars)?.0),
                    None => Some(IrExpr::ConstI64(0)),
                };
                Ok(vec![IrStmt::Return(v)])
            }
            Stmt::Break { .. } => Ok(vec![IrStmt::Break]),
            Stmt::Continue { .. } => Ok(vec![IrStmt::Continue]),
            Stmt::Expr { expr, .. } => {
                let (e, _) = self.lower_expr(expr, vars)?;
                Ok(vec![IrStmt::Expr(e)])
            }
            Stmt::FuncDecl { .. } => Err(IrError::UnsupportedFeature(
                "nested function declaration".to_string(),
            )),
            Stmt::Ask { .. } => Err(IrError::UnsupportedFeature("`ask` stdin".to_string())),
            Stmt::RepeatEach { .. } => {
                Err(IrError::UnsupportedFeature("`repeat for each`".to_string()))
            }
            Stmt::Try {
                try_body,
                catch_clause,
                finally_body,
                ..
            } => {
                let tb = self.lower_block(try_body, vars)?;
                let (catch_var, catch_body) = if let Some(cc) = catch_clause {
                    vars.insert(cc.error_name.name.clone(), IrType::Text);
                    (
                        Some(cc.error_name.name.clone()),
                        self.lower_block(&cc.body, vars)?,
                    )
                } else {
                    (None, Vec::new())
                };
                let fb = if let Some(fin) = finally_body {
                    self.lower_block(fin, vars)?
                } else {
                    Vec::new()
                };
                Ok(vec![IrStmt::Try {
                    try_body: tb,
                    catch_var,
                    catch_body,
                    finally_body: fb,
                }])
            }
            Stmt::Throw { value, .. } => {
                let (e, _) = self.lower_expr(value, vars)?;
                Ok(vec![IrStmt::Throw(e)])
            }
            Stmt::Import { .. } | Stmt::Export { .. } | Stmt::ClassDecl { .. } => {
                Err(IrError::UnsupportedFeature("modules / classes".to_string()))
            }
        }
    }

    fn lower_expr(
        &mut self,
        expr: &Expr,
        vars: &BTreeMap<String, IrType>,
    ) -> Result<(IrExpr, IrType), IrError> {
        match &expr.kind {
            ExprKind::Int(n) => Ok((IrExpr::ConstI64(*n), IrType::I64)),
            ExprKind::Number(n) => Ok((IrExpr::ConstF64(*n), IrType::F64)),
            ExprKind::Bool(b) => Ok((IrExpr::ConstBool(*b), IrType::Bool)),
            ExprKind::Text(s) => {
                let idx = self.intern(s);
                Ok((IrExpr::ConstText(idx), IrType::Text))
            }
            ExprKind::Ident(name) => {
                let ty = vars.get(name).copied().unwrap_or(IrType::I64);
                Ok((IrExpr::Var(name.clone()), ty))
            }
            ExprKind::Group(inner) | ExprKind::Await(inner) => self.lower_expr(inner, vars),
            ExprKind::Unary { op, operand } => {
                let (e, ty) = self.lower_expr(operand, vars)?;
                match op {
                    UnaryOp::Neg => Ok((IrExpr::Neg(Box::new(e)), ty)),
                    UnaryOp::Not => Ok((IrExpr::Not(Box::new(e)), IrType::Bool)),
                }
            }
            ExprKind::Binary { op, left, right } => {
                let (l, lty) = self.lower_expr(left, vars)?;
                let (r, rty) = self.lower_expr(right, vars)?;
                let is_text = lty == IrType::Text || rty == IrType::Text;
                let is_float = lty == IrType::F64 || rty == IrType::F64;
                let (iop, out_ty) = match op {
                    BinOp::Add => (
                        IrBinOp::Add,
                        if is_text {
                            IrType::Text
                        } else if is_float {
                            IrType::F64
                        } else {
                            IrType::I64
                        },
                    ),
                    BinOp::Sub => (
                        IrBinOp::Sub,
                        if is_float { IrType::F64 } else { IrType::I64 },
                    ),
                    BinOp::Mul => (
                        IrBinOp::Mul,
                        if is_float { IrType::F64 } else { IrType::I64 },
                    ),
                    BinOp::Div => (
                        IrBinOp::Div,
                        if is_float { IrType::F64 } else { IrType::I64 },
                    ),
                    BinOp::Rem => (IrBinOp::Rem, IrType::I64),
                    BinOp::Eq => (IrBinOp::Eq, IrType::Bool),
                    BinOp::NotEq => (IrBinOp::NotEq, IrType::Bool),
                    BinOp::Lt => (IrBinOp::Lt, IrType::Bool),
                    BinOp::LtEq => (IrBinOp::LtEq, IrType::Bool),
                    BinOp::Gt => (IrBinOp::Gt, IrType::Bool),
                    BinOp::GtEq => (IrBinOp::GtEq, IrType::Bool),
                    BinOp::And => (IrBinOp::And, IrType::Bool),
                    BinOp::Or => (IrBinOp::Or, IrType::Bool),
                };
                Ok((
                    IrExpr::Binary {
                        op: iop,
                        left: Box::new(l),
                        right: Box::new(r),
                    },
                    out_ty,
                ))
            }
            ExprKind::Call { callee, args } => {
                let ExprKind::Ident(name) = &callee.kind else {
                    return Err(IrError::UnsupportedFeature(
                        "indirect function call".to_string(),
                    ));
                };
                let mut ir_args = Vec::with_capacity(args.len());
                for a in args {
                    ir_args.push(self.lower_expr(&a.value, vars)?.0);
                }
                Ok((
                    IrExpr::Call {
                        callee: name.clone(),
                        args: ir_args,
                    },
                    IrType::I64,
                ))
            }
            ExprKind::List(items) => {
                let mut ir_items = Vec::with_capacity(items.len());
                for item in items {
                    ir_items.push(self.lower_expr(item, vars)?.0);
                }
                Ok((IrExpr::List(ir_items), IrType::List))
            }
            ExprKind::Map(entries) => {
                let mut ir_entries = Vec::with_capacity(entries.len());
                for (k, v) in entries {
                    ir_entries.push((self.lower_expr(k, vars)?.0, self.lower_expr(v, vars)?.0));
                }
                Ok((IrExpr::Map(ir_entries), IrType::Map))
            }
            ExprKind::Index { target, index } => {
                let (t, tty) = self.lower_expr(target, vars)?;
                let (i, ity) = self.lower_expr(index, vars)?;
                if tty == IrType::Map || ity == IrType::Text {
                    Ok((
                        IrExpr::MapGet {
                            target: Box::new(t),
                            key: Box::new(i),
                        },
                        IrType::I64,
                    ))
                } else {
                    Ok((
                        IrExpr::Index {
                            target: Box::new(t),
                            index: Box::new(i),
                        },
                        IrType::I64,
                    ))
                }
            }
            other => Err(IrError::UnsupportedFeature(format!("{other:?}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_constants_and_removes_dead_code() {
        let mut module = IrModule {
            strings: vec![],
            functions: vec![IrFunction {
                name: "main".into(),
                params: vec![],
                ret_type: IrType::I64,
                body: vec![
                    IrStmt::Return(Some(IrExpr::Binary {
                        op: IrBinOp::Add,
                        left: Box::new(IrExpr::ConstI64(20)),
                        right: Box::new(IrExpr::ConstI64(22)),
                    })),
                    IrStmt::Show {
                        value: IrExpr::ConstI64(999),
                        kind: IrType::I64,
                    },
                ],
            }],
        };
        verify_module(&module).unwrap();
        let stats = optimize_module(&mut module);
        assert_eq!(stats.folded_constants, 1);
        assert_eq!(stats.dead_stmts_removed, 1);
        assert_eq!(
            module.functions[0].body,
            vec![IrStmt::Return(Some(IrExpr::ConstI64(42)))]
        );
    }
}
