//! REVOLANG native compiler driver and Cranelift machine-code backend.

use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::types::{F64, I64};
use cranelift_codegen::ir::{AbiParam, Block, InstBuilder, UserFuncName, Value};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataDescription, FuncId, Linkage, Module};
use cranelift_object::{ObjectBuilder, ObjectModule};
use revo_ast::Program;
use revo_ir::{
    collect_locals, lower_program, optimize_module, verify_module, IrBinOp, IrError, IrExpr,
    IrModule, IrStmt, IrType, OptimizationStats,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use target_lexicon::Triple;
use thiserror::Error;

/// Build options for `compile_to_executable`.
#[derive(Debug, Clone)]
pub struct BuildOptions {
    /// Output executable path.
    pub output_path: PathBuf,
    /// Enable REVOIR & Cranelift optimizations (`--release`).
    pub release: bool,
    /// Emit debug-oriented flags (disables opt passes).
    pub debug: bool,
}

/// Metadata describing a completed native build.
#[derive(Debug, Clone)]
pub struct BuildArtifact {
    /// Path to the generated native executable.
    pub executable: PathBuf,
    /// Path to the intermediate object file (cleaned up unless kept).
    pub object_size_bytes: usize,
    /// Optimization stats from REVOIR.
    pub opt_stats: OptimizationStats,
}

/// Errors produced during native compilation or linking.
#[derive(Debug, Error)]
pub enum CompileError {
    /// Lowering or verification failure.
    #[error(transparent)]
    Ir(#[from] IrError),
    /// Cranelift codegen failure.
    #[error("Cranelift codegen error: {0}")]
    Codegen(String),
    /// I/O error writing object file or invoking linker.
    #[error("build I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// Linker invocation failed.
    #[error("linker failed: {0}")]
    Linker(String),
}

/// Pluggable backend interface fed by verified `REVOIR`.
pub trait CodegenBackend {
    /// Compile a `REVOIR` module to native object file bytes.
    fn emit_object(&self, module: &IrModule, release: bool) -> Result<Vec<u8>, CompileError>;
}

/// Pure-Rust Cranelift native backend (ADR-0003).
#[derive(Debug, Default)]
pub struct CraneliftBackend;

/// Compile a validated AST `Program` all the way to a standalone native executable.
pub fn compile_to_executable(
    program: &Program,
    opts: &BuildOptions,
) -> Result<BuildArtifact, CompileError> {
    let mut ir = lower_program(program)?;
    verify_module(&ir)?;
    let opt_stats = if opts.release && !opts.debug {
        optimize_module(&mut ir)
    } else {
        OptimizationStats::default()
    };
    verify_module(&ir)?;

    let backend = CraneliftBackend;
    let obj_bytes = backend.emit_object(&ir, opts.release && !opts.debug)?;
    let object_size_bytes = obj_bytes.len();

    let obj_path = opts.output_path.with_extension("o");
    std::fs::write(&obj_path, &obj_bytes)?;

    let link_res = link_object(&obj_path, &opts.output_path);
    let _ = std::fs::remove_file(&obj_path);
    link_res?;

    Ok(BuildArtifact {
        executable: opts.output_path.clone(),
        object_size_bytes,
        opt_stats,
    })
}

fn link_object(obj_path: &Path, exe_path: &Path) -> Result<(), CompileError> {
    let rt_path = obj_path.with_extension("rt.c");
    std::fs::write(
        &rt_path,
        concat!(
            "#include <stdio.h>\n",
            "#include <stdint.h>\n",
            "#include <stdlib.h>\n",
            "#include <string.h>\n",
            "void revo_print_f64(uint64_t bits) { double v; memcpy(&v, &bits, sizeof(v)); printf(\"%.15g\\n\", v); }\n",
            "const char* revo_text_concat(const char* a, const char* b) {\n",
            "  size_t la = strlen(a), lb = strlen(b);\n",
            "  char* out = (char*)malloc(la + lb + 1);\n",
            "  if (!out) exit(137);\n",
            "  memcpy(out, a, la); memcpy(out + la, b, lb); out[la + lb] = '\\0';\n",
            "  return out;\n",
            "}\n",
            "typedef struct { int64_t* data; int64_t len; int64_t cap; } RevoList;\n",
            "int64_t revo_list_new(int64_t cap) {\n",
            "  if (cap < 4) cap = 4;\n",
            "  RevoList* l = (RevoList*)malloc(sizeof(RevoList));\n",
            "  if (!l) exit(137);\n",
            "  l->data = (int64_t*)malloc((size_t)cap * sizeof(int64_t));\n",
            "  if (!l->data) exit(137);\n",
            "  l->len = 0; l->cap = cap;\n",
            "  return (int64_t)(uintptr_t)l;\n",
            "}\n",
            "void revo_list_push(int64_t handle, int64_t val) {\n",
            "  RevoList* l = (RevoList*)(uintptr_t)handle;\n",
            "  if (l->len >= l->cap) {\n",
            "    l->cap *= 2;\n",
            "    l->data = (int64_t*)realloc(l->data, (size_t)l->cap * sizeof(int64_t));\n",
            "    if (!l->data) exit(137);\n",
            "  }\n",
            "  l->data[l->len++] = val;\n",
            "}\n",
            "int64_t revo_list_get(int64_t handle, int64_t idx) {\n",
            "  RevoList* l = (RevoList*)(uintptr_t)handle;\n",
            "  if (idx < 0 || idx >= l->len) { fprintf(stderr, \"IndexError: %lld out of bounds (len %lld)\\n\", (long long)idx, (long long)l->len); exit(1); }\n",
            "  return l->data[idx];\n",
            "}\n",
            "typedef struct { const char** keys; int64_t* vals; int64_t len; int64_t cap; } RevoMap;\n",
            "int64_t revo_map_new(int64_t cap) {\n",
            "  if (cap < 4) cap = 4;\n",
            "  RevoMap* m = (RevoMap*)malloc(sizeof(RevoMap));\n",
            "  if (!m) exit(137);\n",
            "  m->keys = (const char**)malloc((size_t)cap * sizeof(const char*));\n",
            "  m->vals = (int64_t*)malloc((size_t)cap * sizeof(int64_t));\n",
            "  if (!m->keys || !m->vals) exit(137);\n",
            "  m->len = 0; m->cap = cap;\n",
            "  return (int64_t)(uintptr_t)m;\n",
            "}\n",
            "void revo_map_set(int64_t handle, const char* key, int64_t val) {\n",
            "  RevoMap* m = (RevoMap*)(uintptr_t)handle;\n",
            "  for (int64_t i = 0; i < m->len; i++) {\n",
            "    if (strcmp(m->keys[i], key) == 0) { m->vals[i] = val; return; }\n",
            "  }\n",
            "  if (m->len >= m->cap) {\n",
            "    m->cap *= 2;\n",
            "    m->keys = (const char**)realloc(m->keys, (size_t)m->cap * sizeof(const char*));\n",
            "    m->vals = (int64_t*)realloc(m->vals, (size_t)m->cap * sizeof(int64_t));\n",
            "    if (!m->keys || !m->vals) exit(137);\n",
            "  }\n",
            "  m->keys[m->len] = key;\n",
            "  m->vals[m->len] = val;\n",
            "  m->len++;\n",
            "}\n",
            "int64_t revo_map_get(int64_t handle, const char* key) {\n",
            "  RevoMap* m = (RevoMap*)(uintptr_t)handle;\n",
            "  for (int64_t i = 0; i < m->len; i++) {\n",
            "    if (strcmp(m->keys[i], key) == 0) return m->vals[i];\n",
            "  }\n",
            "  return 0;\n",
            "}\n",
            "static int64_t g_revo_err_flag = 0;\n",
            "static const char* g_revo_err_msg = \"\";\n",
            "void revo_throw(const char* msg) { g_revo_err_flag = 1; g_revo_err_msg = msg ? msg : \"error\"; }\n",
            "int64_t revo_has_error(void) { return g_revo_err_flag; }\n",
            "void revo_clear_error(void) { g_revo_err_flag = 0; g_revo_err_msg = \"\"; }\n",
            "const char* revo_error_msg(void) { return g_revo_err_msg; }\n",
        ),
    )?;
    let linker = find_linker();
    let status = Command::new(&linker)
        .arg(obj_path)
        .arg(&rt_path)
        .arg("-o")
        .arg(exe_path)
        .output();
    let _ = std::fs::remove_file(&rt_path);
    let status = status?;

    if !status.status.success() {
        let stderr = String::from_utf8_lossy(&status.stderr);
        return Err(CompileError::Linker(format!(
            "`{linker}` exited with {}: {stderr}",
            status.status
        )));
    }
    Ok(())
}

fn find_linker() -> String {
    if cfg!(windows) {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let pkg_root = PathBuf::from(local)
                .join("Microsoft")
                .join("WinGet")
                .join("Packages");
            if let Ok(entries) = std::fs::read_dir(pkg_root) {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    if name.to_string_lossy().starts_with("BrechtSanders.WinLibs") {
                        let candidate = entry.path().join("mingw64").join("bin").join("gcc.exe");
                        if candidate.exists() {
                            return candidate.display().to_string();
                        }
                    }
                }
            }
            let links = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default())
                .join("Microsoft")
                .join("WinGet")
                .join("Links")
                .join("gcc.exe");
            if links.exists() {
                return links.display().to_string();
            }
        }
        "gcc".to_string()
    } else {
        "cc".to_string()
    }
}

impl CodegenBackend for CraneliftBackend {
    fn emit_object(&self, module: &IrModule, release: bool) -> Result<Vec<u8>, CompileError> {
        let mut flag_builder = settings::builder();
        flag_builder
            .set("opt_level", if release { "speed" } else { "none" })
            .map_err(|e| CompileError::Codegen(e.to_string()))?;
        flag_builder
            .set("is_pic", "true")
            .map_err(|e| CompileError::Codegen(e.to_string()))?;
        let isa_builder = cranelift_codegen::isa::lookup(Triple::host())
            .map_err(|e| CompileError::Codegen(e.to_string()))?;
        let isa = isa_builder
            .finish(settings::Flags::new(flag_builder))
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let obj_builder = ObjectBuilder::new(
            isa,
            "revo_module",
            cranelift_module::default_libcall_names(),
        )
        .map_err(|e| CompileError::Codegen(e.to_string()))?;
        let mut obj_module = ObjectModule::new(obj_builder);

        // Declare libc `printf(const char*, long long)` and `puts(const char*)`.
        let ptr_ty = obj_module.target_config().pointer_type();
        let mut printf_sig = obj_module.make_signature();
        printf_sig.params.push(AbiParam::new(ptr_ty));
        printf_sig.params.push(AbiParam::new(I64));
        printf_sig
            .returns
            .push(AbiParam::new(cranelift_codegen::ir::types::I32));
        let printf_id = obj_module
            .declare_function("printf", Linkage::Import, &printf_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut print_f64_sig = obj_module.make_signature();
        print_f64_sig.params.push(AbiParam::new(I64));
        let printf_f64_id = obj_module
            .declare_function("revo_print_f64", Linkage::Import, &print_f64_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut concat_sig = obj_module.make_signature();
        concat_sig.params.push(AbiParam::new(ptr_ty));
        concat_sig.params.push(AbiParam::new(ptr_ty));
        concat_sig.returns.push(AbiParam::new(ptr_ty));
        let concat_id = obj_module
            .declare_function("revo_text_concat", Linkage::Import, &concat_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut list_new_sig = obj_module.make_signature();
        list_new_sig.params.push(AbiParam::new(I64));
        list_new_sig.returns.push(AbiParam::new(I64));
        let list_new_id = obj_module
            .declare_function("revo_list_new", Linkage::Import, &list_new_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut list_push_sig = obj_module.make_signature();
        list_push_sig.params.push(AbiParam::new(I64));
        list_push_sig.params.push(AbiParam::new(I64));
        let list_push_id = obj_module
            .declare_function("revo_list_push", Linkage::Import, &list_push_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut list_get_sig = obj_module.make_signature();
        list_get_sig.params.push(AbiParam::new(I64));
        list_get_sig.params.push(AbiParam::new(I64));
        list_get_sig.returns.push(AbiParam::new(I64));
        let list_get_id = obj_module
            .declare_function("revo_list_get", Linkage::Import, &list_get_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut map_new_sig = obj_module.make_signature();
        map_new_sig.params.push(AbiParam::new(I64));
        map_new_sig.returns.push(AbiParam::new(I64));
        let map_new_id = obj_module
            .declare_function("revo_map_new", Linkage::Import, &map_new_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut map_set_sig = obj_module.make_signature();
        map_set_sig.params.push(AbiParam::new(I64));
        map_set_sig.params.push(AbiParam::new(ptr_ty));
        map_set_sig.params.push(AbiParam::new(I64));
        let map_set_id = obj_module
            .declare_function("revo_map_set", Linkage::Import, &map_set_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut map_get_sig = obj_module.make_signature();
        map_get_sig.params.push(AbiParam::new(I64));
        map_get_sig.params.push(AbiParam::new(ptr_ty));
        map_get_sig.returns.push(AbiParam::new(I64));
        let map_get_id = obj_module
            .declare_function("revo_map_get", Linkage::Import, &map_get_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut throw_sig = obj_module.make_signature();
        throw_sig.params.push(AbiParam::new(ptr_ty));
        let throw_id = obj_module
            .declare_function("revo_throw", Linkage::Import, &throw_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut has_err_sig = obj_module.make_signature();
        has_err_sig.returns.push(AbiParam::new(I64));
        let has_err_id = obj_module
            .declare_function("revo_has_error", Linkage::Import, &has_err_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let clear_err_sig = obj_module.make_signature();
        let clear_err_id = obj_module
            .declare_function("revo_clear_error", Linkage::Import, &clear_err_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut err_msg_sig = obj_module.make_signature();
        err_msg_sig.returns.push(AbiParam::new(ptr_ty));
        let err_msg_id = obj_module
            .declare_function("revo_error_msg", Linkage::Import, &err_msg_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        let mut puts_sig = obj_module.make_signature();
        puts_sig.params.push(AbiParam::new(ptr_ty));
        puts_sig
            .returns
            .push(AbiParam::new(cranelift_codegen::ir::types::I32));
        let puts_id = obj_module
            .declare_function("puts", Linkage::Import, &puts_sig)
            .map_err(|e| CompileError::Codegen(e.to_string()))?;

        // Emit internal format strings for printing integers and booleans.
        let fmt_int_id = define_cstr(&mut obj_module, "__revo_fmt_int", "%lld\n")?;
        let str_true_id = define_cstr(&mut obj_module, "__revo_true", "true")?;
        let str_false_id = define_cstr(&mut obj_module, "__revo_false", "false")?;

        let mut user_str_ids = Vec::with_capacity(module.strings.len());
        for (i, s) in module.strings.iter().enumerate() {
            let id = define_cstr(&mut obj_module, &format!("__revo_str_{i}"), s)?;
            user_str_ids.push(id);
        }

        // Pre-declare all REVOIR functions so forward/recursive calls work.
        let mut func_ids: BTreeMap<String, FuncId> = BTreeMap::new();
        for f in &module.functions {
            let mut sig = obj_module.make_signature();
            for _ in &f.params {
                sig.params.push(AbiParam::new(I64));
            }
            if f.name == "main" {
                sig.returns
                    .push(AbiParam::new(cranelift_codegen::ir::types::I32));
            } else {
                sig.returns.push(AbiParam::new(I64));
            }
            let linkage = if f.name == "main" {
                Linkage::Export
            } else {
                Linkage::Local
            };
            let id = obj_module
                .declare_function(&f.name, linkage, &sig)
                .map_err(|e| CompileError::Codegen(e.to_string()))?;
            func_ids.insert(f.name.clone(), id);
        }

        let mut ctx = obj_module.make_context();
        let mut fb_ctx = FunctionBuilderContext::new();

        for f in &module.functions {
            let id = func_ids[&f.name];
            let sig = obj_module
                .declarations()
                .get_function_decl(id)
                .signature
                .clone();
            ctx.func.signature = sig;
            ctx.func.name = UserFuncName::user(0, id.as_u32());

            {
                let mut builder = FunctionBuilder::new(&mut ctx.func, &mut fb_ctx);
                let entry = builder.create_block();
                builder.append_block_params_for_function_params(entry);
                builder.switch_to_block(entry);
                builder.seal_block(entry);

                let mut vars: BTreeMap<String, Variable> = BTreeMap::new();
                let mut next_var = 0u32;
                let mut local_names = BTreeSet::new();
                for p in &f.params {
                    local_names.insert(p.clone());
                }
                collect_locals(&f.body, &mut local_names);

                for name in local_names {
                    let var = Variable::from_u32(next_var);
                    next_var += 1;
                    builder.declare_var(var, I64);
                    vars.insert(name, var);
                }

                // Initialize parameters.
                let params: Vec<Value> = builder.block_params(entry).to_vec();
                for (pname, pval) in f.params.iter().zip(params) {
                    builder.def_var(vars[pname], pval);
                }

                let mut cg = FuncCodegen {
                    builder,
                    obj_module: &mut obj_module,
                    vars,
                    func_ids: &func_ids,
                    user_str_ids: &user_str_ids,
                    printf_id,
                    printf_f64_id,
                    concat_id,
                    list_new_id,
                    list_push_id,
                    list_get_id,
                    map_new_id,
                    map_set_id,
                    map_get_id,
                    throw_id,
                    has_err_id,
                    clear_err_id,
                    err_msg_id,
                    puts_id,
                    fmt_int_id,
                    str_true_id,
                    str_false_id,
                    ptr_ty,
                    loop_stack: Vec::new(),
                    terminated: false,
                    is_main: f.name == "main",
                };

                cg.emit_stmts(&f.body)?;
                if !cg.terminated {
                    if cg.is_main {
                        let zero = cg
                            .builder
                            .ins()
                            .iconst(cranelift_codegen::ir::types::I32, 0);
                        cg.builder.ins().return_(&[zero]);
                    } else {
                        let zero = cg.builder.ins().iconst(I64, 0);
                        cg.builder.ins().return_(&[zero]);
                    }
                }
                cg.builder.seal_all_blocks();
                cg.builder.finalize();
            }

            obj_module
                .define_function(id, &mut ctx)
                .map_err(|e| CompileError::Codegen(format!("{e}\n{}", ctx.func.display())))?;
            obj_module.clear_context(&mut ctx);
        }

        let product = obj_module.finish();
        product
            .emit()
            .map_err(|e| CompileError::Codegen(e.to_string()))
    }
}

fn define_cstr(
    module: &mut ObjectModule,
    symbol: &str,
    content: &str,
) -> Result<cranelift_module::DataId, CompileError> {
    let mut bytes = content.as_bytes().to_vec();
    bytes.push(0);
    let mut desc = DataDescription::new();
    desc.define(bytes.into_boxed_slice());
    let id = module
        .declare_data(symbol, Linkage::Local, false, false)
        .map_err(|e| CompileError::Codegen(e.to_string()))?;
    module
        .define_data(id, &desc)
        .map_err(|e| CompileError::Codegen(e.to_string()))?;
    Ok(id)
}

struct LoopBlocks {
    continue_block: Block,
    break_block: Block,
}

struct FuncCodegen<'a, 'b> {
    builder: FunctionBuilder<'a>,
    obj_module: &'b mut ObjectModule,
    vars: BTreeMap<String, Variable>,
    func_ids: &'b BTreeMap<String, FuncId>,
    user_str_ids: &'b [cranelift_module::DataId],
    printf_id: FuncId,
    printf_f64_id: FuncId,
    concat_id: FuncId,
    list_new_id: FuncId,
    list_push_id: FuncId,
    list_get_id: FuncId,
    map_new_id: FuncId,
    map_set_id: FuncId,
    map_get_id: FuncId,
    throw_id: FuncId,
    has_err_id: FuncId,
    clear_err_id: FuncId,
    err_msg_id: FuncId,
    puts_id: FuncId,
    fmt_int_id: cranelift_module::DataId,
    str_true_id: cranelift_module::DataId,
    str_false_id: cranelift_module::DataId,
    ptr_ty: cranelift_codegen::ir::Type,
    loop_stack: Vec<LoopBlocks>,
    terminated: bool,
    is_main: bool,
}

impl FuncCodegen<'_, '_> {
    fn emit_stmts(&mut self, stmts: &[IrStmt]) -> Result<(), CompileError> {
        for stmt in stmts {
            if self.terminated {
                break;
            }
            self.emit_stmt(stmt)?;
        }
        Ok(())
    }

    fn emit_stmt(&mut self, stmt: &IrStmt) -> Result<(), CompileError> {
        match stmt {
            IrStmt::Assign { name, value } => {
                let v = self.emit_expr(value)?;
                if let Some(&var) = self.vars.get(name) {
                    self.builder.def_var(var, v);
                }
            }
            IrStmt::Show { value, kind } => {
                match kind {
                    IrType::Text => {
                        let ptr = self.emit_text_expr(value)?;
                        let puts_ref = self
                            .obj_module
                            .declare_func_in_func(self.puts_id, self.builder.func);
                        self.builder.ins().call(puts_ref, &[ptr]);
                        return Ok(());
                    }
                    IrType::Bool => {
                        let v = self.emit_expr(value)?;
                        let cond = self.builder.ins().icmp_imm(IntCC::NotEqual, v, 0);
                        let true_gv = self
                            .obj_module
                            .declare_data_in_func(self.str_true_id, self.builder.func);
                        let false_gv = self
                            .obj_module
                            .declare_data_in_func(self.str_false_id, self.builder.func);
                        let tptr = self.builder.ins().global_value(self.ptr_ty, true_gv);
                        let fptr = self.builder.ins().global_value(self.ptr_ty, false_gv);
                        let ptr = self.builder.ins().select(cond, tptr, fptr);
                        let puts_ref = self
                            .obj_module
                            .declare_func_in_func(self.puts_id, self.builder.func);
                        self.builder.ins().call(puts_ref, &[ptr]);
                        return Ok(());
                    }
                    IrType::F64 => {
                        let fv = self.emit_f64_expr(value)?;
                        let bits = self.builder.ins().bitcast(
                            I64,
                            cranelift_codegen::ir::MemFlags::new(),
                            fv,
                        );
                        let fn_ref = self
                            .obj_module
                            .declare_func_in_func(self.printf_f64_id, self.builder.func);
                        self.builder.ins().call(fn_ref, &[bits]);
                        return Ok(());
                    }
                    _ => {}
                }
                let v = self.emit_expr(value)?;
                let gv = self
                    .obj_module
                    .declare_data_in_func(self.fmt_int_id, self.builder.func);
                let fmt_ptr = self.builder.ins().global_value(self.ptr_ty, gv);
                let printf_ref = self
                    .obj_module
                    .declare_func_in_func(self.printf_id, self.builder.func);
                self.builder.ins().call(printf_ref, &[fmt_ptr, v]);
            }
            IrStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let c = self.emit_expr(cond)?;
                let c_bool = self.builder.ins().icmp_imm(IntCC::NotEqual, c, 0);
                let then_blk = self.builder.create_block();
                let else_blk = self.builder.create_block();
                let merge_blk = self.builder.create_block();
                self.builder
                    .ins()
                    .brif(c_bool, then_blk, &[], else_blk, &[]);

                self.builder.switch_to_block(then_blk);
                self.terminated = false;
                self.emit_stmts(then_body)?;
                let then_term = self.terminated;
                if !then_term {
                    self.builder.ins().jump(merge_blk, &[]);
                }

                self.builder.switch_to_block(else_blk);
                self.terminated = false;
                self.emit_stmts(else_body)?;
                let else_term = self.terminated;
                if !else_term {
                    self.builder.ins().jump(merge_blk, &[]);
                }

                self.builder.switch_to_block(merge_blk);
                self.terminated = then_term && else_term;
            }
            IrStmt::While { cond, body, step } => {
                let header = self.builder.create_block();
                let body_blk = self.builder.create_block();
                let step_blk = self.builder.create_block();
                let exit_blk = self.builder.create_block();
                self.builder.ins().jump(header, &[]);

                self.builder.switch_to_block(header);
                self.terminated = false;
                let c = self.emit_expr(cond)?;
                let c_bool = self.builder.ins().icmp_imm(IntCC::NotEqual, c, 0);
                self.builder
                    .ins()
                    .brif(c_bool, body_blk, &[], exit_blk, &[]);

                self.loop_stack.push(LoopBlocks {
                    continue_block: step_blk,
                    break_block: exit_blk,
                });
                self.builder.switch_to_block(body_blk);
                self.terminated = false;
                self.emit_stmts(body)?;
                if !self.terminated {
                    self.builder.ins().jump(step_blk, &[]);
                }
                self.loop_stack.pop();

                self.builder.switch_to_block(step_blk);
                self.terminated = false;
                self.emit_stmts(step)?;
                if !self.terminated {
                    self.builder.ins().jump(header, &[]);
                }

                self.builder.switch_to_block(exit_blk);
                self.terminated = false;
            }
            IrStmt::Throw(e) => {
                let msg = self.emit_text_expr(e)?;
                let throw_ref = self
                    .obj_module
                    .declare_func_in_func(self.throw_id, self.builder.func);
                self.builder.ins().call(throw_ref, &[msg]);
                self.terminated = false;
            }
            IrStmt::Try {
                try_body,
                catch_var,
                catch_body,
                finally_body,
            } => {
                let clear_ref = self
                    .obj_module
                    .declare_func_in_func(self.clear_err_id, self.builder.func);
                self.builder.ins().call(clear_ref, &[]);

                let catch_blk = self.builder.create_block();
                let finally_blk = self.builder.create_block();
                let has_ref = self
                    .obj_module
                    .declare_func_in_func(self.has_err_id, self.builder.func);

                for stmt in try_body {
                    if self.terminated {
                        break;
                    }
                    self.emit_stmt(stmt)?;
                    if !self.terminated {
                        let call = self.builder.ins().call(has_ref, &[]);
                        let flag = self.builder.inst_results(call)[0];
                        let is_err = self.builder.ins().icmp_imm(IntCC::NotEqual, flag, 0);
                        let cont_blk = self.builder.create_block();
                        self.builder
                            .ins()
                            .brif(is_err, catch_blk, &[], cont_blk, &[]);
                        self.builder.switch_to_block(cont_blk);
                    }
                }
                if !self.terminated {
                    self.builder.ins().jump(finally_blk, &[]);
                }

                self.builder.switch_to_block(catch_blk);
                self.terminated = false;
                if let Some(var_name) = catch_var {
                    let msg_ref = self
                        .obj_module
                        .declare_func_in_func(self.err_msg_id, self.builder.func);
                    let call = self.builder.ins().call(msg_ref, &[]);
                    let msg_ptr = self.builder.inst_results(call)[0];
                    if let Some(&var) = self.vars.get(var_name) {
                        self.builder.def_var(var, msg_ptr);
                    }
                }
                self.builder.ins().call(clear_ref, &[]);
                self.emit_stmts(catch_body)?;
                if !self.terminated {
                    self.builder.ins().jump(finally_blk, &[]);
                }

                self.builder.switch_to_block(finally_blk);
                self.terminated = false;
                self.emit_stmts(finally_body)?;
            }
            IrStmt::Return(val) => {
                if self.is_main {
                    let v = match val {
                        Some(e) => {
                            let iv = self.emit_expr(e)?;
                            self.builder
                                .ins()
                                .ireduce(cranelift_codegen::ir::types::I32, iv)
                        }
                        None => self
                            .builder
                            .ins()
                            .iconst(cranelift_codegen::ir::types::I32, 0),
                    };
                    self.builder.ins().return_(&[v]);
                } else {
                    let v = match val {
                        Some(e) => self.emit_expr(e)?,
                        None => self.builder.ins().iconst(I64, 0),
                    };
                    self.builder.ins().return_(&[v]);
                }
                self.terminated = true;
            }
            IrStmt::Expr(e) => {
                self.emit_expr(e)?;
            }
            IrStmt::Break => {
                if let Some(lb) = self.loop_stack.last() {
                    self.builder.ins().jump(lb.break_block, &[]);
                    self.terminated = true;
                }
            }
            IrStmt::Continue => {
                if let Some(lb) = self.loop_stack.last() {
                    self.builder.ins().jump(lb.continue_block, &[]);
                    self.terminated = true;
                }
            }
        }
        Ok(())
    }

    fn emit_text_expr(&mut self, expr: &IrExpr) -> Result<Value, CompileError> {
        match expr {
            IrExpr::ConstText(idx) => {
                let gv = self
                    .obj_module
                    .declare_data_in_func(self.user_str_ids[*idx], self.builder.func);
                Ok(self.builder.ins().global_value(self.ptr_ty, gv))
            }
            IrExpr::Binary {
                op: IrBinOp::Add,
                left,
                right,
            } => {
                let a = self.emit_text_expr(left)?;
                let b = self.emit_text_expr(right)?;
                let fn_ref = self
                    .obj_module
                    .declare_func_in_func(self.concat_id, self.builder.func);
                let call = self.builder.ins().call(fn_ref, &[a, b]);
                Ok(self.builder.inst_results(call)[0])
            }
            other => self.emit_expr(other),
        }
    }

    fn emit_f64_expr(&mut self, expr: &IrExpr) -> Result<Value, CompileError> {
        match expr {
            IrExpr::ConstF64(f) => Ok(self.builder.ins().f64const(*f)),
            IrExpr::Neg(inner) => {
                let v = self.emit_f64_expr(inner)?;
                Ok(self.builder.ins().fneg(v))
            }
            IrExpr::Binary { op, left, right } => {
                let l = self.emit_f64_expr(left)?;
                let r = self.emit_f64_expr(right)?;
                let val = match op {
                    IrBinOp::Add => self.builder.ins().fadd(l, r),
                    IrBinOp::Sub => self.builder.ins().fsub(l, r),
                    IrBinOp::Mul => self.builder.ins().fmul(l, r),
                    IrBinOp::Div => self.builder.ins().fdiv(l, r),
                    _ => {
                        return Err(CompileError::Codegen(format!(
                            "unsupported float binary op {op:?}"
                        )))
                    }
                };
                Ok(val)
            }
            other => {
                let bits = self.emit_expr(other)?;
                Ok(self
                    .builder
                    .ins()
                    .bitcast(F64, cranelift_codegen::ir::MemFlags::new(), bits))
            }
        }
    }

    fn emit_expr(&mut self, expr: &IrExpr) -> Result<Value, CompileError> {
        match expr {
            IrExpr::ConstI64(n) => Ok(self.builder.ins().iconst(I64, *n)),
            IrExpr::ConstF64(f) => {
                let fv = self.builder.ins().f64const(*f);
                Ok(self
                    .builder
                    .ins()
                    .bitcast(I64, cranelift_codegen::ir::MemFlags::new(), fv))
            }
            IrExpr::ConstBool(b) => Ok(self.builder.ins().iconst(I64, i64::from(*b))),
            IrExpr::ConstText(idx) => {
                let gv = self
                    .obj_module
                    .declare_data_in_func(self.user_str_ids[*idx], self.builder.func);
                Ok(self.builder.ins().global_value(self.ptr_ty, gv))
            }
            IrExpr::Var(name) => {
                let var =
                    self.vars.get(name).copied().ok_or_else(|| {
                        CompileError::Codegen(format!("undefined variable `{name}`"))
                    })?;
                Ok(self.builder.use_var(var))
            }
            IrExpr::Neg(e) => {
                let v = self.emit_expr(e)?;
                Ok(self.builder.ins().ineg(v))
            }
            IrExpr::Not(e) => {
                let v = self.emit_expr(e)?;
                let cmp = self.builder.ins().icmp_imm(IntCC::Equal, v, 0);
                Ok(self.builder.ins().uextend(I64, cmp))
            }
            IrExpr::Binary { op, left, right } => {
                let is_text_add = matches!(op, IrBinOp::Add)
                    && (matches!(left.as_ref(), IrExpr::ConstText(_))
                        || matches!(right.as_ref(), IrExpr::ConstText(_)));
                if is_text_add {
                    let a = self.emit_text_expr(left)?;
                    let b = self.emit_text_expr(right)?;
                    let fn_ref = self
                        .obj_module
                        .declare_func_in_func(self.concat_id, self.builder.func);
                    let call = self.builder.ins().call(fn_ref, &[a, b]);
                    return Ok(self.builder.inst_results(call)[0]);
                }
                let l = self.emit_expr(left)?;
                let r = self.emit_expr(right)?;
                let val = match op {
                    IrBinOp::Add => self.builder.ins().iadd(l, r),
                    IrBinOp::Sub => self.builder.ins().isub(l, r),
                    IrBinOp::Mul => self.builder.ins().imul(l, r),
                    IrBinOp::Div => self.builder.ins().sdiv(l, r),
                    IrBinOp::Rem => self.builder.ins().srem(l, r),
                    IrBinOp::Eq => {
                        let c = self.builder.ins().icmp(IntCC::Equal, l, r);
                        self.builder.ins().uextend(I64, c)
                    }
                    IrBinOp::NotEq => {
                        let c = self.builder.ins().icmp(IntCC::NotEqual, l, r);
                        self.builder.ins().uextend(I64, c)
                    }
                    IrBinOp::Lt => {
                        let c = self.builder.ins().icmp(IntCC::SignedLessThan, l, r);
                        self.builder.ins().uextend(I64, c)
                    }
                    IrBinOp::LtEq => {
                        let c = self.builder.ins().icmp(IntCC::SignedLessThanOrEqual, l, r);
                        self.builder.ins().uextend(I64, c)
                    }
                    IrBinOp::Gt => {
                        let c = self.builder.ins().icmp(IntCC::SignedGreaterThan, l, r);
                        self.builder.ins().uextend(I64, c)
                    }
                    IrBinOp::GtEq => {
                        let c = self
                            .builder
                            .ins()
                            .icmp(IntCC::SignedGreaterThanOrEqual, l, r);
                        self.builder.ins().uextend(I64, c)
                    }
                    IrBinOp::And => self.builder.ins().band(l, r),
                    IrBinOp::Or => self.builder.ins().bor(l, r),
                };
                Ok(val)
            }
            IrExpr::Call { callee, args } => {
                let fid = *self.func_ids.get(callee).ok_or_else(|| {
                    CompileError::Codegen(format!("undefined function `{callee}`"))
                })?;
                let fref = self.obj_module.declare_func_in_func(fid, self.builder.func);
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.emit_expr(a)?);
                }
                let call = self.builder.ins().call(fref, &vals);
                Ok(self.builder.inst_results(call)[0])
            }
            IrExpr::List(items) => {
                let cap = self.builder.ins().iconst(I64, items.len() as i64);
                let new_ref = self
                    .obj_module
                    .declare_func_in_func(self.list_new_id, self.builder.func);
                let call = self.builder.ins().call(new_ref, &[cap]);
                let handle = self.builder.inst_results(call)[0];
                let push_ref = self
                    .obj_module
                    .declare_func_in_func(self.list_push_id, self.builder.func);
                for item in items {
                    let v = self.emit_expr(item)?;
                    self.builder.ins().call(push_ref, &[handle, v]);
                }
                Ok(handle)
            }
            IrExpr::Index { target, index } => {
                let h = self.emit_expr(target)?;
                let i = self.emit_expr(index)?;
                let get_ref = self
                    .obj_module
                    .declare_func_in_func(self.list_get_id, self.builder.func);
                let call = self.builder.ins().call(get_ref, &[h, i]);
                Ok(self.builder.inst_results(call)[0])
            }
            IrExpr::Map(entries) => {
                let cap = self.builder.ins().iconst(I64, entries.len() as i64);
                let new_ref = self
                    .obj_module
                    .declare_func_in_func(self.map_new_id, self.builder.func);
                let call = self.builder.ins().call(new_ref, &[cap]);
                let handle = self.builder.inst_results(call)[0];
                let set_ref = self
                    .obj_module
                    .declare_func_in_func(self.map_set_id, self.builder.func);
                for (k, v) in entries {
                    let kp = self.emit_text_expr(k)?;
                    let vv = self.emit_expr(v)?;
                    self.builder.ins().call(set_ref, &[handle, kp, vv]);
                }
                Ok(handle)
            }
            IrExpr::MapGet { target, key } => {
                let h = self.emit_expr(target)?;
                let kp = self.emit_text_expr(key)?;
                let get_ref = self
                    .obj_module
                    .declare_func_in_func(self.map_get_id, self.builder.func);
                let call = self.builder.ins().call(get_ref, &[h, kp]);
                Ok(self.builder.inst_results(call)[0])
            }
        }
    }
}
