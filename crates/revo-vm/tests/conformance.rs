//! Conformance tests proving identical observable output between the AST interpreter and bytecode VM.

use revo_bytecode::{compile_program, validate_module};
use revo_interpreter::InterpreterConfig;
use revo_vm::VmConfig;

fn assert_parity(src: &str) {
    let parsed = revo_parser::parse(src);
    assert!(
        parsed.diagnostics.is_empty(),
        "parse errors: {:?}",
        parsed.diagnostics
    );
    let sem = revo_semantic::analyze(&parsed.program);
    assert!(sem.is_ok(), "semantic errors: {:?}", sem.diagnostics);

    let interp_out = revo_interpreter::execute_captured(
        &parsed.program,
        InterpreterConfig::default(),
        vec![],
    )
    .expect("interpreter failed")
    .stdout;

    let bc = compile_program(&parsed.program);
    validate_module(&bc).expect("bytecode validation failed");
    let vm_out = revo_vm::execute_captured(&bc, VmConfig::default(), vec![])
        .expect("vm failed")
        .stdout;

    assert_eq!(interp_out, vm_out, "interpreter/VM output mismatch!");
}

#[test]
fn parity_all_examples() {
    assert_parity(include_str!("../../../examples/hello.revo"));
    assert_parity(include_str!("../../../examples/calculator.revo"));
    assert_parity(include_str!("../../../examples/student_management.revo"));
    assert_parity(include_str!("../../../examples/banking_simulation.revo"));
}

#[test]
fn parity_oop_classes_and_inheritance() {
    assert_parity(include_str!("../../../examples/oop_animals.revo"));
}

#[test]
fn parity_match_case_and_otherwise() {
    assert_parity(
        r#"
        remember code as 2
        match code {
            case 1 { show "one" }
            case 2 { show "two" }
            otherwise { show "other" }
        }
        remember label as "gold"
        match label {
            case "silver" { show 10 }
            case "gold" { show 20 }
            otherwise { show 0 }
        }
        match 99 {
            case 1 { show "bad" }
            otherwise { show "fallback" }
        }
        "#,
    );
}

#[test]
fn parity_recursion_loops_and_stdlib() {
    assert_parity(
        r#"
        create a function called fib with n {
            if n is at most 1 {
                return n
            }
            return (fib using n minus 1) plus (fib using n minus 2)
        }
        show fib using 10

        remember sum as 0
        repeat i from 1 to 10 {
            if i remainder of 2 is equal to 0 {
                continue
            }
            update sum by adding i
        }
        show sum
        show uppercase("revolang")
        show length(range(0, 5))
        "#,
    );
}
