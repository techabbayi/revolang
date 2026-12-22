//! AST evaluation engine for REVOLANG v0.1.

use revo_ast::{
    AssignTarget, BinOp, Block, CallArg, ClassField, ClassMethod, Expr, ExprKind, MutationOp,
    Program, Stmt, UnaryOp,
};
use revo_runtime::{
    Capabilities, CycleCollector, Environment, ExecutionGuard, FunctionValue, ResourceLimits,
    RuntimeError, Value,
};
use revo_source::Span;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

/// Configuration for running a REVOLANG program.
#[derive(Debug, Clone, Default)]
pub struct InterpreterConfig {
    /// Host access capability flags.
    pub capabilities: Capabilities,
    /// Execution safety limits.
    pub limits: ResourceLimits,
}

/// Output captured or produced by an execution.
#[derive(Debug, Clone)]
pub struct ExecutionSummary {
    /// Number of evaluation steps executed.
    pub steps: u64,
    /// Output lines written via `show` (populated when using `execute_captured`).
    pub stdout: Vec<String>,
}

/// Stateful interactive REPL session preserving variables, functions, and classes across lines.
pub struct ReplSession {
    interp: Interpreter,
}

impl ReplSession {
    /// Create a new interactive REPL session.
    pub fn new(config: InterpreterConfig) -> Self {
        Self {
            interp: Interpreter::new(config, OutputSink::Stdout, None),
        }
    }

    /// Execute one parsed program chunk inside the persistent session environment.
    pub fn eval_program(&mut self, program: &Program) -> Result<(), RuntimeError> {
        let env = self.interp.global.clone();
        for stmt in &program.statements {
            let actual = match stmt {
                Stmt::Export { decl, .. } => decl.as_ref(),
                other => other,
            };
            match actual {
                Stmt::FuncDecl {
                    name, params, body, ..
                } => {
                    let func = Rc::new(FunctionValue {
                        name: name.name.clone(),
                        params: params.clone(),
                        body: body.clone(),
                        env: env.clone(),
                    });
                    env.define(name.name.clone(), Value::Function(func), false);
                }
                Stmt::ClassDecl {
                    name,
                    parent,
                    fields,
                    constructor,
                    methods,
                    ..
                } => {
                    let mut mmap = BTreeMap::new();
                    for m in methods {
                        mmap.insert(m.name.name.clone(), m.clone());
                    }
                    self.interp.classes.insert(
                        name.name.clone(),
                        ClassDef {
                            parent: parent.as_ref().map(|p| p.name.clone()),
                            fields: fields.clone(),
                            constructor: constructor.clone(),
                            methods: mmap,
                        },
                    );
                }
                Stmt::Expr { expr, span } => {
                    self.interp.guard.tick(*span)?;
                    let val = self.interp.eval_expr(expr, &env)?;
                    if !matches!(val, Value::Null) {
                        self.interp.emit_line(val.to_string(), *span)?;
                    }
                }
                other => {
                    let _ = self.interp.exec_stmt(other, &env)?;
                }
            }
        }
        Ok(())
    }
}

/// Execute a validated program with live stdout/stdin.
pub fn execute(
    program: &Program,
    config: InterpreterConfig,
) -> Result<ExecutionSummary, RuntimeError> {
    let mut interp = Interpreter::new(config, OutputSink::Stdout, None);
    interp.run_program(program)?;
    Ok(ExecutionSummary {
        steps: interp.guard.steps(),
        stdout: Vec::new(),
    })
}

/// Execute a validated program with captured stdout and optional scripted stdin lines (for testing).
pub fn execute_captured(
    program: &Program,
    config: InterpreterConfig,
    stdin_lines: Vec<String>,
) -> Result<ExecutionSummary, RuntimeError> {
    let mut interp = Interpreter::new(config, OutputSink::Capture(Vec::new()), Some(stdin_lines));
    interp.run_program(program)?;
    let stdout = match interp.output {
        OutputSink::Capture(lines) => lines,
        OutputSink::Stdout => Vec::new(),
    };
    Ok(ExecutionSummary {
        steps: interp.guard.steps(),
        stdout,
    })
}

enum OutputSink {
    Stdout,
    Capture(Vec<String>),
}

enum ControlFlow {
    None,
    Return(Value),
    Break,
    Continue,
}

#[derive(Debug, Clone)]
struct ClassDef {
    parent: Option<String>,
    fields: Vec<ClassField>,
    constructor: Option<ClassMethod>,
    methods: BTreeMap<String, ClassMethod>,
}

struct Interpreter {
    global: Environment,
    classes: BTreeMap<String, ClassDef>,
    capabilities: Capabilities,
    guard: ExecutionGuard,
    output: OutputSink,
    stdin_lines: Option<std::collections::VecDeque<String>>,
    call_stack: Vec<String>,
    collector: CycleCollector,
}

impl Interpreter {
    fn new(
        config: InterpreterConfig,
        output: OutputSink,
        stdin_lines: Option<Vec<String>>,
    ) -> Self {
        let global = Environment::new_root();
        for &name in revo_stdlib::STDLIB_FUNCTIONS {
            global.define(name, Value::Builtin(name), false);
        }
        Self {
            global,
            classes: BTreeMap::new(),
            capabilities: config.capabilities,
            guard: ExecutionGuard::new(config.limits),
            output,
            stdin_lines: stdin_lines.map(Into::into),
            call_stack: Vec::new(),
            collector: CycleCollector::new(),
        }
    }

    fn run_program(&mut self, program: &Program) -> Result<(), RuntimeError> {
        let env = self.global.clone();
        // Pre-bind top-level functions and classes for forward/mutual recursion.
        for stmt in &program.statements {
            let actual = match stmt {
                Stmt::Export { decl, .. } => decl.as_ref(),
                other => other,
            };
            match actual {
                Stmt::FuncDecl {
                    name, params, body, ..
                } => {
                    let func = Rc::new(FunctionValue {
                        name: name.name.clone(),
                        params: params.clone(),
                        body: body.clone(),
                        env: env.clone(),
                    });
                    env.define(name.name.clone(), Value::Function(func), false);
                }
                Stmt::ClassDecl {
                    name,
                    parent,
                    fields,
                    constructor,
                    methods,
                    ..
                } => {
                    let mut mmap = BTreeMap::new();
                    for m in methods {
                        mmap.insert(m.name.name.clone(), m.clone());
                    }
                    self.classes.insert(
                        name.name.clone(),
                        ClassDef {
                            parent: parent.as_ref().map(|p| p.name.clone()),
                            fields: fields.clone(),
                            constructor: constructor.clone(),
                            methods: mmap,
                        },
                    );
                }
                _ => {}
            }
        }
        for stmt in &program.statements {
            let actual = match stmt {
                Stmt::Export { decl, .. } => decl.as_ref(),
                other => other,
            };
            if matches!(
                actual,
                Stmt::FuncDecl { .. } | Stmt::ClassDecl { .. } | Stmt::Import { .. }
            ) {
                continue;
            }
            match self.exec_stmt(actual, &env)? {
                ControlFlow::None => {}
                ControlFlow::Return(_) => {
                    return Err(RuntimeError::new(
                        "ControlFlowError",
                        "`return` outside function",
                        Span::default(),
                    ));
                }
                ControlFlow::Break => {
                    return Err(RuntimeError::new(
                        "ControlFlowError",
                        "`break` outside loop",
                        Span::default(),
                    ));
                }
                ControlFlow::Continue => {
                    return Err(RuntimeError::new(
                        "ControlFlowError",
                        "`continue` outside loop",
                        Span::default(),
                    ));
                }
            }
        }
        let _ = self.collector.collect_cycles();
        Ok(())
    }

    fn emit_line(&mut self, line: String, span: Span) -> Result<(), RuntimeError> {
        if !self.capabilities.allow_stdout {
            return Err(RuntimeError::new(
                "PermissionError",
                "stdout capability (`io.stdout`) is denied",
                span,
            ));
        }
        match &mut self.output {
            OutputSink::Stdout => {
                println!("{line}");
            }
            OutputSink::Capture(buf) => {
                buf.push(line);
            }
        }
        Ok(())
    }

    fn read_line(&mut self, prompt: &str, span: Span) -> Result<String, RuntimeError> {
        if !self.capabilities.allow_stdin {
            return Err(RuntimeError::new(
                "PermissionError",
                "stdin capability (`io.stdin`) is denied",
                span,
            ));
        }
        if let Some(queue) = &mut self.stdin_lines {
            return Ok(queue.pop_front().unwrap_or_default());
        }
        if self.capabilities.allow_stdout {
            print!("{prompt}");
            let _ = io::stdout().flush();
        }
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line).map_err(|e| {
            RuntimeError::new("IoError", format!("failed reading stdin: {e}"), span)
        })?;
        Ok(line.trim_end_matches(&['\r', '\n'][..]).to_string())
    }

    fn attach_trace(&self, mut err: RuntimeError) -> RuntimeError {
        if err.stack_trace.is_empty() && !self.call_stack.is_empty() {
            err.stack_trace = self.call_stack.clone();
        }
        err
    }

    fn exec_block(
        &mut self,
        block: &Block,
        parent: &Environment,
    ) -> Result<ControlFlow, RuntimeError> {
        let scope = parent.child();
        for stmt in &block.statements {
            let cf = self.exec_stmt(stmt, &scope)?;
            if !matches!(cf, ControlFlow::None) {
                return Ok(cf);
            }
        }
        Ok(ControlFlow::None)
    }

    fn exec_stmt(&mut self, stmt: &Stmt, env: &Environment) -> Result<ControlFlow, RuntimeError> {
        match stmt {
            Stmt::VarDecl {
                name, value, span, ..
            } => {
                self.guard.tick(*span)?;
                let val = self.eval_expr(value, env)?;
                env.define(name.name.clone(), val, true);
                Ok(ControlFlow::None)
            }
            Stmt::ConstDecl {
                name, value, span, ..
            } => {
                self.guard.tick(*span)?;
                let val = self.eval_expr(value, env)?;
                env.define(name.name.clone(), val, false);
                Ok(ControlFlow::None)
            }
            Stmt::Update {
                target,
                op,
                value,
                span,
            } => {
                self.guard.tick(*span)?;
                let rhs = self.eval_expr(value, env)?;
                match target {
                    AssignTarget::Ident(ident) => {
                        let new_val = if let Some(mop) = op {
                            let cur = env.get(&ident.name).ok_or_else(|| {
                                RuntimeError::new(
                                    "NameError",
                                    format!("undeclared variable `{}`", ident.name),
                                    ident.span,
                                )
                            })?;
                            apply_mutation(cur, *mop, rhs, *span)?
                        } else {
                            rhs
                        };
                        env.assign(&ident.name, new_val, ident.span)?;
                    }
                    AssignTarget::Index {
                        target: col_expr,
                        index: idx_expr,
                        span: tspan,
                    } => {
                        let col = self.eval_expr(col_expr, env)?;
                        let idx = self.eval_expr(idx_expr, env)?;
                        match (col, idx) {
                            (Value::List(list), Value::Integer(i)) => {
                                let mut items = list.borrow_mut();
                                let len = items.len() as i64;
                                if i < 0 || i >= len {
                                    return Err(RuntimeError::new(
                                        "IndexError",
                                        format!("index {i} out of bounds for list of length {len}"),
                                        *tspan,
                                    ));
                                }
                                let new_val = if let Some(mop) = op {
                                    apply_mutation(items[i as usize].clone(), *mop, rhs, *span)?
                                } else {
                                    rhs
                                };
                                items[i as usize] = new_val;
                            }
                            (Value::Map(map), key) => {
                                let k = key.to_string();
                                let mut m = map.borrow_mut();
                                let new_val = if let Some(mop) = op {
                                    let cur = m.get(&k).cloned().unwrap_or(Value::Null);
                                    apply_mutation(cur, *mop, rhs, *span)?
                                } else {
                                    rhs
                                };
                                m.insert(k, new_val);
                            }
                            (other, _) => {
                                return Err(RuntimeError::new(
                                    "TypeError",
                                    format!("cannot index-assign into `{}`", other.type_name()),
                                    *tspan,
                                ));
                            }
                        }
                    }
                    AssignTarget::Member {
                        target: obj_expr,
                        field,
                        span: tspan,
                    } => {
                        let obj = self.eval_expr(obj_expr, env)?;
                        match obj {
                            Value::Map(map) => {
                                let mut m = map.borrow_mut();
                                let new_val = if let Some(mop) = op {
                                    let cur = m.get(&field.name).cloned().unwrap_or(Value::Null);
                                    apply_mutation(cur, *mop, rhs, *span)?
                                } else {
                                    rhs
                                };
                                m.insert(field.name.clone(), new_val);
                            }
                            Value::Object { fields, .. } => {
                                let mut m = fields.borrow_mut();
                                let new_val = if let Some(mop) = op {
                                    let cur = m.get(&field.name).cloned().unwrap_or(Value::Null);
                                    apply_mutation(cur, *mop, rhs, *span)?
                                } else {
                                    rhs
                                };
                                m.insert(field.name.clone(), new_val);
                            }
                            other => {
                                return Err(RuntimeError::new(
                                    "TypeError",
                                    format!(
                                        "cannot assign field `{}` on `{}`",
                                        field.name,
                                        other.type_name()
                                    ),
                                    *tspan,
                                ));
                            }
                        }
                    }
                }
                Ok(ControlFlow::None)
            }
            Stmt::Show { value, span } => {
                self.guard.tick(*span)?;
                let val = self.eval_expr(value, env)?;
                self.emit_line(val.to_string(), *span)?;
                Ok(ControlFlow::None)
            }
            Stmt::Ask {
                target,
                prompt,
                span,
            } => {
                self.guard.tick(*span)?;
                let prompt_val = self.eval_expr(prompt, env)?;
                let input = self.read_line(&prompt_val.to_string(), *span)?;
                if env.get(&target.name).is_some() {
                    env.assign(&target.name, Value::Text(input), target.span)?;
                } else {
                    env.define(target.name.clone(), Value::Text(input), true);
                }
                Ok(ControlFlow::None)
            }
            Stmt::If {
                branches,
                else_body,
                span,
            } => {
                self.guard.tick(*span)?;
                for br in branches {
                    let cond = self.eval_expr(&br.condition, env)?;
                    match cond {
                        Value::Boolean(true) => return self.exec_block(&br.body, env),
                        Value::Boolean(false) => {}
                        other => {
                            return Err(RuntimeError::new(
                                "TypeError",
                                format!(
                                    "`if` condition must be Boolean, got `{}`",
                                    other.type_name()
                                ),
                                br.condition.span,
                            ));
                        }
                    }
                }
                if let Some(eb) = else_body {
                    return self.exec_block(eb, env);
                }
                Ok(ControlFlow::None)
            }
            Stmt::Match {
                value,
                arms,
                else_body,
                span,
            } => {
                self.guard.tick(*span)?;
                let subject = self.eval_expr(value, env)?;
                for arm in arms {
                    let pat = self.eval_expr(&arm.pattern, env)?;
                    if subject.equals(&pat) {
                        return self.exec_block(&arm.body, env);
                    }
                }
                if let Some(eb) = else_body {
                    return self.exec_block(eb, env);
                }
                Ok(ControlFlow::None)
            }
            Stmt::RepeatTimes { count, body, span } => {
                self.guard.tick(*span)?;
                let n = match self.eval_expr(count, env)? {
                    Value::Integer(n) => n,
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!(
                                "`repeat` count must be Integer, got `{}`",
                                other.type_name()
                            ),
                            count.span,
                        ));
                    }
                };
                if n < 0 {
                    return Err(RuntimeError::new(
                        "ValueError",
                        "repeat count cannot be negative",
                        count.span,
                    ));
                }
                for _ in 0..n {
                    self.guard.tick(*span)?;
                    match self.exec_block(body, env)? {
                        ControlFlow::None | ControlFlow::Continue => {}
                        ControlFlow::Break => break,
                        ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                    }
                }
                Ok(ControlFlow::None)
            }
            Stmt::RepeatEach {
                item,
                iterable,
                body,
                span,
            } => {
                self.guard.tick(*span)?;
                let val = self.eval_expr(iterable, env)?;
                let elements: Vec<Value> = match val {
                    Value::List(list) => list.borrow().clone(),
                    Value::Text(s) => s.chars().map(Value::Char).collect(),
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("cannot iterate over `{}`", other.type_name()),
                            iterable.span,
                        ));
                    }
                };
                for elem in elements {
                    self.guard.tick(*span)?;
                    let scope = env.child();
                    scope.define(item.name.clone(), elem, false);
                    match self.exec_block(body, &scope)? {
                        ControlFlow::None | ControlFlow::Continue => {}
                        ControlFlow::Break => break,
                        ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                    }
                }
                Ok(ControlFlow::None)
            }
            Stmt::RepeatRange {
                var,
                start,
                end,
                step,
                body,
                span,
            } => {
                self.guard.tick(*span)?;
                let s = expect_int(self.eval_expr(start, env)?, start.span)?;
                let e = expect_int(self.eval_expr(end, env)?, end.span)?;
                let st = if let Some(sp) = step {
                    expect_int(self.eval_expr(sp, env)?, sp.span)?
                } else if s <= e {
                    1
                } else {
                    -1
                };
                if st == 0 {
                    return Err(RuntimeError::new(
                        "ValueError",
                        "range step cannot be zero",
                        *span,
                    ));
                }
                let mut cur = s;
                while (st > 0 && cur <= e) || (st < 0 && cur >= e) {
                    self.guard.tick(*span)?;
                    let scope = env.child();
                    if let Some(v) = var {
                        scope.define(v.name.clone(), Value::Integer(cur), false);
                    }
                    match self.exec_block(body, &scope)? {
                        ControlFlow::None | ControlFlow::Continue => {}
                        ControlFlow::Break => break,
                        ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                    }
                    cur = cur.checked_add(st).ok_or_else(|| {
                        RuntimeError::new("OverflowError", "range counter overflowed", *span)
                    })?;
                }
                Ok(ControlFlow::None)
            }
            Stmt::While {
                condition,
                body,
                span,
            } => {
                loop {
                    self.guard.tick(*span)?;
                    let cond = self.eval_expr(condition, env)?;
                    match cond {
                        Value::Boolean(true) => match self.exec_block(body, env)? {
                            ControlFlow::None | ControlFlow::Continue => {}
                            ControlFlow::Break => break,
                            ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                        },
                        Value::Boolean(false) => break,
                        other => {
                            return Err(RuntimeError::new(
                                "TypeError",
                                format!(
                                    "`while` condition must be Boolean, got `{}`",
                                    other.type_name()
                                ),
                                condition.span,
                            ));
                        }
                    }
                }
                Ok(ControlFlow::None)
            }
            Stmt::FuncDecl {
                name, params, body, ..
            } => {
                let func = Rc::new(FunctionValue {
                    name: name.name.clone(),
                    params: params.clone(),
                    body: body.clone(),
                    env: env.clone(),
                });
                env.define(name.name.clone(), Value::Function(func), false);
                Ok(ControlFlow::None)
            }
            Stmt::Try {
                try_body,
                catch_clause,
                finally_body,
                ..
            } => {
                let mut result = self.exec_block(try_body, env);
                if let Err(err) = &result {
                    if let Some(cc) = catch_clause {
                        let scope = env.child();
                        scope.define(cc.error_name.name.clone(), err.to_value(), false);
                        result = self.exec_block(&cc.body, &scope);
                    }
                }
                if let Some(fb) = finally_body {
                    let fin_cf = self.exec_block(fb, env)?;
                    if !matches!(fin_cf, ControlFlow::None) {
                        return Ok(fin_cf);
                    }
                }
                result
            }
            Stmt::Throw { value, span } => {
                self.guard.tick(*span)?;
                let val = self.eval_expr(value, env)?;
                let err = match val {
                    Value::Error(info) => RuntimeError::new(info.kind, info.message, *span),
                    other => RuntimeError::new("UserError", other.to_string(), *span),
                };
                Err(self.attach_trace(err))
            }
            Stmt::Return { value, span } => {
                self.guard.tick(*span)?;
                let val = match value {
                    Some(e) => self.eval_expr(e, env)?,
                    None => Value::Null,
                };
                Ok(ControlFlow::Return(val))
            }
            Stmt::Break { .. } => Ok(ControlFlow::Break),
            Stmt::Continue { .. } => Ok(ControlFlow::Continue),
            Stmt::Import { .. } => Ok(ControlFlow::None),
            Stmt::Export { decl, .. } => self.exec_stmt(decl, env),
            Stmt::ClassDecl {
                name,
                parent,
                fields,
                constructor,
                methods,
                ..
            } => {
                let mut mmap = BTreeMap::new();
                for m in methods {
                    mmap.insert(m.name.name.clone(), m.clone());
                }
                self.classes.insert(
                    name.name.clone(),
                    ClassDef {
                        parent: parent.as_ref().map(|p| p.name.clone()),
                        fields: fields.clone(),
                        constructor: constructor.clone(),
                        methods: mmap,
                    },
                );
                Ok(ControlFlow::None)
            }
            Stmt::Expr { expr, span } => {
                self.guard.tick(*span)?;
                self.eval_expr(expr, env)?;
                Ok(ControlFlow::None)
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr, env: &Environment) -> Result<Value, RuntimeError> {
        match &expr.kind {
            ExprKind::Int(v) => Ok(Value::Integer(*v)),
            ExprKind::Number(v) => Ok(Value::Number(*v)),
            ExprKind::Text(s) => Ok(Value::Text(s.clone())),
            ExprKind::Char(c) => Ok(Value::Char(*c)),
            ExprKind::Bool(b) => Ok(Value::Boolean(*b)),
            ExprKind::Null => Ok(Value::Null),
            ExprKind::Ident(name) => env.get(name).ok_or_else(|| {
                self.attach_trace(RuntimeError::new(
                    "NameError",
                    format!("undeclared identifier `{name}`"),
                    expr.span,
                ))
            }),
            ExprKind::List(items) => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    out.push(self.eval_expr(item, env)?);
                }
                self.guard.charge_heap(
                    out.len().saturating_mul(std::mem::size_of::<Value>()),
                    expr.span,
                )?;
                let rc = Rc::new(RefCell::new(out));
                self.collector.track_list(&rc);
                Ok(Value::List(rc))
            }
            ExprKind::Map(entries) => {
                let mut map = BTreeMap::new();
                for (k, v) in entries {
                    let kv = self.eval_expr(k, env)?.to_string();
                    let vv = self.eval_expr(v, env)?;
                    map.insert(kv, vv);
                }
                self.guard
                    .charge_heap(map.len().saturating_mul(64), expr.span)?;
                let rc = Rc::new(RefCell::new(map));
                self.collector.track_map(&rc);
                Ok(Value::Map(rc))
            }
            ExprKind::Group(inner) => self.eval_expr(inner, env),
            ExprKind::Await(inner) => self.eval_await(inner, env, expr.span),
            ExprKind::Unary { op, operand } => {
                let v = self.eval_expr(operand, env)?;
                match (op, v) {
                    (UnaryOp::Neg, Value::Integer(n)) => {
                        n.checked_neg().map(Value::Integer).ok_or_else(|| {
                            RuntimeError::new(
                                "OverflowError",
                                "integer negation overflowed",
                                expr.span,
                            )
                        })
                    }
                    (UnaryOp::Neg, Value::Number(n)) => Ok(Value::Number(-n)),
                    (UnaryOp::Not, Value::Boolean(b)) => Ok(Value::Boolean(!b)),
                    (_, other) => Err(RuntimeError::new(
                        "TypeError",
                        format!(
                            "invalid operand type `{}` for unary operator",
                            other.type_name()
                        ),
                        operand.span,
                    )),
                }
            }
            ExprKind::Binary { op, left, right } => {
                // Short-circuit logical operators.
                if matches!(op, BinOp::And) {
                    let lv = self.eval_expr(left, env)?;
                    return match lv {
                        Value::Boolean(false) => Ok(Value::Boolean(false)),
                        Value::Boolean(true) => match self.eval_expr(right, env)? {
                            Value::Boolean(b) => Ok(Value::Boolean(b)),
                            other => Err(RuntimeError::new(
                                "TypeError",
                                format!("`and` expects Boolean, got `{}`", other.type_name()),
                                right.span,
                            )),
                        },
                        other => Err(RuntimeError::new(
                            "TypeError",
                            format!("`and` expects Boolean, got `{}`", other.type_name()),
                            left.span,
                        )),
                    };
                }
                if matches!(op, BinOp::Or) {
                    let lv = self.eval_expr(left, env)?;
                    return match lv {
                        Value::Boolean(true) => Ok(Value::Boolean(true)),
                        Value::Boolean(false) => match self.eval_expr(right, env)? {
                            Value::Boolean(b) => Ok(Value::Boolean(b)),
                            other => Err(RuntimeError::new(
                                "TypeError",
                                format!("`or` expects Boolean, got `{}`", other.type_name()),
                                right.span,
                            )),
                        },
                        other => Err(RuntimeError::new(
                            "TypeError",
                            format!("`or` expects Boolean, got `{}`", other.type_name()),
                            left.span,
                        )),
                    };
                }

                let lv = self.eval_expr(left, env)?;
                let rv = self.eval_expr(right, env)?;
                eval_binary(*op, lv, rv, expr.span)
            }
            ExprKind::Call { callee, args } => {
                let callee_val = self.eval_expr(callee, env)?;
                self.call_value(callee_val, args, env, expr.span)
            }
            ExprKind::Index { target, index } => {
                let t = self.eval_expr(target, env)?;
                let idx = self.eval_expr(index, env)?;
                match (t, idx) {
                    (Value::List(list), Value::Integer(i)) => {
                        let items = list.borrow();
                        let len = items.len() as i64;
                        if i < 0 || i >= len {
                            return Err(RuntimeError::new(
                                "IndexError",
                                format!("index {i} out of bounds for list of length {len}"),
                                expr.span,
                            ));
                        }
                        Ok(items[i as usize].clone())
                    }
                    (Value::Map(map), key) => Ok(map
                        .borrow()
                        .get(&key.to_string())
                        .cloned()
                        .unwrap_or(Value::Null)),
                    (Value::Text(s), Value::Integer(i)) => {
                        if i < 0 {
                            return Err(RuntimeError::new(
                                "IndexError",
                                format!("negative text index {i}"),
                                expr.span,
                            ));
                        }
                        s.chars().nth(i as usize).map(Value::Char).ok_or_else(|| {
                            RuntimeError::new(
                                "IndexError",
                                format!("index {i} out of bounds for text"),
                                expr.span,
                            )
                        })
                    }
                    (other, _) => Err(RuntimeError::new(
                        "TypeError",
                        format!("cannot index `{}`", other.type_name()),
                        target.span,
                    )),
                }
            }
            ExprKind::This => env.get("this").ok_or_else(|| {
                RuntimeError::new("NameError", "`this` is not bound in this scope", expr.span)
            }),
            ExprKind::New { class_name, args } => {
                let chain = self.class_chain(&class_name.name, class_name.span)?;
                let mut fields_map = BTreeMap::new();
                for cname in chain.iter().rev() {
                    let def = self.classes[cname].clone();
                    for f in def.fields {
                        let v = self.eval_expr(&f.default, env)?;
                        fields_map.insert(f.name.name, v);
                    }
                }
                let fields_rc = Rc::new(RefCell::new(fields_map));
                self.collector.track_object(&fields_rc);
                let obj = Value::Object {
                    class_name: class_name.name.clone(),
                    fields: fields_rc,
                };
                if let Some(ctor) = self.lookup_constructor(&class_name.name) {
                    let bound_env = self.global.child();
                    bound_env.define("this", obj.clone(), false);
                    let ctor_fn = Value::Function(Rc::new(FunctionValue {
                        name: format!("{}.constructor", class_name.name),
                        params: ctor.params,
                        body: ctor.body,
                        env: bound_env,
                    }));
                    self.call_value(ctor_fn, args, env, expr.span)?;
                }
                Ok(obj)
            }
            ExprKind::Member { target, field } => {
                let t = self.eval_expr(target, env)?;
                match t {
                    Value::Error(info) => match field.name.as_str() {
                        "message" => Ok(Value::Text(info.message)),
                        "kind" => Ok(Value::Text(info.kind)),
                        other => Err(RuntimeError::new(
                            "AttributeError",
                            format!("Error has no field `{other}`"),
                            field.span,
                        )),
                    },
                    Value::Map(map) => Ok(map
                        .borrow()
                        .get(&field.name)
                        .cloned()
                        .unwrap_or(Value::Null)),
                    Value::Object { class_name, fields } => {
                        if let Some(v) = fields.borrow().get(&field.name).cloned() {
                            return Ok(v);
                        }
                        if let Some(method) = self.lookup_method(&class_name, &field.name) {
                            let bound_env = self.global.child();
                            bound_env.define("this", Value::Object { class_name, fields }, false);
                            return Ok(Value::Function(Rc::new(FunctionValue {
                                name: method.name.name,
                                params: method.params,
                                body: method.body,
                                env: bound_env,
                            })));
                        }
                        Err(RuntimeError::new(
                            "AttributeError",
                            format!(
                                "class `{class_name}` has no field or method `{}`",
                                field.name
                            ),
                            field.span,
                        ))
                    }
                    other => Err(RuntimeError::new(
                        "AttributeError",
                        format!("type `{}` has no field `{}`", other.type_name(), field.name),
                        field.span,
                    )),
                }
            }
        }
    }

    fn eval_await(
        &mut self,
        inner: &Expr,
        env: &Environment,
        span: Span,
    ) -> Result<Value, RuntimeError> {
        // When awaiting a call to a top-level user-defined function with Send-safe scalar/text
        // arguments, execute it on a real OS worker thread via `revo_concurrency::spawn_task`.
        if let ExprKind::Call { callee, args } = &inner.kind {
            if let ExprKind::Ident(fn_name) = &callee.kind {
                if let Some(Value::Function(func)) = env.get(fn_name) {
                    let mut send_args = Vec::with_capacity(args.len());
                    let mut can_spawn = true;
                    for arg in args {
                        let v = self.eval_expr(&arg.value, env)?;
                        match to_send_value(&v) {
                            Some(sv) => {
                                send_args.push((arg.name.as_ref().map(|n| n.name.clone()), sv))
                            }
                            None => {
                                can_spawn = false;
                                break;
                            }
                        }
                    }
                    if can_spawn {
                        let params = func.params.clone();
                        let body = func.body.clone();
                        let name = func.name.clone();
                        let caps = self.capabilities.clone();
                        let child_limits = self.guard.remaining_limits();
                        let task = revo_concurrency::spawn_task(move || {
                            let mut worker = Interpreter::new(
                                InterpreterConfig {
                                    capabilities: caps,
                                    limits: child_limits,
                                },
                                OutputSink::Capture(Vec::new()),
                                None,
                            );
                            let wenv = worker.global.clone();
                            let wfunc = Rc::new(FunctionValue {
                                name: name.clone(),
                                params,
                                body,
                                env: wenv.clone(),
                            });
                            let mut synth_args = Vec::with_capacity(send_args.len());
                            for (arg_name, sv) in send_args {
                                let expr_kind = match sv {
                                    SendVal::Int(n) => ExprKind::Int(n),
                                    SendVal::Number(n) => ExprKind::Number(n),
                                    SendVal::Text(s) => ExprKind::Text(s),
                                    SendVal::Char(c) => ExprKind::Char(c),
                                    SendVal::Bool(b) => ExprKind::Bool(b),
                                    SendVal::Null => ExprKind::Null,
                                };
                                synth_args.push(CallArg {
                                    name: arg_name.map(|n| revo_ast::Ident { name: n, span }),
                                    value: Expr::new(expr_kind, span),
                                    span,
                                });
                            }
                            worker
                                .call_value(Value::Function(wfunc), &synth_args, &wenv, span)
                                .map(|v| to_send_value(&v))
                                .map_err(|e| (e.kind, e.message))
                        });
                        return match task.await_result() {
                            Ok(Ok(Some(sv))) => Ok(from_send_value(sv)),
                            Ok(Ok(None)) => self.eval_expr(inner, env),
                            Ok(Err((kind, msg))) => Err(RuntimeError::new(kind, msg, span)),
                            Err(ce) => Err(RuntimeError::new("TaskError", ce.to_string(), span)),
                        };
                    }
                }
            }
        }
        self.eval_expr(inner, env)
    }

    fn class_chain(&self, start: &str, span: Span) -> Result<Vec<String>, RuntimeError> {
        let mut chain = Vec::new();
        let mut cur = Some(start.to_string());
        while let Some(name) = cur {
            let def = self.classes.get(&name).ok_or_else(|| {
                RuntimeError::new("NameError", format!("unknown class `{name}`"), span)
            })?;
            if chain.contains(&name) {
                return Err(RuntimeError::new(
                    "InheritanceError",
                    format!("cyclic inheritance involving `{name}`"),
                    span,
                ));
            }
            chain.push(name);
            cur = def.parent.clone();
        }
        Ok(chain)
    }

    fn lookup_method(&self, class_name: &str, method_name: &str) -> Option<ClassMethod> {
        let mut cur = Some(class_name);
        while let Some(name) = cur {
            let def = self.classes.get(name)?;
            if let Some(m) = def.methods.get(method_name) {
                return Some(m.clone());
            }
            cur = def.parent.as_deref();
        }
        None
    }

    fn lookup_constructor(&self, class_name: &str) -> Option<ClassMethod> {
        let mut cur = Some(class_name);
        while let Some(name) = cur {
            let def = self.classes.get(name)?;
            if let Some(c) = &def.constructor {
                return Some(c.clone());
            }
            cur = def.parent.as_deref();
        }
        None
    }

    fn call_value(
        &mut self,
        callee: Value,
        args: &[CallArg],
        caller_env: &Environment,
        span: Span,
    ) -> Result<Value, RuntimeError> {
        match callee {
            Value::Function(func) => {
                self.guard.enter_call(span)?;
                self.call_stack.push(func.name.clone());
                let call_env = func.env.child();
                let mut positional_idx = 0usize;
                let mut bound = BTreeMap::new();
                for arg in args {
                    let val = self.eval_expr(&arg.value, caller_env)?;
                    if let Some(name) = &arg.name {
                        bound.insert(name.name.clone(), val);
                    } else if positional_idx < func.params.len() {
                        bound.insert(func.params[positional_idx].name.name.clone(), val);
                        positional_idx += 1;
                    } else {
                        self.call_stack.pop();
                        self.guard.leave_call();
                        return Err(RuntimeError::new(
                            "ArgumentError",
                            format!(
                                "too many arguments passed to `{}` (expected {})",
                                func.name,
                                func.params.len()
                            ),
                            arg.span,
                        ));
                    }
                }
                for p in &func.params {
                    let val = if let Some(v) = bound.remove(&p.name.name) {
                        v
                    } else if let Some(def) = &p.default {
                        self.eval_expr(def, &func.env)?
                    } else {
                        self.call_stack.pop();
                        self.guard.leave_call();
                        return Err(RuntimeError::new(
                            "ArgumentError",
                            format!(
                                "missing required argument `{}` for function `{}`",
                                p.name.name, func.name
                            ),
                            span,
                        ));
                    };
                    call_env.define(p.name.name.clone(), val, true);
                }

                let res = self.exec_block(&func.body, &call_env);
                self.call_stack.pop();
                self.guard.leave_call();
                match res? {
                    ControlFlow::Return(v) => Ok(v),
                    _ => Ok(Value::Null),
                }
            }
            Value::Builtin(name) => {
                let mut vals = Vec::with_capacity(args.len());
                for arg in args {
                    vals.push(self.eval_expr(&arg.value, caller_env)?);
                }
                revo_stdlib::call_stdlib(name, vals, &self.capabilities, span)
            }
            other => Err(RuntimeError::new(
                "TypeError",
                format!("value of type `{}` is not callable", other.type_name()),
                span,
            )),
        }
    }
}

fn expect_int(val: Value, span: Span) -> Result<i64, RuntimeError> {
    match val {
        Value::Integer(n) => Ok(n),
        other => Err(RuntimeError::new(
            "TypeError",
            format!("expected Integer, got `{}`", other.type_name()),
            span,
        )),
    }
}

fn apply_mutation(
    cur: Value,
    op: MutationOp,
    rhs: Value,
    span: Span,
) -> Result<Value, RuntimeError> {
    let bin = match op {
        MutationOp::Add => BinOp::Add,
        MutationOp::Sub => BinOp::Sub,
        MutationOp::Mul => BinOp::Mul,
        MutationOp::Div => BinOp::Div,
    };
    eval_binary(bin, cur, rhs, span)
}

fn eval_binary(op: BinOp, lv: Value, rv: Value, span: Span) -> Result<Value, RuntimeError> {
    match op {
        BinOp::Add => match (lv, rv) {
            (Value::Integer(a), Value::Integer(b)) => {
                a.checked_add(b).map(Value::Integer).ok_or_else(|| {
                    RuntimeError::new("OverflowError", "integer addition overflowed", span)
                })
            }
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
            (Value::Text(a), Value::Text(b)) => Ok(Value::Text(format!("{a}{b}"))),
            (a, b) => Err(RuntimeError::new(
                "TypeError",
                format!("cannot add `{}` and `{}`", a.type_name(), b.type_name()),
                span,
            )),
        },
        BinOp::Sub => match (lv, rv) {
            (Value::Integer(a), Value::Integer(b)) => {
                a.checked_sub(b).map(Value::Integer).ok_or_else(|| {
                    RuntimeError::new("OverflowError", "integer subtraction overflowed", span)
                })
            }
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a - b)),
            (a, b) => Err(RuntimeError::new(
                "TypeError",
                format!(
                    "cannot subtract `{}` and `{}`",
                    a.type_name(),
                    b.type_name()
                ),
                span,
            )),
        },
        BinOp::Mul => match (lv, rv) {
            (Value::Integer(a), Value::Integer(b)) => {
                a.checked_mul(b).map(Value::Integer).ok_or_else(|| {
                    RuntimeError::new("OverflowError", "integer multiplication overflowed", span)
                })
            }
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a * b)),
            (a, b) => Err(RuntimeError::new(
                "TypeError",
                format!(
                    "cannot multiply `{}` and `{}`",
                    a.type_name(),
                    b.type_name()
                ),
                span,
            )),
        },
        BinOp::Div => match (lv, rv) {
            (Value::Integer(_), Value::Integer(0)) => Err(RuntimeError::new(
                "DivisionByZeroError",
                "division by zero",
                span,
            )),
            (Value::Integer(a), Value::Integer(b)) => {
                a.checked_div(b).map(Value::Integer).ok_or_else(|| {
                    RuntimeError::new("OverflowError", "integer division overflowed", span)
                })
            }
            (Value::Number(_), Value::Number(0.0)) => Err(RuntimeError::new(
                "DivisionByZeroError",
                "division by zero",
                span,
            )),
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a / b)),
            (a, b) => Err(RuntimeError::new(
                "TypeError",
                format!("cannot divide `{}` and `{}`", a.type_name(), b.type_name()),
                span,
            )),
        },
        BinOp::Rem => match (lv, rv) {
            (Value::Integer(_), Value::Integer(0)) => Err(RuntimeError::new(
                "DivisionByZeroError",
                "remainder by zero",
                span,
            )),
            (Value::Integer(a), Value::Integer(b)) => {
                a.checked_rem(b).map(Value::Integer).ok_or_else(|| {
                    RuntimeError::new("OverflowError", "integer remainder overflowed", span)
                })
            }
            (Value::Number(_), Value::Number(0.0)) => Err(RuntimeError::new(
                "DivisionByZeroError",
                "remainder by zero",
                span,
            )),
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a % b)),
            (a, b) => Err(RuntimeError::new(
                "TypeError",
                format!(
                    "cannot compute remainder of `{}` and `{}`",
                    a.type_name(),
                    b.type_name()
                ),
                span,
            )),
        },
        BinOp::Eq => Ok(Value::Boolean(lv.equals(&rv))),
        BinOp::NotEq => Ok(Value::Boolean(!lv.equals(&rv))),
        BinOp::Lt | BinOp::LtEq | BinOp::Gt | BinOp::GtEq => {
            let ord = match (&lv, &rv) {
                (Value::Integer(a), Value::Integer(b)) => a.partial_cmp(b),
                (Value::Number(a), Value::Number(b)) => a.partial_cmp(b),
                (Value::Text(a), Value::Text(b)) => a.partial_cmp(b),
                (Value::Char(a), Value::Char(b)) => a.partial_cmp(b),
                _ => {
                    return Err(RuntimeError::new(
                        "TypeError",
                        format!(
                            "cannot compare `{}` and `{}`",
                            lv.type_name(),
                            rv.type_name()
                        ),
                        span,
                    ));
                }
            };
            let res = matches!(
                (op, ord),
                (BinOp::Lt, Some(std::cmp::Ordering::Less))
                    | (
                        BinOp::LtEq,
                        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
                    )
                    | (BinOp::Gt, Some(std::cmp::Ordering::Greater))
                    | (
                        BinOp::GtEq,
                        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
                    )
            );
            Ok(Value::Boolean(res))
        }
        BinOp::And | BinOp::Or => unreachable!("handled with short-circuiting"),
    }
}

enum SendVal {
    Int(i64),
    Number(f64),
    Text(String),
    Char(char),
    Bool(bool),
    Null,
}

fn to_send_value(v: &Value) -> Option<SendVal> {
    match v {
        Value::Integer(n) => Some(SendVal::Int(*n)),
        Value::Number(n) => Some(SendVal::Number(*n)),
        Value::Text(s) => Some(SendVal::Text(s.clone())),
        Value::Char(c) => Some(SendVal::Char(*c)),
        Value::Boolean(b) => Some(SendVal::Bool(*b)),
        Value::Null => Some(SendVal::Null),
        _ => None,
    }
}

fn from_send_value(sv: SendVal) -> Value {
    match sv {
        SendVal::Int(n) => Value::Integer(n),
        SendVal::Number(n) => Value::Number(n),
        SendVal::Text(s) => Value::Text(s),
        SendVal::Char(c) => Value::Char(c),
        SendVal::Bool(b) => Value::Boolean(b),
        SendVal::Null => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> Vec<String> {
        let parsed = revo_parser::parse(src);
        assert!(
            parsed.diagnostics.is_empty(),
            "parse errors: {:?}",
            parsed.diagnostics
        );
        let sem = revo_semantic::analyze(&parsed.program);
        assert!(sem.is_ok(), "semantic errors: {:?}", sem.diagnostics);
        execute_captured(&parsed.program, InterpreterConfig::default(), vec![])
            .expect("runtime error")
            .stdout
    }

    #[test]
    fn executes_if_otherwise_and_nesting() {
        let out = run(r#"
            remember age as 22
            if age is at least 18 {
                show "adult"
                if age is at least 21 {
                    show "advanced"
                }
            } otherwise {
                show "minor"
            }
        "#);
        assert_eq!(out, vec!["adult", "advanced"]);
    }

    #[test]
    fn executes_functions_recursion_and_using_calls() {
        let out = run(r#"
            create a function called factorial with n {
                if n is at most 1 {
                    return 1
                }
                return n multiplied by factorial using n minus 1
            }
            show factorial using 5
        "#);
        assert_eq!(out, vec!["120"]);
    }

    #[test]
    fn executes_loops_break_continue_and_try_catch() {
        let out = run(r#"
            remember total as 0
            repeat i from 1 to 6 {
                if i is equal to 3 {
                    continue
                }
                if i is equal to 6 {
                    break
                }
                update total by adding i
            }
            show total

            try {
                remember x as 10 divided by 0
                show x
            } catch err {
                show err.kind
            } finally {
                show "done"
            }
        "#);
        assert_eq!(out, vec!["12", "DivisionByZeroError", "done"]);
    }

    #[test]
    fn executes_real_threaded_async_await() {
        let out = run(r#"
            create a function called compute with a and b {
                return (a multiplied by b) plus 2
            }
            remember result as await compute(8, 5)
            show result
        "#);
        assert_eq!(out, vec!["42"]);
    }

    #[test]
    fn async_worker_propagates_step_limit() {
        let src = r#"
            create a function called spin with n {
                remember total as 0
                repeat n times {
                    update total by adding 1
                }
                return total
            }
            show await spin(500)
        "#;
        let parsed = revo_parser::parse(src);
        assert!(parsed.diagnostics.is_empty());
        let sem = revo_semantic::analyze(&parsed.program);
        assert!(sem.is_ok());
        let cfg = InterpreterConfig {
            capabilities: Capabilities::default(),
            limits: ResourceLimits {
                max_steps: 50,
                ..ResourceLimits::default()
            },
        };
        let err = execute_captured(&parsed.program, cfg, vec![]).unwrap_err();
        assert_eq!(err.kind, "ResourceLimitError");
    }
}
