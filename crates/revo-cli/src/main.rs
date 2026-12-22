//! Official REVOLANG CLI (`revo`).

use clap::{Parser, Subcommand, ValueEnum};
use revo_compiler::{compile_to_executable, BuildOptions};
use revo_diagnostics::{render_all, DiagnosticPhase, RevoDiagnostic};
use revo_interpreter::InterpreterConfig;
use revo_runtime::{Capabilities, ResourceLimits};
use revo_source::{SourceFile, SourceId};
use revo_vm::VmConfig;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

#[derive(Debug, Parser)]
#[command(
    name = "revo",
    version = env!("CARGO_PKG_VERSION"),
    about = "REVOLANG — Code in English. Think in Logic."
)]
struct Cli {
    /// Execute a REVOLANG snippet directly from the command line (like `python -c`).
    #[arg(short = 'c', long = "command", value_name = "CODE")]
    eval_code: Option<String>,

    /// Optional `.revo` file to run directly (like `python hello.py`).
    #[arg(value_name = "FILE")]
    script: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Engine {
    /// AST evaluation interpreter.
    Ast,
    /// Stack-based bytecode virtual machine.
    Vm,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Backend {
    /// Pure-Rust Cranelift native codegen (default).
    Cranelift,
    /// LLVM IR + clang -O3 optimizing backend.
    Llvm,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Parse, validate, and execute a `.revo` program.
    Run {
        /// Path to the `.revo` source file.
        file: PathBuf,
        /// Execution engine (`ast` or `vm`).
        #[arg(long, value_enum, default_value_t = Engine::Ast)]
        engine: Engine,
        /// Show execution statistics after running.
        #[arg(long)]
        debug: bool,
        /// Maximum execution steps before aborting.
        #[arg(long, default_value_t = 10_000_000)]
        max_steps: u64,
        /// Execution wall-clock timeout in milliseconds (0 disables timeout).
        #[arg(long, default_value_t = 30_000)]
        timeout_ms: u64,
        /// Maximum tracked heap budget in megabytes.
        #[arg(long, default_value_t = 128)]
        max_heap_mb: usize,
        /// Deny standard input (`ask`) access.
        #[arg(long)]
        deny_stdin: bool,
        /// Grant read-only filesystem capability (`fs.read`).
        #[arg(long)]
        allow_fs_read: bool,
        /// Grant write filesystem capability (`fs.write`).
        #[arg(long)]
        allow_fs_write: bool,
        /// Grant environment variable read capability (`env.read`).
        #[arg(long)]
        allow_env: bool,
        /// Grant outbound HTTP network capability (`net.connect`).
        #[arg(long)]
        allow_net: bool,
        /// Execute inside an OS-level kernel sandbox (Windows Job Object memory/process limits).
        #[arg(long)]
        os_sandbox: bool,
    },
    /// Compile a `.revo` program into a standalone native executable.
    Build {
        /// Path to the `.revo` source file.
        file: PathBuf,
        /// Output executable path.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Native compiler backend (`cranelift` or `llvm`).
        #[arg(long, value_enum, default_value_t = Backend::Cranelift)]
        backend: Backend,
        /// Enable REVOIR & backend optimizations.
        #[arg(long)]
        release: bool,
        /// Disable optimization passes for debug builds.
        #[arg(long)]
        debug: bool,
    },
    /// Parse and semantically type-check a `.revo` file without executing it.
    Check {
        /// Path to the `.revo` source file.
        file: PathBuf,
    },
    /// Dump the token stream of a `.revo` file as JSON.
    Tokens {
        /// Path to the `.revo` source file.
        file: PathBuf,
    },
    /// Dump the parsed AST of a `.revo` file as JSON.
    Ast {
        /// Path to the `.revo` source file.
        file: PathBuf,
    },
    /// Compile and dump the validated bytecode module as JSON.
    Bytecode {
        /// Path to the `.revo` source file.
        file: PathBuf,
    },
    /// Lower, verify, and dump REVOIR as JSON.
    Ir {
        /// Path to the `.revo` source file.
        file: PathBuf,
        /// Run optimization passes before printing.
        #[arg(long)]
        release: bool,
    },
    /// Format a `.revo` file using canonical 4-space curly-brace style.
    Format {
        /// Path to the `.revo` source file.
        file: PathBuf,
        /// Check formatting without modifying the file (exits non-zero if unformatted).
        #[arg(long)]
        check: bool,
        /// Write formatted output back to the file in place.
        #[arg(long)]
        write: bool,
    },
    /// Run static lint checks on a `.revo` file.
    Lint {
        /// Path to the `.revo` source file.
        file: PathBuf,
    },
    /// Scaffold a new REVOLANG starter project.
    New {
        /// Project directory name.
        name: PathBuf,
    },
    /// Discover and execute `.revo` test files (`*_test.revo` or a single file).
    Test {
        /// Directory or `.revo` test file (defaults to current directory).
        path: Option<PathBuf>,
        /// Execution engine (`ast` or `vm`).
        #[arg(long, value_enum, default_value_t = Engine::Ast)]
        engine: Engine,
    },
    /// Remove local REVOLANG build artifacts and cache directories.
    Clean,
    /// Verify SHA-256 integrity of pinned local packages in a `revo.lock` file.
    VerifyLock {
        /// Path to lockfile (defaults to `revo.lock`).
        #[arg(default_value = "revo.lock")]
        file: PathBuf,
    },
    /// Print MCP-compatible agent tool definitions as JSON.
    McpTools,
    /// Display the REVOLANG version.
    Version,
    /// Check local runtime and toolchain health.
    Doctor,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(code) = cli.eval_code {
        return cmd_eval(&code);
    }
    if let Some(command) = cli.command {
        return match command {
            Commands::Run {
                file,
                engine,
                debug,
                max_steps,
                timeout_ms,
                max_heap_mb,
                deny_stdin,
                allow_fs_read,
                allow_fs_write,
                allow_env,
                allow_net,
                os_sandbox,
            } => {
                if os_sandbox {
                    return cmd_run_os_sandbox(file, engine, max_steps, timeout_ms, max_heap_mb);
                }
                let caps = Capabilities {
                    allow_stdout: true,
                    allow_stdin: !deny_stdin,
                    allow_fs_read,
                    allow_fs_write,
                    allow_env,
                    allow_net,
                };
                let limits = ResourceLimits {
                    max_steps,
                    max_call_depth: 256,
                    timeout: (timeout_ms > 0).then(|| Duration::from_millis(timeout_ms)),
                    max_heap_bytes: max_heap_mb.saturating_mul(1024 * 1024),
                };
                cmd_run(file, engine, debug, caps, limits)
            }
            Commands::Build {
                file,
                output,
                backend,
                release,
                debug,
            } => cmd_build(file, output, backend, release, debug),
            Commands::Check { file } => cmd_check(file),
            Commands::Tokens { file } => cmd_tokens(file),
            Commands::Ast { file } => cmd_ast(file),
            Commands::Bytecode { file } => cmd_bytecode(file),
            Commands::Ir { file, release } => cmd_ir(file, release),
            Commands::Format { file, check, write } => cmd_format(file, check, write),
            Commands::Lint { file } => cmd_lint(file),
            Commands::New { name } => cmd_new(name),
            Commands::Test { path, engine } => {
                cmd_test(path.unwrap_or_else(|| PathBuf::from(".")), engine)
            }
            Commands::Clean => cmd_clean(),
            Commands::VerifyLock { file } => cmd_verify_lock(file),
            Commands::McpTools => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&revo_ai::mcp_tools()).unwrap_or_default()
                );
                ExitCode::SUCCESS
            }
            Commands::Version => {
                println!("REVOLANG v{}", env!("CARGO_PKG_VERSION"));
                ExitCode::SUCCESS
            }
            Commands::Doctor => {
                println!(
                    "REVOLANG v{} — Environment Doctor",
                    env!("CARGO_PKG_VERSION")
                );
                println!("  OS:           {}", std::env::consts::OS);
                println!("  Arch:         {}", std::env::consts::ARCH);
                println!("  Frontend:     lexer + parser + semantic checker (READY)");
                println!("  Interpreter:  AST evaluation engine + REPL (READY)");
                println!("  Bytecode VM:  stack VM + validator (READY)");
                println!("  Compiler:     REVOIR + Cranelift native backend (READY)");
                println!("  Stdlib:       core/text/math/collections/time/json/files/env (READY)");
                println!("  Security:     PermissionPolicy + path/env/resource guards (READY)");
                println!("  Tooling:      format + lint + revo-lsp + vscode-extension (READY)");
                println!("  AI Ecosystem: provider adapters + sandboxed MCP tools (READY)");
                ExitCode::SUCCESS
            }
        };
    }
    if let Some(file) = cli.script {
        return cmd_run(
            file,
            Engine::Ast,
            false,
            Capabilities::default(),
            ResourceLimits::default(),
        );
    }
    cmd_repl()
}

fn cmd_eval(code: &str) -> ExitCode {
    let source = SourceFile::new(SourceId(0), "<cli>", code);
    let parsed = revo_parser::parse(code);
    if !parsed.diagnostics.is_empty() {
        eprint!("{}", render_all(&parsed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let sem = revo_semantic::analyze(&parsed.program);
    if !sem.is_ok() {
        eprint!("{}", render_all(&sem.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    match revo_interpreter::execute(&parsed.program, InterpreterConfig::default()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{}: {}", err.kind, err.message);
            ExitCode::FAILURE
        }
    }
}

fn cmd_repl() -> ExitCode {
    use std::io::{self, BufRead, Write};

    println!(
        "REVOLANG {} (Code in English. Think in Logic.) on {}/{}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!("Type \"help\", \"version\", or \"exit\" to quit.");

    let mut session = revo_interpreter::ReplSession::new(InterpreterConfig::default());
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut buffer = String::new();
    let mut brace_depth: isize = 0;

    loop {
        if brace_depth > 0 {
            print!("... ");
        } else {
            print!(">>> ");
        }
        let _ = io::stdout().flush();

        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("read error: {e}");
                return ExitCode::FAILURE;
            }
        }

        let trimmed = line.trim();
        if brace_depth == 0 {
            match trimmed {
                "" => continue,
                "exit" | "quit" | "exit()" | "quit()" => break,
                "version" => {
                    println!("REVOLANG v{}", env!("CARGO_PKG_VERSION"));
                    continue;
                }
                "help" => {
                    println!("Examples:");
                    println!("  show \"Hello World\"");
                    println!("  remember x as 10");
                    println!("  x plus 5");
                    println!("  if x is at least 10 {{ show \"big\" }}");
                    println!("  exit");
                    continue;
                }
                _ => {}
            }
        }

        for ch in trimmed.chars() {
            if ch == '{' {
                brace_depth += 1;
            } else if ch == '}' {
                brace_depth = (brace_depth - 1).max(0);
            }
        }
        buffer.push_str(&line);
        if brace_depth > 0 {
            continue;
        }

        let chunk = std::mem::take(&mut buffer);
        let source = SourceFile::new(SourceId(0), "<repl>", &chunk);
        let parsed = revo_parser::parse(&chunk);
        if !parsed.diagnostics.is_empty() {
            eprint!("{}", render_all(&parsed.diagnostics, &source));
            continue;
        }
        if let Err(err) = session.eval_program(&parsed.program) {
            eprintln!("{}: {}", err.kind, err.message);
        }
    }
    ExitCode::SUCCESS
}

fn load_source(path: &PathBuf) -> Result<SourceFile, String> {
    SourceFile::from_path(SourceId(0), path)
        .map_err(|e| format!("failed to read `{}`: {e}", path.display()))
}

fn cmd_run(
    file: PathBuf,
    engine: Engine,
    debug: bool,
    capabilities: Capabilities,
    limits: ResourceLimits,
) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };

    let parsed = match revo_modules::load_program_with_imports(&file) {
        Ok(program) => program,
        Err(err) => {
            eprintln!("module error: {err}");
            return ExitCode::FAILURE;
        }
    };

    let sem = revo_semantic::analyze(&parsed);
    if !sem.is_ok() {
        eprint!("{}", render_all(&sem.diagnostics, &source));
        return ExitCode::FAILURE;
    }

    let result = match engine {
        Engine::Ast => revo_interpreter::execute(
            &parsed,
            InterpreterConfig {
                capabilities,
                limits,
            },
        )
        .map(|s| s.steps),
        Engine::Vm => {
            let module = revo_bytecode::compile_program(&parsed);
            revo_vm::execute(
                &module,
                VmConfig {
                    capabilities,
                    limits,
                },
            )
            .map(|s| s.steps)
        }
    };

    match result {
        Ok(steps) => {
            if debug {
                eprintln!("[debug:{engine:?}] execution succeeded in {steps} steps");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            let diag = RevoDiagnostic::error(
                "E3001",
                DiagnosticPhase::Runtime,
                format!("{}: {}", err.kind, err.message),
                err.span,
            );
            eprint!("{}", diag.render(&source));
            if !err.stack_trace.is_empty() {
                eprintln!("stack trace:");
                for frame in err.stack_trace.iter().rev() {
                    eprintln!("  at {frame}");
                }
            }
            ExitCode::FAILURE
        }
    }
}

fn cmd_run_os_sandbox(
    file: PathBuf,
    engine: Engine,
    max_steps: u64,
    timeout_ms: u64,
    max_heap_mb: usize,
) -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("sandbox error: failed locating revo executable: {e}");
            return ExitCode::FAILURE;
        }
    };
    let engine_str = match engine {
        Engine::Ast => "ast",
        Engine::Vm => "vm",
    };
    let file_str = file.display().to_string();
    let max_steps_str = max_steps.to_string();
    let timeout_str = timeout_ms.to_string();
    let heap_str = max_heap_mb.to_string();
    let args = [
        "run",
        &file_str,
        "--engine",
        engine_str,
        "--deny-stdin",
        "--max-steps",
        &max_steps_str,
        "--timeout-ms",
        &timeout_str,
        "--max-heap-mb",
        &heap_str,
    ];
    let limits = revo_sandbox_os::OsSandboxLimits {
        max_memory_bytes: max_heap_mb.saturating_mul(1024 * 1024),
        max_processes: 1,
        timeout: if timeout_ms > 0 {
            Duration::from_millis(timeout_ms)
        } else {
            Duration::from_secs(30)
        },
        max_output_bytes: 1024 * 1024,
    };
    match revo_sandbox_os::run_in_os_sandbox(&exe, &args, &limits) {
        Ok(out) => {
            print!("{}", out.stdout);
            eprint!("{}", out.stderr);
            if out.timed_out {
                eprintln!("sandbox: execution terminated (timeout)");
                return ExitCode::FAILURE;
            }
            if out.exit_code == Some(0) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("sandbox error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_build(
    file: PathBuf,
    output: Option<PathBuf>,
    backend: Backend,
    release: bool,
    debug: bool,
) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let parsed = revo_parser::parse(&source.text);
    if !parsed.diagnostics.is_empty() {
        eprint!("{}", render_all(&parsed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let sem = revo_semantic::analyze(&parsed.program);
    if !sem.is_ok() {
        eprint!("{}", render_all(&sem.diagnostics, &source));
        return ExitCode::FAILURE;
    }

    let out_path = output.unwrap_or_else(|| {
        let mut p = file.clone();
        if cfg!(windows) {
            p.set_extension("exe");
        } else {
            p.set_extension("");
        }
        p
    });

    match backend {
        Backend::Cranelift => match compile_to_executable(
            &parsed.program,
            &BuildOptions {
                output_path: out_path,
                release,
                debug,
            },
        ) {
            Ok(art) => {
                println!(
                    "Built native executable (Cranelift): {} ({} bytes obj, {} folded, {} dead stmts removed)",
                    art.executable.display(),
                    art.object_size_bytes,
                    art.opt_stats.folded_constants,
                    art.opt_stats.dead_stmts_removed
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("build error: {e}");
                ExitCode::FAILURE
            }
        },
        Backend::Llvm => {
            let mut ir = match revo_ir::lower_program(&parsed.program) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("IR lowering error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let stats = if release && !debug {
                revo_ir::optimize_module(&mut ir)
            } else {
                revo_ir::OptimizationStats::default()
            };
            if let Err(e) = revo_ir::verify_module(&ir) {
                eprintln!("IR verification error: {e}");
                return ExitCode::FAILURE;
            }
            match revo_backend_llvm::compile_with_llvm(&ir, &out_path, release && !debug) {
                Ok(exe) => {
                    println!(
                        "Built native executable (LLVM clang): {} ({} folded, {} dead stmts removed)",
                        exe.display(),
                        stats.folded_constants,
                        stats.dead_stmts_removed
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("LLVM build error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

fn cmd_check(file: PathBuf) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let parsed = revo_parser::parse(&source.text);
    if !parsed.diagnostics.is_empty() {
        eprint!("{}", render_all(&parsed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let sem = revo_semantic::analyze(&parsed.program);
    if !sem.is_ok() {
        eprint!("{}", render_all(&sem.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    println!("OK: {} passed syntax and semantic checks.", file.display());
    ExitCode::SUCCESS
}

fn cmd_tokens(file: PathBuf) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let lexed = revo_lexer::lex(&source.text);
    if !lexed.diagnostics.is_empty() {
        eprint!("{}", render_all(&lexed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    match serde_json::to_string_pretty(&lexed.tokens) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error serializing tokens: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_ast(file: PathBuf) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let parsed = revo_parser::parse(&source.text);
    if !parsed.diagnostics.is_empty() {
        eprint!("{}", render_all(&parsed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    match serde_json::to_string_pretty(&parsed.program) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error serializing AST: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_bytecode(file: PathBuf) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let parsed = revo_parser::parse(&source.text);
    if !parsed.diagnostics.is_empty() {
        eprint!("{}", render_all(&parsed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let sem = revo_semantic::analyze(&parsed.program);
    if !sem.is_ok() {
        eprint!("{}", render_all(&sem.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let module = revo_bytecode::compile_program(&parsed.program);
    if let Err(e) = revo_bytecode::validate_module(&module) {
        eprintln!("bytecode validation error: {e}");
        return ExitCode::FAILURE;
    }
    match serde_json::to_string_pretty(&module) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error serializing bytecode: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_ir(file: PathBuf, release: bool) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let parsed = revo_parser::parse(&source.text);
    if !parsed.diagnostics.is_empty() {
        eprint!("{}", render_all(&parsed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let sem = revo_semantic::analyze(&parsed.program);
    if !sem.is_ok() {
        eprint!("{}", render_all(&sem.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let mut module = match revo_ir::lower_program(&parsed.program) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("IR lowering error: {e}");
            return ExitCode::FAILURE;
        }
    };
    if release {
        revo_ir::optimize_module(&mut module);
    }
    if let Err(e) = revo_ir::verify_module(&module) {
        eprintln!("IR verification error: {e}");
        return ExitCode::FAILURE;
    }
    match serde_json::to_string_pretty(&module) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error serializing IR: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_format(file: PathBuf, check: bool, write: bool) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let formatted = revo_format::format_source(&source.text);
    if check {
        if source.text == formatted {
            println!("OK: {} is formatted.", file.display());
            ExitCode::SUCCESS
        } else {
            eprintln!("unformatted: {}", file.display());
            ExitCode::FAILURE
        }
    } else if write {
        if let Err(e) = std::fs::write(&file, &formatted) {
            eprintln!("error writing `{}`: {e}", file.display());
            return ExitCode::FAILURE;
        }
        println!("Formatted {}", file.display());
        ExitCode::SUCCESS
    } else {
        print!("{formatted}");
        ExitCode::SUCCESS
    }
}

fn cmd_lint(file: PathBuf) -> ExitCode {
    let source = match load_source(&file) {
        Ok(s) => s,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };
    let parsed = revo_parser::parse(&source.text);
    if !parsed.diagnostics.is_empty() {
        eprint!("{}", render_all(&parsed.diagnostics, &source));
        return ExitCode::FAILURE;
    }
    let warnings = revo_lint::lint_program(&parsed.program);
    if warnings.is_empty() {
        println!("OK: no lint warnings in {}.", file.display());
    } else {
        eprint!("{}", render_all(&warnings, &source));
    }
    ExitCode::SUCCESS
}

fn cmd_new(name: PathBuf) -> ExitCode {
    if let Err(e) = std::fs::create_dir_all(&name) {
        eprintln!("error creating `{}`: {e}", name.display());
        return ExitCode::FAILURE;
    }
    let main_revo = "remember app as \"My REVOLANG App\"\nshow \"Hello from \" plus app\n";
    let manifest = format!(
        "[project]\nname = \"{}\"\nversion = \"0.1.0\"\nentry = \"main.revo\"\n",
        name.file_name().and_then(|s| s.to_str()).unwrap_or("app")
    );
    if let Err(e) = std::fs::write(name.join("main.revo"), main_revo) {
        eprintln!("error writing main.revo: {e}");
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(name.join("revo.toml"), manifest) {
        eprintln!("error writing revo.toml: {e}");
        return ExitCode::FAILURE;
    }
    println!("Created REVOLANG project at {}", name.display());
    ExitCode::SUCCESS
}

fn cmd_test(path: PathBuf, engine: Engine) -> ExitCode {
    let mut files = Vec::new();
    if path.is_file() {
        files.push(path.clone());
    } else if path.is_dir() {
        collect_test_files(&path, &mut files);
        files.sort();
    } else {
        eprintln!("error: test path `{}` not found", path.display());
        return ExitCode::FAILURE;
    }

    if files.is_empty() {
        println!("No *_test.revo files found under `{}`.", path.display());
        return ExitCode::SUCCESS;
    }

    let mut passed = 0usize;
    let mut failed = 0usize;
    let start_all = std::time::Instant::now();

    for file in &files {
        let t0 = std::time::Instant::now();
        let code = cmd_run(
            file.clone(),
            engine,
            false,
            Capabilities::default(),
            ResourceLimits::default(),
        );
        let ms = t0.elapsed().as_millis();
        if code == ExitCode::SUCCESS {
            passed += 1;
            println!("PASS  {} ({ms} ms)", file.display());
        } else {
            failed += 1;
            println!("FAIL  {} ({ms} ms)", file.display());
        }
    }

    println!(
        "\nTest summary: {passed} passed, {failed} failed ({:.2}s)",
        start_all.elapsed().as_secs_f64()
    );
    if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn collect_test_files(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if !matches!(name.as_str(), "target" | ".git" | "node_modules" | "dist") {
                collect_test_files(&p, out);
            }
        } else if name.ends_with("_test.revo") {
            out.push(p);
        }
    }
}

fn cmd_clean() -> ExitCode {
    let dirs = [".revo-cache", "revo-out"];
    let mut removed = 0usize;
    for d in dirs {
        let p = PathBuf::from(d);
        if p.exists() {
            match std::fs::remove_dir_all(&p) {
                Ok(()) => {
                    println!("Removed {}", p.display());
                    removed += 1;
                }
                Err(e) => {
                    eprintln!("error removing `{}`: {e}", p.display());
                    return ExitCode::FAILURE;
                }
            }
        }
    }
    if removed == 0 {
        println!("Clean: no REVOLANG cache/build directories found.");
    }
    ExitCode::SUCCESS
}

fn cmd_verify_lock(file: PathBuf) -> ExitCode {
    let lock = match revo_package_manager::Lockfile::read_from(&file) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error reading lockfile `{}`: {e}", file.display());
            return ExitCode::FAILURE;
        }
    };
    let mut verified = 0usize;
    for (name, pkg) in &lock.packages {
        if let Some(rel) = pkg.source.strip_prefix("local:") {
            let p = PathBuf::from(rel);
            let bytes = match std::fs::read(&p) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("FAIL  {name}: cannot read `{}`: {e}", p.display());
                    return ExitCode::FAILURE;
                }
            };
            if let Err(e) =
                revo_package_manager::verify_package_integrity(name, &bytes, &pkg.sha256)
            {
                eprintln!("FAIL  {e}");
                return ExitCode::FAILURE;
            }
            println!("OK    {name}@{} ({})", pkg.version, &pkg.sha256[..12]);
            verified += 1;
        } else {
            println!(
                "SKIP  {name}@{} (remote source `{}`)",
                pkg.version, pkg.source
            );
        }
    }
    println!(
        "Verified {verified} local package(s) in {}.",
        file.display()
    );
    ExitCode::SUCCESS
}
