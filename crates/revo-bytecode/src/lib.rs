//! Bytecode instruction set, AST-to-bytecode compiler, and validator for REVOLANG v0.1.

use revo_ast::{AssignTarget, BinOp, Block, Expr, ExprKind, MutationOp, Program, Stmt, UnaryOp};
use revo_source::Span;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Constant pool entry inside a compiled bytecode module.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Constant {
    /// 64-bit signed integer.
    Integer(i64),
    /// 64-bit floating-point number.
    Number(f64),
    /// UTF-8 string.
    Text(String),
    /// Unicode scalar character.
    Char(char),
    /// Boolean value.
    Boolean(bool),
    /// Explicit null.
    Null,
}

/// Stack-based VM opcodes for REVOLANG v0.1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OpCode {
    /// Push constant from pool onto stack.
    LoadConst(usize),
    /// Push variable value by name (resolves local then global frames).
    LoadVar(String),
    /// Define a new binding in the current frame (`name`, `mutable`).
    DefineVar {
        /// Binding name.
        name: String,
        /// `true` for `remember`, `false` for `define`.
        mutable: bool,
    },
    /// Assign top-of-stack to an existing mutable binding.
    StoreVar(String),
    /// Pop and discard top-of-stack.
    Pop,
    /// Duplicate top-of-stack.
    Dup,

    /// Negate top numeric value.
    Neg,
    /// Logical NOT of top boolean.
    Not,
    /// Binary add / concatenate.
    Add,
    /// Binary subtract.
    Sub,
    /// Binary multiply.
    Mul,
    /// Binary divide.
    Div,
    /// Binary remainder.
    Rem,
    /// Equality `==`.
    Eq,
    /// Inequality `!=`.
    NotEq,
    /// Less than `<`.
    Lt,
    /// Less than or equal `<=`.
    LtEq,
    /// Greater than `>`.
    Gt,
    /// Greater than or equal `>=`.
    GtEq,

    /// Unconditional jump to instruction index.
    Jump(usize),
    /// Pop bool; jump to target if `false`.
    JumpIfFalse(usize),
    /// Pop bool; jump to target if `true`.
    JumpIfTrue(usize),

    /// Construct list from top `n` stack items.
    BuildList(usize),
    /// Construct map from top `n` `(key, value)` pairs.
    BuildMap(usize),
    /// Pop index, pop target; push `target[index]`.
    GetIndex,
    /// Pop value, pop index, pop target; mutate `target[index] = value`.
    SetIndex,
    /// Pop target; push `target.field`.
    GetMember(String),
    /// Pop value, pop target; mutate `target.field = value`.
    SetMember(String),

    /// Push a compiled function object by function table index.
    LoadFunc(usize),
    /// Call callee with `argc` positional arguments on stack.
    Call(usize),
    /// Return top-of-stack value from current function.
    Return,

    /// Pop top-of-stack and emit to stdout.
    Show,
    /// Pop prompt text, read stdin line, bind/assign to variable name.
    Ask(String),

    /// Push an exception handler frame jumping to `catch_ip` on throw.
    PushHandler {
        /// Instruction index of catch handler (or finally cleanup).
        target_ip: usize,
    },
    /// Pop the innermost exception handler frame.
    PopHandler,
    /// Pop top-of-stack and throw it as a runtime error.
    Throw,

    /// Push current instance `this`.
    LoadThis,
    /// Instantiate a class (`class_name`, `argc` constructor arguments on stack).
    NewObject {
        /// Target class name.
        class_name: String,
        /// Number of constructor arguments on stack.
        argc: usize,
    },

    /// Enter a child lexical scope.
    EnterScope,
    /// Exit the current lexical scope.
    ExitScope,

    /// Terminate execution.
    Halt,
}

/// A single bytecode instruction paired with its source span.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instruction {
    /// Operation code.
    pub op: OpCode,
    /// Originating source span for diagnostics.
    pub span: Span,
}

/// A compiled function chunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionChunk {
    /// Function name (`<main>` for top-level script).
    pub name: String,
    /// Parameter names in declaration order.
    pub params: Vec<String>,
    /// Instruction stream.
    pub code: Vec<Instruction>,
}

/// Compiled class metadata stored in a `BytecodeModule`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassChunk {
    /// Class name.
    pub name: String,
    /// Optional superclass name.
    pub parent: Option<String>,
    /// Field names paired with initializer function indices (0-arg thunk returning default value).
    pub fields: Vec<(String, usize)>,
    /// Optional constructor function index.
    pub constructor: Option<usize>,
    /// Map of method name -> function index.
    pub methods: Vec<(String, usize)>,
}

/// A complete compiled REVOLANG bytecode module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BytecodeModule {
    /// Shared constant pool.
    pub constants: Vec<Constant>,
    /// Function chunks; index 0 is always `<main>`.
    pub functions: Vec<FunctionChunk>,
    /// Compiled class definitions.
    pub classes: Vec<ClassChunk>,
}

/// Errors produced during bytecode compilation or validation.
#[derive(Debug, Clone, Error)]
pub enum BytecodeError {
    /// Invalid jump target during validation.
    #[error("invalid jump target {target} in function `{func}` (code len {len})")]
    InvalidJump {
        /// Function name.
        func: String,
        /// Bad target index.
        target: usize,
        /// Function code length.
        len: usize,
    },
    /// Invalid constant pool index during validation.
    #[error("invalid constant index {idx} in function `{func}` (pool len {len})")]
    InvalidConstant {
        /// Function name.
        func: String,
        /// Bad constant index.
        idx: usize,
        /// Constant pool length.
        len: usize,
    },
    /// Invalid function index during validation.
    #[error("invalid function index {idx} in function `{func}` (table len {len})")]
    InvalidFunction {
        /// Function name.
        func: String,
        /// Bad function index.
        idx: usize,
        /// Function table length.
        len: usize,
    },
    /// Empty module (missing `<main>`).
    #[error("bytecode module is missing `<main>` entry chunk")]
    MissingMain,
}

/// Compile a validated AST `Program` into a `BytecodeModule`.
pub fn compile_program(program: &Program) -> BytecodeModule {
    let mut compiler = Compiler {
        constants: Vec::new(),
        functions: Vec::new(),
        classes: Vec::new(),
    };
    let main_idx = compiler.new_function("<main>".to_string(), Vec::new());

    // Pre-compile top-level functions and classes so forward/mutual recursion works identically to the interpreter.
    let mut func_indices = Vec::new();
    for stmt in &program.statements {
        let actual = match stmt {
            Stmt::Export { decl, .. } => decl.as_ref(),
            other => other,
        };
        match actual {
            Stmt::FuncDecl {
                name,
                params,
                body,
                span,
                ..
            } => {
                let pnames: Vec<String> = params.iter().map(|p| p.name.name.clone()).collect();
                let fidx = compiler.new_function(name.name.clone(), pnames);
                compiler.emit(main_idx, OpCode::LoadFunc(fidx), *span);
                compiler.emit(
                    main_idx,
                    OpCode::DefineVar {
                        name: name.name.clone(),
                        mutable: false,
                    },
                    *span,
                );
                func_indices.push((fidx, body));
            }
            Stmt::ClassDecl {
                name,
                parent,
                fields,
                constructor,
                methods,
                ..
            } => {
                let mut field_entries = Vec::with_capacity(fields.len());
                for f in fields {
                    let fidx = compiler
                        .new_function(format!("{}::init_{}", name.name, f.name.name), Vec::new());
                    compiler.compile_expr(fidx, &f.default);
                    compiler.emit(fidx, OpCode::Return, f.span);
                    field_entries.push((f.name.name.clone(), fidx));
                }
                let ctor_idx = constructor.as_ref().map(|c| {
                    let pnames: Vec<String> =
                        c.params.iter().map(|p| p.name.name.clone()).collect();
                    let fidx = compiler.new_function(format!("{}.constructor", name.name), pnames);
                    let mut c_loops = Vec::new();
                    for s in &c.body.statements {
                        compiler.compile_stmt(fidx, s, &mut c_loops);
                    }
                    let null_idx = compiler.add_const(Constant::Null);
                    compiler.emit(fidx, OpCode::LoadConst(null_idx), c.body.span);
                    compiler.emit(fidx, OpCode::Return, c.body.span);
                    fidx
                });
                let mut method_entries = Vec::with_capacity(methods.len());
                for m in methods {
                    let pnames: Vec<String> =
                        m.params.iter().map(|p| p.name.name.clone()).collect();
                    let fidx =
                        compiler.new_function(format!("{}.{}", name.name, m.name.name), pnames);
                    let mut m_loops = Vec::new();
                    for s in &m.body.statements {
                        compiler.compile_stmt(fidx, s, &mut m_loops);
                    }
                    let null_idx = compiler.add_const(Constant::Null);
                    compiler.emit(fidx, OpCode::LoadConst(null_idx), m.body.span);
                    compiler.emit(fidx, OpCode::Return, m.body.span);
                    method_entries.push((m.name.name.clone(), fidx));
                }
                compiler.classes.push(ClassChunk {
                    name: name.name.clone(),
                    parent: parent.as_ref().map(|p| p.name.clone()),
                    fields: field_entries,
                    constructor: ctor_idx,
                    methods: method_entries,
                });
            }
            _ => {}
        }
    }

    for (fidx, body) in func_indices {
        let mut loop_stack = Vec::new();
        for stmt in &body.statements {
            compiler.compile_stmt(fidx, stmt, &mut loop_stack);
        }
        let null_idx = compiler.add_const(Constant::Null);
        compiler.emit(fidx, OpCode::LoadConst(null_idx), body.span);
        compiler.emit(fidx, OpCode::Return, body.span);
    }

    let mut main_loops = Vec::new();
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
        compiler.compile_stmt(main_idx, actual, &mut main_loops);
    }
    compiler.emit(main_idx, OpCode::Halt, program.span);

    BytecodeModule {
        constants: compiler.constants,
        functions: compiler.functions,
        classes: compiler.classes,
    }
}

/// Validate structural integrity of a `BytecodeModule` before execution.
pub fn validate_module(module: &BytecodeModule) -> Result<(), BytecodeError> {
    if module.functions.is_empty() {
        return Err(BytecodeError::MissingMain);
    }
    let const_len = module.constants.len();
    let func_len = module.functions.len();

    for func in &module.functions {
        let code_len = func.code.len();
        for inst in &func.code {
            match inst.op {
                OpCode::LoadConst(idx) if idx >= const_len => {
                    return Err(BytecodeError::InvalidConstant {
                        func: func.name.clone(),
                        idx,
                        len: const_len,
                    });
                }
                OpCode::LoadFunc(idx) if idx >= func_len => {
                    return Err(BytecodeError::InvalidFunction {
                        func: func.name.clone(),
                        idx,
                        len: func_len,
                    });
                }
                OpCode::Jump(target)
                | OpCode::JumpIfFalse(target)
                | OpCode::JumpIfTrue(target)
                | OpCode::PushHandler { target_ip: target }
                    if target > code_len =>
                {
                    return Err(BytecodeError::InvalidJump {
                        func: func.name.clone(),
                        target,
                        len: code_len,
                    });
                }
                _ => {}
            }
        }
    }
    Ok(())
}

struct LoopCtx {
    break_patches: Vec<usize>,
    continue_patches: Vec<usize>,
}

struct Compiler {
    constants: Vec<Constant>,
    functions: Vec<FunctionChunk>,
    classes: Vec<ClassChunk>,
}

impl Compiler {
    fn new_function(&mut self, name: String, params: Vec<String>) -> usize {
        let idx = self.functions.len();
        self.functions.push(FunctionChunk {
            name,
            params,
            code: Vec::new(),
        });
        idx
    }

    fn add_const(&mut self, c: Constant) -> usize {
        if let Some(pos) = self.constants.iter().position(|existing| existing == &c) {
            return pos;
        }
        let idx = self.constants.len();
        self.constants.push(c);
        idx
    }

    fn emit(&mut self, fidx: usize, op: OpCode, span: Span) -> usize {
        let code = &mut self.functions[fidx].code;
        let pos = code.len();
        code.push(Instruction { op, span });
        pos
    }

    fn patch_jump(&mut self, fidx: usize, inst_pos: usize, target: usize) {
        let inst = &mut self.functions[fidx].code[inst_pos];
        match &mut inst.op {
            OpCode::Jump(t)
            | OpCode::JumpIfFalse(t)
            | OpCode::JumpIfTrue(t)
            | OpCode::PushHandler { target_ip: t } => {
                *t = target;
            }
            _ => unreachable!("attempted to patch non-jump instruction"),
        }
    }

    fn current_ip(&self, fidx: usize) -> usize {
        self.functions[fidx].code.len()
    }

    fn compile_block(&mut self, fidx: usize, block: &Block, loops: &mut Vec<LoopCtx>) {
        self.emit(fidx, OpCode::EnterScope, block.span);
        for stmt in &block.statements {
            self.compile_stmt(fidx, stmt, loops);
        }
        self.emit(fidx, OpCode::ExitScope, block.span);
    }

    fn compile_stmt(&mut self, fidx: usize, stmt: &Stmt, loops: &mut Vec<LoopCtx>) {
        match stmt {
            Stmt::VarDecl {
                name, value, span, ..
            } => {
                self.compile_expr(fidx, value);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: name.name.clone(),
                        mutable: true,
                    },
                    *span,
                );
            }
            Stmt::ConstDecl {
                name, value, span, ..
            } => {
                self.compile_expr(fidx, value);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: name.name.clone(),
                        mutable: false,
                    },
                    *span,
                );
            }
            Stmt::Update {
                target,
                op,
                value,
                span,
            } => match target {
                AssignTarget::Ident(ident) => {
                    if let Some(mop) = op {
                        self.emit(fidx, OpCode::LoadVar(ident.name.clone()), ident.span);
                        self.compile_expr(fidx, value);
                        self.emit_mutation(fidx, *mop, *span);
                    } else {
                        self.compile_expr(fidx, value);
                    }
                    self.emit(fidx, OpCode::StoreVar(ident.name.clone()), *span);
                }
                AssignTarget::Index { target, index, .. } => {
                    self.compile_expr(fidx, target);
                    self.compile_expr(fidx, index);
                    if let Some(mop) = op {
                        self.compile_expr(fidx, target);
                        self.compile_expr(fidx, index);
                        self.emit(fidx, OpCode::GetIndex, *span);
                        self.compile_expr(fidx, value);
                        self.emit_mutation(fidx, *mop, *span);
                    } else {
                        self.compile_expr(fidx, value);
                    }
                    self.emit(fidx, OpCode::SetIndex, *span);
                }
                AssignTarget::Member { target, field, .. } => {
                    self.compile_expr(fidx, target);
                    if let Some(mop) = op {
                        self.compile_expr(fidx, target);
                        self.emit(fidx, OpCode::GetMember(field.name.clone()), *span);
                        self.compile_expr(fidx, value);
                        self.emit_mutation(fidx, *mop, *span);
                    } else {
                        self.compile_expr(fidx, value);
                    }
                    self.emit(fidx, OpCode::SetMember(field.name.clone()), *span);
                }
            },
            Stmt::Show { value, span } => {
                self.compile_expr(fidx, value);
                self.emit(fidx, OpCode::Show, *span);
            }
            Stmt::Ask {
                target,
                prompt,
                span,
            } => {
                self.compile_expr(fidx, prompt);
                self.emit(fidx, OpCode::Ask(target.name.clone()), *span);
            }
            Stmt::If {
                branches,
                else_body,
                span,
            } => {
                let mut end_jumps = Vec::new();
                for br in branches {
                    self.compile_expr(fidx, &br.condition);
                    let skip = self.emit(fidx, OpCode::JumpIfFalse(0), br.span);
                    self.compile_block(fidx, &br.body, loops);
                    end_jumps.push(self.emit(fidx, OpCode::Jump(0), *span));
                    let next_ip = self.current_ip(fidx);
                    self.patch_jump(fidx, skip, next_ip);
                }
                if let Some(eb) = else_body {
                    self.compile_block(fidx, eb, loops);
                }
                let end_ip = self.current_ip(fidx);
                for j in end_jumps {
                    self.patch_jump(fidx, j, end_ip);
                }
            }
            Stmt::Match {
                value,
                arms,
                else_body,
                span,
            } => {
                let tmp_name = format!("__match_{}", span.start);
                self.compile_expr(fidx, value);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: tmp_name.clone(),
                        mutable: false,
                    },
                    *span,
                );
                let mut end_jumps = Vec::new();
                for arm in arms {
                    self.emit(fidx, OpCode::LoadVar(tmp_name.clone()), arm.span);
                    self.compile_expr(fidx, &arm.pattern);
                    self.emit(fidx, OpCode::Eq, arm.span);
                    let skip = self.emit(fidx, OpCode::JumpIfFalse(0), arm.span);
                    self.compile_block(fidx, &arm.body, loops);
                    end_jumps.push(self.emit(fidx, OpCode::Jump(0), *span));
                    let next_ip = self.current_ip(fidx);
                    self.patch_jump(fidx, skip, next_ip);
                }
                if let Some(eb) = else_body {
                    self.compile_block(fidx, eb, loops);
                }
                let end_ip = self.current_ip(fidx);
                for j in end_jumps {
                    self.patch_jump(fidx, j, end_ip);
                }
            }
            Stmt::While {
                condition,
                body,
                span,
            } => {
                let start_ip = self.current_ip(fidx);
                self.compile_expr(fidx, condition);
                let exit_jump = self.emit(fidx, OpCode::JumpIfFalse(0), *span);
                loops.push(LoopCtx {
                    break_patches: Vec::new(),
                    continue_patches: Vec::new(),
                });
                self.compile_block(fidx, body, loops);
                let ctx = loops.pop().expect("loop ctx exists");
                for cp in ctx.continue_patches {
                    self.patch_jump(fidx, cp, start_ip);
                }
                self.emit(fidx, OpCode::Jump(start_ip), *span);
                let end_ip = self.current_ip(fidx);
                self.patch_jump(fidx, exit_jump, end_ip);
                for bp in ctx.break_patches {
                    self.patch_jump(fidx, bp, end_ip);
                }
            }
            Stmt::RepeatTimes { count, body, span } => {
                let id = self.current_ip(fidx);
                let counter = format!("__revo_rep_{id}");
                let zero = self.add_const(Constant::Integer(0));
                let one = self.add_const(Constant::Integer(1));
                self.compile_expr(fidx, count);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: counter.clone(),
                        mutable: true,
                    },
                    *span,
                );
                let start_ip = self.current_ip(fidx);
                self.emit(fidx, OpCode::LoadVar(counter.clone()), *span);
                self.emit(fidx, OpCode::LoadConst(zero), *span);
                self.emit(fidx, OpCode::Gt, *span);
                let exit_jump = self.emit(fidx, OpCode::JumpIfFalse(0), *span);

                loops.push(LoopCtx {
                    break_patches: Vec::new(),
                    continue_patches: Vec::new(),
                });
                self.compile_block(fidx, body, loops);
                let ctx = loops.pop().expect("loop ctx exists");
                let step_ip = self.current_ip(fidx);
                for cp in ctx.continue_patches {
                    self.patch_jump(fidx, cp, step_ip);
                }
                self.emit(fidx, OpCode::LoadVar(counter.clone()), *span);
                self.emit(fidx, OpCode::LoadConst(one), *span);
                self.emit(fidx, OpCode::Sub, *span);
                self.emit(fidx, OpCode::StoreVar(counter), *span);
                self.emit(fidx, OpCode::Jump(start_ip), *span);
                let end_ip = self.current_ip(fidx);
                self.patch_jump(fidx, exit_jump, end_ip);
                for bp in ctx.break_patches {
                    self.patch_jump(fidx, bp, end_ip);
                }
            }
            Stmt::RepeatEach {
                item,
                iterable,
                body,
                span,
            } => {
                let id = self.current_ip(fidx);
                let list_var = format!("__revo_iter_{id}");
                let idx_var = format!("__revo_idx_{id}");
                let zero = self.add_const(Constant::Integer(0));
                let one = self.add_const(Constant::Integer(1));

                self.compile_expr(fidx, iterable);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: list_var.clone(),
                        mutable: false,
                    },
                    *span,
                );
                self.emit(fidx, OpCode::LoadConst(zero), *span);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: idx_var.clone(),
                        mutable: true,
                    },
                    *span,
                );

                let start_ip = self.current_ip(fidx);
                self.emit(fidx, OpCode::LoadVar(idx_var.clone()), *span);
                self.emit(fidx, OpCode::LoadVar("length".to_string()), *span);
                self.emit(fidx, OpCode::LoadVar(list_var.clone()), *span);
                self.emit(fidx, OpCode::Call(1), *span);
                self.emit(fidx, OpCode::Lt, *span);
                let exit_jump = self.emit(fidx, OpCode::JumpIfFalse(0), *span);

                self.emit(fidx, OpCode::EnterScope, body.span);
                self.emit(fidx, OpCode::LoadVar(list_var), *span);
                self.emit(fidx, OpCode::LoadVar(idx_var.clone()), *span);
                self.emit(fidx, OpCode::GetIndex, *span);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: item.name.clone(),
                        mutable: false,
                    },
                    item.span,
                );
                loops.push(LoopCtx {
                    break_patches: Vec::new(),
                    continue_patches: Vec::new(),
                });
                for s in &body.statements {
                    self.compile_stmt(fidx, s, loops);
                }
                self.emit(fidx, OpCode::ExitScope, body.span);
                let ctx = loops.pop().expect("loop ctx exists");
                let step_ip = self.current_ip(fidx);
                for cp in ctx.continue_patches {
                    self.patch_jump(fidx, cp, step_ip);
                }
                self.emit(fidx, OpCode::LoadVar(idx_var.clone()), *span);
                self.emit(fidx, OpCode::LoadConst(one), *span);
                self.emit(fidx, OpCode::Add, *span);
                self.emit(fidx, OpCode::StoreVar(idx_var), *span);
                self.emit(fidx, OpCode::Jump(start_ip), *span);
                let end_ip = self.current_ip(fidx);
                self.patch_jump(fidx, exit_jump, end_ip);
                for bp in ctx.break_patches {
                    self.patch_jump(fidx, bp, end_ip);
                }
            }
            Stmt::RepeatRange {
                var,
                start,
                end,
                step,
                body,
                span,
            } => {
                let id = self.current_ip(fidx);
                let cur_var = var
                    .as_ref()
                    .map(|v| v.name.clone())
                    .unwrap_or_else(|| format!("__revo_rng_{id}"));
                let end_var = format!("__revo_end_{id}");
                let step_var = format!("__revo_step_{id}");
                let one = self.add_const(Constant::Integer(1));

                self.compile_expr(fidx, start);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: cur_var.clone(),
                        mutable: true,
                    },
                    *span,
                );
                self.compile_expr(fidx, end);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: end_var.clone(),
                        mutable: false,
                    },
                    *span,
                );
                if let Some(sp) = step {
                    self.compile_expr(fidx, sp);
                } else {
                    self.emit(fidx, OpCode::LoadConst(one), *span);
                }
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: step_var.clone(),
                        mutable: false,
                    },
                    *span,
                );

                let start_ip = self.current_ip(fidx);
                self.emit(fidx, OpCode::LoadVar(cur_var.clone()), *span);
                self.emit(fidx, OpCode::LoadVar(end_var), *span);
                self.emit(fidx, OpCode::LtEq, *span);
                let exit_jump = self.emit(fidx, OpCode::JumpIfFalse(0), *span);

                loops.push(LoopCtx {
                    break_patches: Vec::new(),
                    continue_patches: Vec::new(),
                });
                self.compile_block(fidx, body, loops);
                let ctx = loops.pop().expect("loop ctx exists");
                let step_ip = self.current_ip(fidx);
                for cp in ctx.continue_patches {
                    self.patch_jump(fidx, cp, step_ip);
                }
                self.emit(fidx, OpCode::LoadVar(cur_var.clone()), *span);
                self.emit(fidx, OpCode::LoadVar(step_var), *span);
                self.emit(fidx, OpCode::Add, *span);
                self.emit(fidx, OpCode::StoreVar(cur_var), *span);
                self.emit(fidx, OpCode::Jump(start_ip), *span);
                let end_ip = self.current_ip(fidx);
                self.patch_jump(fidx, exit_jump, end_ip);
                for bp in ctx.break_patches {
                    self.patch_jump(fidx, bp, end_ip);
                }
            }
            Stmt::FuncDecl {
                name,
                params,
                body,
                span,
                ..
            } => {
                let pnames: Vec<String> = params.iter().map(|p| p.name.name.clone()).collect();
                let child_idx = self.new_function(name.name.clone(), pnames);
                let mut child_loops = Vec::new();
                for s in &body.statements {
                    self.compile_stmt(child_idx, s, &mut child_loops);
                }
                let null_idx = self.add_const(Constant::Null);
                self.emit(child_idx, OpCode::LoadConst(null_idx), body.span);
                self.emit(child_idx, OpCode::Return, body.span);
                self.emit(fidx, OpCode::LoadFunc(child_idx), *span);
                self.emit(
                    fidx,
                    OpCode::DefineVar {
                        name: name.name.clone(),
                        mutable: false,
                    },
                    *span,
                );
            }
            Stmt::Try {
                try_body,
                catch_clause,
                finally_body,
                span,
            } => {
                let handler_pos = self.emit(fidx, OpCode::PushHandler { target_ip: 0 }, *span);
                self.compile_block(fidx, try_body, loops);
                self.emit(fidx, OpCode::PopHandler, *span);
                let skip_catch = self.emit(fidx, OpCode::Jump(0), *span);

                let catch_ip = self.current_ip(fidx);
                self.patch_jump(fidx, handler_pos, catch_ip);
                if let Some(cc) = catch_clause {
                    self.emit(fidx, OpCode::EnterScope, cc.span);
                    self.emit(
                        fidx,
                        OpCode::DefineVar {
                            name: cc.error_name.name.clone(),
                            mutable: false,
                        },
                        cc.error_name.span,
                    );
                    for s in &cc.body.statements {
                        self.compile_stmt(fidx, s, loops);
                    }
                    self.emit(fidx, OpCode::ExitScope, cc.span);
                } else {
                    self.emit(fidx, OpCode::Pop, *span);
                }
                let after_catch = self.current_ip(fidx);
                self.patch_jump(fidx, skip_catch, after_catch);

                if let Some(fb) = finally_body {
                    self.compile_block(fidx, fb, loops);
                }
            }
            Stmt::Throw { value, span } => {
                self.compile_expr(fidx, value);
                self.emit(fidx, OpCode::Throw, *span);
            }
            Stmt::Return { value, span } => {
                if let Some(e) = value {
                    self.compile_expr(fidx, e);
                } else {
                    let null_idx = self.add_const(Constant::Null);
                    self.emit(fidx, OpCode::LoadConst(null_idx), *span);
                }
                self.emit(fidx, OpCode::Return, *span);
            }
            Stmt::Break { span } => {
                let j = self.emit(fidx, OpCode::Jump(0), *span);
                if let Some(ctx) = loops.last_mut() {
                    ctx.break_patches.push(j);
                }
            }
            Stmt::Continue { span } => {
                let j = self.emit(fidx, OpCode::Jump(0), *span);
                if let Some(ctx) = loops.last_mut() {
                    ctx.continue_patches.push(j);
                }
            }
            Stmt::Import { .. } | Stmt::ClassDecl { .. } => {}
            Stmt::Export { decl, .. } => self.compile_stmt(fidx, decl, loops),
            Stmt::Expr { expr, span } => {
                self.compile_expr(fidx, expr);
                self.emit(fidx, OpCode::Pop, *span);
            }
        }
    }

    fn emit_mutation(&mut self, fidx: usize, op: MutationOp, span: Span) {
        let code = match op {
            MutationOp::Add => OpCode::Add,
            MutationOp::Sub => OpCode::Sub,
            MutationOp::Mul => OpCode::Mul,
            MutationOp::Div => OpCode::Div,
        };
        self.emit(fidx, code, span);
    }

    fn compile_expr(&mut self, fidx: usize, expr: &Expr) {
        match &expr.kind {
            ExprKind::Int(v) => {
                let c = self.add_const(Constant::Integer(*v));
                self.emit(fidx, OpCode::LoadConst(c), expr.span);
            }
            ExprKind::Number(v) => {
                let c = self.add_const(Constant::Number(*v));
                self.emit(fidx, OpCode::LoadConst(c), expr.span);
            }
            ExprKind::Text(s) => {
                let c = self.add_const(Constant::Text(s.clone()));
                self.emit(fidx, OpCode::LoadConst(c), expr.span);
            }
            ExprKind::Char(ch) => {
                let c = self.add_const(Constant::Char(*ch));
                self.emit(fidx, OpCode::LoadConst(c), expr.span);
            }
            ExprKind::Bool(b) => {
                let c = self.add_const(Constant::Boolean(*b));
                self.emit(fidx, OpCode::LoadConst(c), expr.span);
            }
            ExprKind::Null => {
                let c = self.add_const(Constant::Null);
                self.emit(fidx, OpCode::LoadConst(c), expr.span);
            }
            ExprKind::Ident(name) => {
                self.emit(fidx, OpCode::LoadVar(name.clone()), expr.span);
            }
            ExprKind::List(items) => {
                for item in items {
                    self.compile_expr(fidx, item);
                }
                self.emit(fidx, OpCode::BuildList(items.len()), expr.span);
            }
            ExprKind::Map(entries) => {
                for (k, v) in entries {
                    self.compile_expr(fidx, k);
                    self.compile_expr(fidx, v);
                }
                self.emit(fidx, OpCode::BuildMap(entries.len()), expr.span);
            }
            ExprKind::Group(inner) => self.compile_expr(fidx, inner),
            ExprKind::Await(inner) => self.compile_expr(fidx, inner),
            ExprKind::Unary { op, operand } => {
                self.compile_expr(fidx, operand);
                match op {
                    UnaryOp::Neg => self.emit(fidx, OpCode::Neg, expr.span),
                    UnaryOp::Not => self.emit(fidx, OpCode::Not, expr.span),
                };
            }
            ExprKind::Binary { op, left, right } => {
                // Short-circuit `and` / `or`.
                if matches!(op, BinOp::And) {
                    self.compile_expr(fidx, left);
                    self.emit(fidx, OpCode::Dup, expr.span);
                    let skip = self.emit(fidx, OpCode::JumpIfFalse(0), expr.span);
                    self.emit(fidx, OpCode::Pop, expr.span);
                    self.compile_expr(fidx, right);
                    let end = self.current_ip(fidx);
                    self.patch_jump(fidx, skip, end);
                    return;
                }
                if matches!(op, BinOp::Or) {
                    self.compile_expr(fidx, left);
                    self.emit(fidx, OpCode::Dup, expr.span);
                    let skip = self.emit(fidx, OpCode::JumpIfTrue(0), expr.span);
                    self.emit(fidx, OpCode::Pop, expr.span);
                    self.compile_expr(fidx, right);
                    let end = self.current_ip(fidx);
                    self.patch_jump(fidx, skip, end);
                    return;
                }

                self.compile_expr(fidx, left);
                self.compile_expr(fidx, right);
                let opcode = match op {
                    BinOp::Add => OpCode::Add,
                    BinOp::Sub => OpCode::Sub,
                    BinOp::Mul => OpCode::Mul,
                    BinOp::Div => OpCode::Div,
                    BinOp::Rem => OpCode::Rem,
                    BinOp::Eq => OpCode::Eq,
                    BinOp::NotEq => OpCode::NotEq,
                    BinOp::Lt => OpCode::Lt,
                    BinOp::LtEq => OpCode::LtEq,
                    BinOp::Gt => OpCode::Gt,
                    BinOp::GtEq => OpCode::GtEq,
                    BinOp::And | BinOp::Or => unreachable!(),
                };
                self.emit(fidx, opcode, expr.span);
            }
            ExprKind::Call { callee, args } => {
                self.compile_expr(fidx, callee);
                for arg in args {
                    self.compile_expr(fidx, &arg.value);
                }
                self.emit(fidx, OpCode::Call(args.len()), expr.span);
            }
            ExprKind::Index { target, index } => {
                self.compile_expr(fidx, target);
                self.compile_expr(fidx, index);
                self.emit(fidx, OpCode::GetIndex, expr.span);
            }
            ExprKind::Member { target, field } => {
                self.compile_expr(fidx, target);
                self.emit(fidx, OpCode::GetMember(field.name.clone()), expr.span);
            }
            ExprKind::This => {
                self.emit(fidx, OpCode::LoadThis, expr.span);
            }
            ExprKind::New { class_name, args } => {
                for a in args {
                    self.compile_expr(fidx, &a.value);
                }
                self.emit(
                    fidx,
                    OpCode::NewObject {
                        class_name: class_name.name.clone(),
                        argc: args.len(),
                    },
                    expr.span,
                );
            }
        }
    }
}
