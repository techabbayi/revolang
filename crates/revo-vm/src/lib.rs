//! Stack-based Bytecode Virtual Machine for REVOLANG v0.1.

use revo_bytecode::{validate_module, BytecodeModule, Constant, OpCode};
use revo_runtime::{
    Capabilities, Environment, ExecutionGuard, ResourceLimits, RuntimeError, RuntimeErrorInfo,
    Value,
};
use revo_source::Span;
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::io::{self, BufRead, Write};
use std::rc::Rc;

/// Configuration for running a bytecode module on the REVO VM.
#[derive(Debug, Clone, Default)]
pub struct VmConfig {
    /// Host capability flags.
    pub capabilities: Capabilities,
    /// Resource limits.
    pub limits: ResourceLimits,
}

/// Summary returned after VM execution completes.
#[derive(Debug, Clone)]
pub struct VmExecutionSummary {
    /// Total bytecode instructions executed.
    pub steps: u64,
    /// Captured stdout lines (when using `execute_captured`).
    pub stdout: Vec<String>,
}

/// Execute a compiled `BytecodeModule` with live stdout/stdin.
pub fn execute(
    module: &BytecodeModule,
    config: VmConfig,
) -> Result<VmExecutionSummary, RuntimeError> {
    validate_module(module).map_err(|e| {
        RuntimeError::new("BytecodeValidationError", e.to_string(), Span::default())
    })?;
    let mut vm = Vm::new(module, config, OutputSink::Stdout, None);
    vm.run()?;
    Ok(VmExecutionSummary {
        steps: vm.guard.steps(),
        stdout: Vec::new(),
    })
}

/// Execute a compiled `BytecodeModule` with captured stdout and optional scripted stdin.
pub fn execute_captured(
    module: &BytecodeModule,
    config: VmConfig,
    stdin_lines: Vec<String>,
) -> Result<VmExecutionSummary, RuntimeError> {
    validate_module(module).map_err(|e| {
        RuntimeError::new("BytecodeValidationError", e.to_string(), Span::default())
    })?;
    let mut vm = Vm::new(
        module,
        config,
        OutputSink::Capture(Vec::new()),
        Some(stdin_lines),
    );
    vm.run()?;
    let stdout = match vm.output {
        OutputSink::Capture(lines) => lines,
        OutputSink::Stdout => Vec::new(),
    };
    Ok(VmExecutionSummary {
        steps: vm.guard.steps(),
        stdout,
    })
}

enum OutputSink {
    Stdout,
    Capture(Vec<String>),
}

#[derive(Debug, Clone)]
enum VmVal {
    Runtime(Value),
    VmFunc { func_idx: usize, env: Environment },
}

impl VmVal {
    fn as_runtime(&self) -> Value {
        match self {
            VmVal::Runtime(v) => v.clone(),
            VmVal::VmFunc { .. } => Value::Text("<function>".to_string()),
        }
    }

    fn from_runtime(v: Value) -> Self {
        VmVal::Runtime(v)
    }

    fn type_name(&self) -> &'static str {
        match self {
            VmVal::Runtime(v) => v.type_name(),
            VmVal::VmFunc { .. } => "Function",
        }
    }
}

struct CallFrame {
    func_idx: usize,
    ip: usize,
    env: Environment,
    scope_stack: Vec<Environment>,
    base_stack: usize,
}

struct ExceptionHandler {
    frame_depth: usize,
    target_ip: usize,
    stack_len: usize,
    env: Environment,
}

struct Vm<'a> {
    module: &'a BytecodeModule,
    capabilities: Capabilities,
    guard: ExecutionGuard,
    output: OutputSink,
    stdin_lines: Option<VecDeque<String>>,
    stack: Vec<VmVal>,
    frames: Vec<CallFrame>,
    handlers: Vec<ExceptionHandler>,
    /// Separate registry mapping synthetic function keys to `(func_idx, env)` so closures
    /// stored inside `Environment` round-trip faithfully.
    func_registry: BTreeMap<String, (usize, Environment)>,
    next_func_id: u64,
}

impl<'a> Vm<'a> {
    fn new(
        module: &'a BytecodeModule,
        config: VmConfig,
        output: OutputSink,
        stdin_lines: Option<Vec<String>>,
    ) -> Self {
        let root_env = Environment::new_root();
        for &name in revo_stdlib::STDLIB_FUNCTIONS {
            root_env.define(name, Value::Builtin(name), false);
        }
        Self {
            module,
            capabilities: config.capabilities,
            guard: ExecutionGuard::new(config.limits),
            output,
            stdin_lines: stdin_lines.map(Into::into),
            stack: Vec::with_capacity(64),
            frames: vec![CallFrame {
                func_idx: 0,
                ip: 0,
                env: root_env,
                scope_stack: Vec::new(),
                base_stack: 0,
            }],
            handlers: Vec::new(),
            func_registry: BTreeMap::new(),
            next_func_id: 0,
        }
    }

    fn run(&mut self) -> Result<(), RuntimeError> {
        loop {
            let (func_idx, ip) = match self.frames.last() {
                Some(f) => (f.func_idx, f.ip),
                None => return Ok(()),
            };
            let func = &self.module.functions[func_idx];
            if ip >= func.code.len() {
                self.frames.pop();
                continue;
            }
            let inst = func.code[ip].clone();
            if let Some(frame) = self.frames.last_mut() {
                frame.ip += 1;
            }
            self.guard.tick(inst.span)?;
            if let Err(err) = self.step(inst.op, inst.span) {
                if !self.unwind_exception(err.clone()) {
                    return Err(err);
                }
            }
            if self.frames.is_empty() {
                return Ok(());
            }
        }
    }

    fn unwind_exception(&mut self, err: RuntimeError) -> bool {
        if let Some(handler) = self.handlers.pop() {
            while self.frames.len() > handler.frame_depth {
                self.frames.pop();
                self.guard.leave_call();
            }
            self.stack.truncate(handler.stack_len);
            if let Some(frame) = self.frames.last_mut() {
                frame.ip = handler.target_ip;
                frame.env = handler.env;
            }
            self.stack.push(VmVal::Runtime(err.to_value()));
            true
        } else {
            false
        }
    }

    fn cur_env(&self) -> Environment {
        self.frames.last().expect("frame exists").env.clone()
    }

    fn pop(&mut self, span: Span) -> Result<VmVal, RuntimeError> {
        self.stack
            .pop()
            .ok_or_else(|| RuntimeError::new("VmStackError", "operand stack underflow", span))
    }

    fn pop_val(&mut self, span: Span) -> Result<Value, RuntimeError> {
        Ok(self.pop(span)?.as_runtime())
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
            OutputSink::Stdout => println!("{line}"),
            OutputSink::Capture(buf) => buf.push(line),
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
        if let Some(q) = &mut self.stdin_lines {
            return Ok(q.pop_front().unwrap_or_default());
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

    fn wrap_vm_func(&mut self, func_idx: usize, env: Environment) -> Value {
        let id = self.next_func_id;
        self.next_func_id += 1;
        let marker = format!("__revo_vm_fn_{id}");
        self.func_registry.insert(marker.clone(), (func_idx, env));
        Value::Error(RuntimeErrorInfo {
            kind: "__vm_fn__".to_string(),
            message: marker,
        })
    }

    fn unwrap_vm_func(&self, v: &Value) -> Option<(usize, Environment)> {
        match v {
            Value::Error(info) if info.kind == "__vm_fn__" => {
                self.func_registry.get(&info.message).cloned()
            }
            _ => None,
        }
    }

    fn step(&mut self, op: OpCode, span: Span) -> Result<(), RuntimeError> {
        match op {
            OpCode::LoadConst(idx) => {
                let c = self.module.constants[idx].clone();
                let v = match c {
                    Constant::Integer(n) => Value::Integer(n),
                    Constant::Number(n) => Value::Number(n),
                    Constant::Text(s) => Value::Text(s),
                    Constant::Char(ch) => Value::Char(ch),
                    Constant::Boolean(b) => Value::Boolean(b),
                    Constant::Null => Value::Null,
                };
                self.stack.push(VmVal::Runtime(v));
            }
            OpCode::LoadVar(name) => {
                let env = self.cur_env();
                let val = env.get(&name).ok_or_else(|| {
                    RuntimeError::new("NameError", format!("undeclared identifier `{name}`"), span)
                })?;
                if let Some((fidx, fenv)) = self.unwrap_vm_func(&val) {
                    self.stack.push(VmVal::VmFunc {
                        func_idx: fidx,
                        env: fenv,
                    });
                } else {
                    self.stack.push(VmVal::Runtime(val));
                }
            }
            OpCode::DefineVar { name, mutable } => {
                let raw = self.pop(span)?;
                let val = match raw {
                    VmVal::Runtime(v) => v,
                    VmVal::VmFunc { func_idx, env } => self.wrap_vm_func(func_idx, env),
                };
                self.cur_env().define(name, val, mutable);
            }
            OpCode::StoreVar(name) => {
                let raw = self.pop(span)?;
                let val = match raw {
                    VmVal::Runtime(v) => v,
                    VmVal::VmFunc { func_idx, env } => self.wrap_vm_func(func_idx, env),
                };
                self.cur_env().assign(&name, val, span)?;
            }
            OpCode::Pop => {
                let _ = self.pop(span)?;
            }
            OpCode::Dup => {
                let top = self.stack.last().cloned().ok_or_else(|| {
                    RuntimeError::new("VmStackError", "stack underflow on dup", span)
                })?;
                self.stack.push(top);
            }
            OpCode::Neg => {
                let v = self.pop_val(span)?;
                let out = match v {
                    Value::Integer(n) => n.checked_neg().map(Value::Integer).ok_or_else(|| {
                        RuntimeError::new("OverflowError", "integer negation overflowed", span)
                    })?,
                    Value::Number(n) => Value::Number(-n),
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("cannot negate `{}`", other.type_name()),
                            span,
                        ))
                    }
                };
                self.stack.push(VmVal::Runtime(out));
            }
            OpCode::Not => {
                let v = self.pop_val(span)?;
                match v {
                    Value::Boolean(b) => self.stack.push(VmVal::Runtime(Value::Boolean(!b))),
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("`not` expects Boolean, got `{}`", other.type_name()),
                            span,
                        ))
                    }
                }
            }
            OpCode::Add => self.bin_op(span, |a, b| match (a, b) {
                (Value::Integer(x), Value::Integer(y)) => {
                    x.checked_add(y).map(Value::Integer).ok_or_else(|| {
                        RuntimeError::new("OverflowError", "integer addition overflowed", span)
                    })
                }
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number(x + y)),
                (Value::Text(x), Value::Text(y)) => Ok(Value::Text(format!("{x}{y}"))),
                (x, y) => Err(RuntimeError::new(
                    "TypeError",
                    format!("cannot add `{}` and `{}`", x.type_name(), y.type_name()),
                    span,
                )),
            })?,
            OpCode::Sub => self.bin_op(span, |a, b| match (a, b) {
                (Value::Integer(x), Value::Integer(y)) => {
                    x.checked_sub(y).map(Value::Integer).ok_or_else(|| {
                        RuntimeError::new("OverflowError", "integer subtraction overflowed", span)
                    })
                }
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number(x - y)),
                (x, y) => Err(RuntimeError::new(
                    "TypeError",
                    format!(
                        "cannot subtract `{}` and `{}`",
                        x.type_name(),
                        y.type_name()
                    ),
                    span,
                )),
            })?,
            OpCode::Mul => self.bin_op(span, |a, b| match (a, b) {
                (Value::Integer(x), Value::Integer(y)) => {
                    x.checked_mul(y).map(Value::Integer).ok_or_else(|| {
                        RuntimeError::new(
                            "OverflowError",
                            "integer multiplication overflowed",
                            span,
                        )
                    })
                }
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number(x * y)),
                (x, y) => Err(RuntimeError::new(
                    "TypeError",
                    format!(
                        "cannot multiply `{}` and `{}`",
                        x.type_name(),
                        y.type_name()
                    ),
                    span,
                )),
            })?,
            OpCode::Div => self.bin_op(span, |a, b| match (a, b) {
                (Value::Integer(_), Value::Integer(0)) => Err(RuntimeError::new(
                    "DivisionByZeroError",
                    "division by zero",
                    span,
                )),
                (Value::Integer(x), Value::Integer(y)) => {
                    x.checked_div(y).map(Value::Integer).ok_or_else(|| {
                        RuntimeError::new("OverflowError", "integer division overflowed", span)
                    })
                }
                (Value::Number(_), Value::Number(0.0)) => Err(RuntimeError::new(
                    "DivisionByZeroError",
                    "division by zero",
                    span,
                )),
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number(x / y)),
                (x, y) => Err(RuntimeError::new(
                    "TypeError",
                    format!("cannot divide `{}` and `{}`", x.type_name(), y.type_name()),
                    span,
                )),
            })?,
            OpCode::Rem => self.bin_op(span, |a, b| match (a, b) {
                (Value::Integer(_), Value::Integer(0)) => Err(RuntimeError::new(
                    "DivisionByZeroError",
                    "remainder by zero",
                    span,
                )),
                (Value::Integer(x), Value::Integer(y)) => {
                    x.checked_rem(y).map(Value::Integer).ok_or_else(|| {
                        RuntimeError::new("OverflowError", "integer remainder overflowed", span)
                    })
                }
                (Value::Number(_), Value::Number(0.0)) => Err(RuntimeError::new(
                    "DivisionByZeroError",
                    "remainder by zero",
                    span,
                )),
                (Value::Number(x), Value::Number(y)) => Ok(Value::Number(x % y)),
                (x, y) => Err(RuntimeError::new(
                    "TypeError",
                    format!(
                        "cannot compute remainder of `{}` and `{}`",
                        x.type_name(),
                        y.type_name()
                    ),
                    span,
                )),
            })?,
            OpCode::Eq => self.bin_op(span, |a, b| Ok(Value::Boolean(a.equals(&b))))?,
            OpCode::NotEq => self.bin_op(span, |a, b| Ok(Value::Boolean(!a.equals(&b))))?,
            OpCode::Lt => self.cmp_op(span, |o| o == std::cmp::Ordering::Less)?,
            OpCode::LtEq => self.cmp_op(span, |o| {
                matches!(o, std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
            })?,
            OpCode::Gt => self.cmp_op(span, |o| o == std::cmp::Ordering::Greater)?,
            OpCode::GtEq => self.cmp_op(span, |o| {
                matches!(o, std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
            })?,
            OpCode::Jump(target) => {
                if let Some(f) = self.frames.last_mut() {
                    f.ip = target;
                }
            }
            OpCode::JumpIfFalse(target) => {
                let v = self.pop_val(span)?;
                match v {
                    Value::Boolean(false) => {
                        if let Some(f) = self.frames.last_mut() {
                            f.ip = target;
                        }
                    }
                    Value::Boolean(true) => {}
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("expected Boolean, got `{}`", other.type_name()),
                            span,
                        ))
                    }
                }
            }
            OpCode::JumpIfTrue(target) => {
                let v = self.pop_val(span)?;
                match v {
                    Value::Boolean(true) => {
                        if let Some(f) = self.frames.last_mut() {
                            f.ip = target;
                        }
                    }
                    Value::Boolean(false) => {}
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("expected Boolean, got `{}`", other.type_name()),
                            span,
                        ))
                    }
                }
            }
            OpCode::BuildList(n) => {
                let start = self.stack.len().saturating_sub(n);
                let items: Vec<Value> = self.stack.drain(start..).map(|v| v.as_runtime()).collect();
                self.guard.charge_heap(
                    items.len().saturating_mul(std::mem::size_of::<Value>()),
                    span,
                )?;
                self.stack
                    .push(VmVal::Runtime(Value::List(Rc::new(RefCell::new(items)))));
            }
            OpCode::BuildMap(n) => {
                let mut pairs = Vec::with_capacity(n);
                for _ in 0..n {
                    let v = self.pop_val(span)?;
                    let k = self.pop_val(span)?.to_string();
                    pairs.push((k, v));
                }
                pairs.reverse();
                let mut map = BTreeMap::new();
                for (k, v) in pairs {
                    map.insert(k, v);
                }
                self.guard.charge_heap(map.len().saturating_mul(64), span)?;
                self.stack
                    .push(VmVal::Runtime(Value::Map(Rc::new(RefCell::new(map)))));
            }
            OpCode::GetIndex => {
                let idx = self.pop_val(span)?;
                let target = self.pop_val(span)?;
                let val = match (target, idx) {
                    (Value::List(list), Value::Integer(i)) => {
                        let items = list.borrow();
                        let len = items.len() as i64;
                        if i < 0 || i >= len {
                            return Err(RuntimeError::new(
                                "IndexError",
                                format!("index {i} out of bounds for list of length {len}"),
                                span,
                            ));
                        }
                        items[i as usize].clone()
                    }
                    (Value::Map(map), key) => map
                        .borrow()
                        .get(&key.to_string())
                        .cloned()
                        .unwrap_or(Value::Null),
                    (Value::Text(s), Value::Integer(i)) => {
                        if i < 0 {
                            return Err(RuntimeError::new(
                                "IndexError",
                                "negative text index",
                                span,
                            ));
                        }
                        s.chars().nth(i as usize).map(Value::Char).ok_or_else(|| {
                            RuntimeError::new(
                                "IndexError",
                                format!("index {i} out of bounds"),
                                span,
                            )
                        })?
                    }
                    (other, _) => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("cannot index `{}`", other.type_name()),
                            span,
                        ))
                    }
                };
                self.stack.push(VmVal::from_runtime(val));
            }
            OpCode::SetIndex => {
                let val = self.pop_val(span)?;
                let idx = self.pop_val(span)?;
                let target = self.pop_val(span)?;
                match (target, idx) {
                    (Value::List(list), Value::Integer(i)) => {
                        let mut items = list.borrow_mut();
                        let len = items.len() as i64;
                        if i < 0 || i >= len {
                            return Err(RuntimeError::new(
                                "IndexError",
                                "index out of bounds",
                                span,
                            ));
                        }
                        items[i as usize] = val;
                    }
                    (Value::Map(map), key) => {
                        map.borrow_mut().insert(key.to_string(), val);
                    }
                    (other, _) => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("cannot index-assign `{}`", other.type_name()),
                            span,
                        ))
                    }
                }
            }
            OpCode::GetMember(field) => {
                let target = self.pop_val(span)?;
                let val = match target {
                    Value::Error(info) => match field.as_str() {
                        "message" => Value::Text(info.message),
                        "kind" => Value::Text(info.kind),
                        other => {
                            return Err(RuntimeError::new(
                                "AttributeError",
                                format!("Error has no field `{other}`"),
                                span,
                            ))
                        }
                    },
                    Value::Map(map) => map.borrow().get(&field).cloned().unwrap_or(Value::Null),
                    Value::Object { class_name, fields } => {
                        let found = fields.borrow().get(&field).cloned();
                        if let Some(v) = found {
                            v
                        } else if let Some(method_idx) = self.lookup_method(&class_name, &field) {
                            let bound_env = self.frames[0].env.child();
                            bound_env.define("this", Value::Object { class_name, fields }, false);
                            self.stack.push(VmVal::VmFunc {
                                func_idx: method_idx,
                                env: bound_env,
                            });
                            return Ok(());
                        } else {
                            return Err(RuntimeError::new(
                                "AttributeError",
                                format!("class `{class_name}` has no field or method `{field}`"),
                                span,
                            ));
                        }
                    }
                    other => {
                        return Err(RuntimeError::new(
                            "AttributeError",
                            format!("type `{}` has no field `{field}`", other.type_name()),
                            span,
                        ))
                    }
                };
                self.stack.push(VmVal::Runtime(val));
            }
            OpCode::SetMember(field) => {
                let val = self.pop_val(span)?;
                let target = self.pop_val(span)?;
                match target {
                    Value::Map(map) => {
                        map.borrow_mut().insert(field, val);
                    }
                    Value::Object { fields, .. } => {
                        fields.borrow_mut().insert(field, val);
                    }
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("cannot assign field `{field}` on `{}`", other.type_name()),
                            span,
                        ))
                    }
                }
            }
            OpCode::LoadFunc(func_idx) => {
                let env = self.cur_env();
                self.stack.push(VmVal::VmFunc { func_idx, env });
            }
            OpCode::Call(argc) => {
                let arg_start = self.stack.len().saturating_sub(argc);
                let args: Vec<VmVal> = self.stack.drain(arg_start..).collect();
                let callee = self.pop(span)?;
                match callee {
                    VmVal::VmFunc { func_idx, env } => {
                        self.guard.enter_call(span)?;
                        let chunk = &self.module.functions[func_idx];
                        if args.len() != chunk.params.len() {
                            self.guard.leave_call();
                            return Err(RuntimeError::new(
                                "ArgumentError",
                                format!(
                                    "function `{}` expects {} argument(s), got {}",
                                    chunk.name,
                                    chunk.params.len(),
                                    args.len()
                                ),
                                span,
                            ));
                        }
                        let call_env = env.child();
                        for (pname, aval) in chunk.params.iter().zip(args) {
                            let rv = match aval {
                                VmVal::Runtime(v) => v,
                                VmVal::VmFunc { func_idx, env } => self.wrap_vm_func(func_idx, env),
                            };
                            call_env.define(pname.clone(), rv, true);
                        }
                        self.frames.push(CallFrame {
                            func_idx,
                            ip: 0,
                            env: call_env,
                            scope_stack: Vec::new(),
                            base_stack: self.stack.len(),
                        });
                    }
                    VmVal::Runtime(Value::Builtin(name)) => {
                        let rargs: Vec<Value> = args.into_iter().map(|a| a.as_runtime()).collect();
                        let res = revo_stdlib::call_stdlib(name, rargs, &self.capabilities, span)?;
                        self.stack.push(VmVal::Runtime(res));
                    }
                    other => {
                        return Err(RuntimeError::new(
                            "TypeError",
                            format!("value of type `{}` is not callable", other.type_name()),
                            span,
                        ))
                    }
                }
            }
            OpCode::Return => {
                let ret = self.pop(span)?;
                let finished = self.frames.pop().ok_or_else(|| {
                    RuntimeError::new("ControlFlowError", "return with empty call stack", span)
                })?;
                self.guard.leave_call();
                self.stack.truncate(finished.base_stack);
                if !self.frames.is_empty() {
                    self.stack.push(ret);
                }
            }
            OpCode::Show => {
                let v = self.pop_val(span)?;
                self.emit_line(v.to_string(), span)?;
            }
            OpCode::Ask(target) => {
                let prompt = self.pop_val(span)?.to_string();
                let line = self.read_line(&prompt, span)?;
                let env = self.cur_env();
                if env.get(&target).is_some() {
                    env.assign(&target, Value::Text(line), span)?;
                } else {
                    env.define(target, Value::Text(line), true);
                }
            }
            OpCode::PushHandler { target_ip } => {
                self.handlers.push(ExceptionHandler {
                    frame_depth: self.frames.len(),
                    target_ip,
                    stack_len: self.stack.len(),
                    env: self.cur_env(),
                });
            }
            OpCode::PopHandler => {
                self.handlers.pop();
            }
            OpCode::Throw => {
                let val = self.pop_val(span)?;
                let err = match val {
                    Value::Error(info) => RuntimeError::new(info.kind, info.message, span),
                    other => RuntimeError::new("UserError", other.to_string(), span),
                };
                return Err(err);
            }
            OpCode::LoadThis => {
                let env = self.cur_env();
                let val = env.get("this").ok_or_else(|| {
                    RuntimeError::new("NameError", "`this` is not bound in this scope", span)
                })?;
                self.stack.push(VmVal::Runtime(val));
            }
            OpCode::NewObject { class_name, argc } => {
                let arg_start = self.stack.len().saturating_sub(argc);
                let ctor_args: Vec<VmVal> = self.stack.drain(arg_start..).collect();
                let chain = self.class_chain(&class_name, span)?;
                let mut fields_map = BTreeMap::new();
                for cname in chain.iter().rev() {
                    let cls = self
                        .module
                        .classes
                        .iter()
                        .find(|c| c.name == *cname)
                        .expect("class verified");
                    for (fname, init_fidx) in &cls.fields {
                        let v = self.eval_zero_arg_func(*init_fidx, span)?;
                        fields_map.insert(fname.clone(), v);
                    }
                }
                let obj = Value::Object {
                    class_name: class_name.clone(),
                    fields: Rc::new(RefCell::new(fields_map)),
                };
                if let Some(ctor_idx) = self.lookup_constructor(&class_name) {
                    let bound_env = self.frames[0].env.child();
                    bound_env.define("this", obj.clone(), false);
                    let chunk = &self.module.functions[ctor_idx];
                    if ctor_args.len() != chunk.params.len() {
                        return Err(RuntimeError::new(
                            "ArgumentError",
                            format!(
                                "constructor `{class_name}` expects {} argument(s), got {}",
                                chunk.params.len(),
                                ctor_args.len()
                            ),
                            span,
                        ));
                    }
                    for (pname, aval) in chunk.params.iter().zip(ctor_args) {
                        let rv = match aval {
                            VmVal::Runtime(v) => v,
                            VmVal::VmFunc { func_idx, env } => self.wrap_vm_func(func_idx, env),
                        };
                        bound_env.define(pname.clone(), rv, true);
                    }
                    self.run_subframe(ctor_idx, bound_env)?;
                }
                self.stack.push(VmVal::Runtime(obj));
            }
            OpCode::EnterScope => {
                if let Some(f) = self.frames.last_mut() {
                    let prev = f.env.clone();
                    let child = prev.child();
                    f.scope_stack.push(prev);
                    f.env = child;
                }
            }
            OpCode::ExitScope => {
                if let Some(f) = self.frames.last_mut() {
                    if let Some(prev) = f.scope_stack.pop() {
                        f.env = prev;
                    }
                }
            }
            OpCode::Halt => {
                self.frames.clear();
            }
        }
        Ok(())
    }

    fn class_chain(&self, start: &str, span: Span) -> Result<Vec<String>, RuntimeError> {
        let mut chain = Vec::new();
        let mut cur = Some(start.to_string());
        while let Some(name) = cur {
            let cls = self
                .module
                .classes
                .iter()
                .find(|c| c.name == name)
                .ok_or_else(|| {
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
            cur = cls.parent.clone();
        }
        Ok(chain)
    }

    fn lookup_method(&self, class_name: &str, method_name: &str) -> Option<usize> {
        let mut cur = Some(class_name);
        while let Some(name) = cur {
            let cls = self.module.classes.iter().find(|c| c.name == name)?;
            if let Some((_, fidx)) = cls.methods.iter().find(|(m, _)| m == method_name) {
                return Some(*fidx);
            }
            cur = cls.parent.as_deref();
        }
        None
    }

    fn lookup_constructor(&self, class_name: &str) -> Option<usize> {
        let mut cur = Some(class_name);
        while let Some(name) = cur {
            let cls = self.module.classes.iter().find(|c| c.name == name)?;
            if let Some(cidx) = cls.constructor {
                return Some(cidx);
            }
            cur = cls.parent.as_deref();
        }
        None
    }

    fn eval_zero_arg_func(&mut self, func_idx: usize, _span: Span) -> Result<Value, RuntimeError> {
        let env = self.frames[0].env.child();
        let ret = self.run_subframe(func_idx, env)?;
        Ok(ret.as_runtime())
    }

    fn run_subframe(&mut self, func_idx: usize, env: Environment) -> Result<VmVal, RuntimeError> {
        let target_depth = self.frames.len();
        let saved_stack_len = self.stack.len();
        self.frames.push(CallFrame {
            func_idx,
            ip: 0,
            env,
            scope_stack: Vec::new(),
            base_stack: saved_stack_len,
        });
        while self.frames.len() > target_depth {
            let (fidx, ip) = match self.frames.last() {
                Some(f) => (f.func_idx, f.ip),
                None => break,
            };
            let func = &self.module.functions[fidx];
            if ip >= func.code.len() {
                self.frames.pop();
                break;
            }
            let inst = func.code[ip].clone();
            if let Some(f) = self.frames.last_mut() {
                f.ip += 1;
            }
            self.guard.tick(inst.span)?;
            self.step(inst.op, inst.span)?;
        }
        if self.stack.len() > saved_stack_len {
            Ok(self.stack.pop().expect("len checked"))
        } else {
            Ok(VmVal::Runtime(Value::Null))
        }
    }

    fn bin_op<F>(&mut self, span: Span, f: F) -> Result<(), RuntimeError>
    where
        F: FnOnce(Value, Value) -> Result<Value, RuntimeError>,
    {
        let r = self.pop_val(span)?;
        let l = self.pop_val(span)?;
        let res = f(l, r)?;
        self.stack.push(VmVal::Runtime(res));
        Ok(())
    }

    fn cmp_op<F>(&mut self, span: Span, pred: F) -> Result<(), RuntimeError>
    where
        F: FnOnce(std::cmp::Ordering) -> bool,
    {
        let r = self.pop_val(span)?;
        let l = self.pop_val(span)?;
        let ord = match (&l, &r) {
            (Value::Integer(a), Value::Integer(b)) => a.partial_cmp(b),
            (Value::Number(a), Value::Number(b)) => a.partial_cmp(b),
            (Value::Text(a), Value::Text(b)) => a.partial_cmp(b),
            (Value::Char(a), Value::Char(b)) => a.partial_cmp(b),
            _ => {
                return Err(RuntimeError::new(
                    "TypeError",
                    format!("cannot compare `{}` and `{}`", l.type_name(), r.type_name()),
                    span,
                ))
            }
        };
        let res = ord.is_some_and(pred);
        self.stack.push(VmVal::Runtime(Value::Boolean(res)));
        Ok(())
    }
}
