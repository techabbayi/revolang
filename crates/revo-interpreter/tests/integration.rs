//! End-to-end integration tests for the REVOLANG frontend, semantic checker, and interpreter.

use revo_interpreter::{execute_captured, InterpreterConfig};
use revo_runtime::{Capabilities, ResourceLimits};
use std::time::Duration;

fn run_ok(src: &str, stdin: Vec<&str>) -> Vec<String> {
    let parsed = revo_parser::parse(src);
    assert!(
        parsed.diagnostics.is_empty(),
        "unexpected parse errors: {:?}",
        parsed.diagnostics
    );
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(
        sem.is_ok(),
        "unexpected semantic errors: {:?}",
        sem.diagnostics
    );
    execute_captured(
        &parsed.program,
        InterpreterConfig::default(),
        stdin.into_iter().map(String::from).collect(),
    )
    .expect("unexpected runtime error")
    .stdout
}

#[test]
fn whitespace_formatting_produces_identical_output() {
    let multiline = r#"
        remember score as 85
        if score is at least 80 {
            show "pass"
            if score is at least 90 {
                show "honors"
            } otherwise {
                show "merit"
            }
        } otherwise {
            show "fail"
        }
    "#;
    let singleline = r#"remember score as 85; if score is at least 80 { show "pass"; if score is at least 90 { show "honors" } otherwise { show "merit" } } otherwise { show "fail" }"#;
    assert_eq!(run_ok(multiline, vec![]), run_ok(singleline, vec![]));
}

#[test]
fn closures_capture_mutable_state() {
    let src = r#"
        remember count as 0
        create a function called inc with amount = 1 {
            update count by adding amount
            return count
        }
        show inc()
        show inc using 5
        show count
    "#;
    assert_eq!(run_ok(src, vec![]), vec!["1", "6", "6"]);
}

#[test]
fn ask_reads_scripted_stdin_and_respects_capability_denial() {
    let src = r#"
        ask name with "Name: "
        show "Hello " plus name
    "#;
    assert_eq!(run_ok(src, vec!["Vijay"]), vec!["Hello Vijay"]);

    let parsed = revo_parser::parse(src);
    let config = InterpreterConfig {
        capabilities: Capabilities {
            allow_stdout: true,
            allow_stdin: false,
            ..Capabilities::default()
        },
        limits: ResourceLimits::default(),
    };
    let err = execute_captured(&parsed.program, config, vec!["Vijay".into()]).unwrap_err();
    assert_eq!(err.kind, "PermissionError");
}

#[test]
fn enforces_step_limit_on_infinite_loop() {
    let parsed = revo_parser::parse("while true { remember x as 1 }");
    let config = InterpreterConfig {
        capabilities: Capabilities::default(),
        limits: ResourceLimits {
            max_steps: 500,
            max_call_depth: 64,
            timeout: Some(Duration::from_secs(5)),
            max_heap_bytes: 1024 * 1024,
        },
    };
    let err = execute_captured(&parsed.program, config, vec![]).unwrap_err();
    assert_eq!(err.kind, "ResourceLimitError");
}

#[test]
fn enforces_recursion_depth_limit() {
    let parsed = revo_parser::parse(
        r#"
        create a function called recurse with n {
            return recurse using n plus 1
        }
        recurse using 0
        "#,
    );
    let config = InterpreterConfig {
        capabilities: Capabilities::default(),
        limits: ResourceLimits {
            max_steps: 100_000,
            max_call_depth: 32,
            timeout: Some(Duration::from_secs(5)),
            max_heap_bytes: 1024 * 1024,
        },
    };
    let err = execute_captured(&parsed.program, config, vec![]).unwrap_err();
    assert_eq!(err.kind, "StackOverflowError");
}

#[test]
fn short_circuit_logical_operators_work() {
    let src = r#"
        remember zero as 0
        if false and (10 divided by zero is equal to 1) {
            show "bad"
        } otherwise {
            show "and-short-circuit-ok"
        }
        if true or (10 divided by zero is equal to 1) {
            show "or-short-circuit-ok"
        }
    "#;
    assert_eq!(
        run_ok(src, vec![]),
        vec!["and-short-circuit-ok", "or-short-circuit-ok"]
    );
}

#[test]
fn all_example_programs_execute_cleanly() {
    let examples = [
        include_str!("../../../examples/hello.revo"),
        include_str!("../../../examples/calculator.revo"),
        include_str!("../../../examples/student_management.revo"),
        include_str!("../../../examples/banking_simulation.revo"),
    ];
    for (idx, src) in examples.iter().enumerate() {
        let out = run_ok(src, vec![]);
        assert!(!out.is_empty(), "example {idx} produced no output");
    }
}
