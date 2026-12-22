//! Three-way conformance test: AST Interpreter == Bytecode VM == Native Compiled Executable (Cranelift).

use revo_bytecode::{compile_program, validate_module};
use revo_compiler::{compile_to_executable, BuildOptions};
use revo_interpreter::InterpreterConfig;
use revo_vm::VmConfig;
use std::process::Command;

#[test]
fn three_way_parity_interpreter_vm_native_exe() {
    let src = r#"
        create a function called fib with n : Integer returns Integer {
            if n is at most 1 {
                return n
            }
            return (fib using n minus 1) plus (fib using n minus 2)
        }

        show "REVO Native Compiler Test"
        show fib using 10

        remember total as 0
        repeat i from 1 to 10 {
            if i remainder of 2 is equal to 0 {
                continue
            }
            update total by adding i
        }
        show total
        show total is greater than 20
    "#;

    let parsed = revo_parser::parse(src);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(sem.is_ok(), "{:?}", sem.diagnostics);

    // 1. AST Interpreter
    let interp_out = revo_interpreter::execute_captured(
        &parsed.program,
        InterpreterConfig::default(),
        vec![],
    )
    .expect("interpreter failed")
    .stdout;

    // 2. Bytecode VM
    let bc = compile_program(&parsed.program);
    validate_module(&bc).expect("bytecode validation failed");
    let vm_out = revo_vm::execute_captured(&bc, VmConfig::default(), vec![])
        .expect("vm failed")
        .stdout;

    // 3. Native compiled executable via Cranelift
    let exe_name = if cfg!(windows) {
        "revo_native_parity_test.exe"
    } else {
        "revo_native_parity_test"
    };
    let exe_path = std::env::temp_dir().join(exe_name);
    let artifact = compile_to_executable(
        &parsed.program,
        &BuildOptions {
            output_path: exe_path.clone(),
            release: true,
            debug: false,
        },
    )
    .expect("native compilation failed");
    assert!(artifact.object_size_bytes > 0);

    let output = Command::new(&exe_path)
        .output()
        .expect("failed executing compiled native binary");
    let _ = std::fs::remove_file(&exe_path);
    assert!(
        output.status.success(),
        "native binary failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let native_out: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect();

    assert_eq!(interp_out, vm_out, "interpreter != VM");
    assert_eq!(interp_out, native_out, "interpreter != native compiled executable");
    assert_eq!(
        native_out,
        vec!["REVO Native Compiler Test", "55", "25", "true"]
    );
}

#[test]
fn three_way_parity_f64_arithmetic() {
    let src = r#"
        remember pi as 3.14159
        show pi multiplied by 2.0
        show 10.5 plus 4.5
        show 9.0 divided by 2.0
    "#;
    let parsed = revo_parser::parse(src);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(sem.is_ok(), "{:?}", sem.diagnostics);

    let exe_name = if cfg!(windows) {
        "revo_native_f64_test.exe"
    } else {
        "revo_native_f64_test"
    };
    let exe_path = std::env::temp_dir().join(exe_name);
    compile_to_executable(
        &parsed.program,
        &BuildOptions {
            output_path: exe_path.clone(),
            release: true,
            debug: false,
        },
    )
    .expect("f64 native compilation failed");

    let output = Command::new(&exe_path)
        .output()
        .expect("failed executing f64 native binary");
    let _ = std::fs::remove_file(&exe_path);
    assert!(output.status.success());
    let native_out: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(native_out, vec!["6.28318", "15", "4.5"]);
}

#[test]
fn three_way_parity_text_concatenation() {
    let src = r#"
        remember greeting as "Hello, " plus "REVOLANG!"
        show greeting
        show "A" plus "B" plus "C"
    "#;
    let parsed = revo_parser::parse(src);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(sem.is_ok(), "{:?}", sem.diagnostics);

    let interp_out = revo_interpreter::execute_captured(
        &parsed.program,
        InterpreterConfig::default(),
        vec![],
    )
    .expect("interpreter failed")
    .stdout;

    let exe_name = if cfg!(windows) {
        "revo_native_text_test.exe"
    } else {
        "revo_native_text_test"
    };
    let exe_path = std::env::temp_dir().join(exe_name);
    compile_to_executable(
        &parsed.program,
        &BuildOptions {
            output_path: exe_path.clone(),
            release: true,
            debug: false,
        },
    )
    .expect("text native compilation failed");

    let output = Command::new(&exe_path)
        .output()
        .expect("failed executing text native binary");
    let _ = std::fs::remove_file(&exe_path);
    assert!(output.status.success());
    let native_out: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(interp_out, native_out);
    assert_eq!(native_out, vec!["Hello, REVOLANG!", "ABC"]);
}

#[test]
fn three_way_parity_native_list_indexing() {
    let src = r#"
        remember nums as [10, 20, 30, 40]
        show nums[0]
        show nums[2]
        show nums[1] plus nums[3]
    "#;
    let parsed = revo_parser::parse(src);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(sem.is_ok(), "{:?}", sem.diagnostics);

    let interp_out = revo_interpreter::execute_captured(
        &parsed.program,
        InterpreterConfig::default(),
        vec![],
    )
    .expect("interpreter failed")
    .stdout;

    let exe_name = if cfg!(windows) {
        "revo_native_list_test.exe"
    } else {
        "revo_native_list_test"
    };
    let exe_path = std::env::temp_dir().join(exe_name);
    compile_to_executable(
        &parsed.program,
        &BuildOptions {
            output_path: exe_path.clone(),
            release: true,
            debug: false,
        },
    )
    .expect("list native compilation failed");

    let output = Command::new(&exe_path)
        .output()
        .expect("failed executing list native binary");
    let _ = std::fs::remove_file(&exe_path);
    assert!(output.status.success());
    let native_out: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(interp_out, native_out);
    assert_eq!(native_out, vec!["10", "30", "60"]);
}

#[test]
fn three_way_parity_native_map_lookup() {
    let src = r#"
        remember scores as { "alice": 95, "bob": 82 }
        show scores["alice"]
        show scores["bob"]
        show scores["alice"] plus scores["bob"]
    "#;
    let parsed = revo_parser::parse(src);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(sem.is_ok(), "{:?}", sem.diagnostics);

    let interp_out = revo_interpreter::execute_captured(
        &parsed.program,
        InterpreterConfig::default(),
        vec![],
    )
    .expect("interpreter failed")
    .stdout;

    let exe_name = if cfg!(windows) {
        "revo_native_map_test.exe"
    } else {
        "revo_native_map_test"
    };
    let exe_path = std::env::temp_dir().join(exe_name);
    compile_to_executable(
        &parsed.program,
        &BuildOptions {
            output_path: exe_path.clone(),
            release: true,
            debug: false,
        },
    )
    .expect("map native compilation failed");

    let output = Command::new(&exe_path)
        .output()
        .expect("failed executing map native binary");
    let _ = std::fs::remove_file(&exe_path);
    assert!(output.status.success());
    let native_out: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(interp_out, native_out);
    assert_eq!(native_out, vec!["95", "82", "177"]);
}

#[test]
fn three_way_parity_native_try_catch_and_async_await() {
    let src = r#"
        async create a function called compute_value {
            return 42
        }

        remember v as await compute_value()
        show v

        try {
            show "before"
            throw "boom"
            show "skipped"
        } catch err {
            show err
        } finally {
            show "after"
        }
    "#;
    let parsed = revo_parser::parse(src);
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(sem.is_ok(), "{:?}", sem.diagnostics);

    let exe_name = if cfg!(windows) {
        "revo_native_try_async_test.exe"
    } else {
        "revo_native_try_async_test"
    };
    let exe_path = std::env::temp_dir().join(exe_name);
    compile_to_executable(
        &parsed.program,
        &BuildOptions {
            output_path: exe_path.clone(),
            release: true,
            debug: false,
        },
    )
    .expect("try/async native compilation failed");

    let output = Command::new(&exe_path)
        .output()
        .expect("failed executing try/async native binary");
    let _ = std::fs::remove_file(&exe_path);
    assert!(output.status.success());
    let native_out: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(native_out, vec!["42", "before", "boom", "after"]);
}
