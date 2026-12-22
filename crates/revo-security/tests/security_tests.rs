//! Security and adversarial hardening tests for REVOLANG.

use revo_bytecode::{
    validate_module, BytecodeModule, Constant, FunctionChunk, Instruction, OpCode,
};
use revo_security::PermissionPolicy;
use revo_source::Span;
use std::path::Path;

#[test]
fn malformed_sources_never_panic_frontend() {
    let inputs = [
        "",
        "{{{[[[(((",
        "remember",
        "create a function",
        "\"unterminated string",
        "/* nested /* unterminated",
        "if true { if true { if true { if true { show 1",
        "9999999999999999999999999999999999999999999",
        "update 123 to 456",
        "try { show 1 }",
    ];
    for src in inputs {
        let parsed = revo_parser::parse(src);
        let _ = revo_semantic::analyze(&parsed.program);
    }
}

#[test]
fn tampered_bytecode_is_rejected_by_validator() {
    let bad_jump = BytecodeModule {
        constants: vec![],
        functions: vec![FunctionChunk {
            name: "<main>".into(),
            params: vec![],
            code: vec![Instruction {
                op: OpCode::Jump(999),
                span: Span::default(),
            }],
        }],
        classes: vec![],
    };
    assert!(validate_module(&bad_jump).is_err());

    let bad_const = BytecodeModule {
        constants: vec![Constant::Integer(1)],
        functions: vec![FunctionChunk {
            name: "<main>".into(),
            params: vec![],
            code: vec![Instruction {
                op: OpCode::LoadConst(42),
                span: Span::default(),
            }],
        }],
        classes: vec![],
    };
    assert!(validate_module(&bad_const).is_err());
}

#[test]
fn sandbox_policy_blocks_traversal_and_unauthorized_env() {
    let mut policy = PermissionPolicy::sandboxed();
    assert!(policy.check_path(Path::new("/tmp/a.revo"), false).is_err());
    assert!(policy.check_env("SECRET_KEY").is_err());

    policy.allowed_read_paths.push("/workspace".into());
    assert!(policy
        .check_path(Path::new("/workspace/main.revo"), false)
        .is_ok());
    assert!(policy
        .check_path(Path::new("/workspace/../etc/passwd"), false)
        .is_err());
    assert!(policy
        .check_path(Path::new("/other/file.revo"), false)
        .is_err());
}

#[test]
fn excessive_nesting_hits_parser_depth_limit_without_overflow() {
    let mut src = String::new();
    for _ in 0..200 {
        src.push_str("if true { ");
    }
    src.push_str("show 1");
    for _ in 0..200 {
        src.push_str(" }");
    }
    let parsed = revo_parser::parse(&src);
    assert!(parsed.diagnostics.iter().any(|d| d.code == "E1099"));
}

#[test]
fn http_get_blocks_ssrf_and_non_http_schemes() {
    let blocked = [
        "http://127.0.0.1/admin",
        "http://localhost:8080/internal",
        "http://[::1]/secret",
        "http://0.0.0.0/",
        "http://169.254.169.254/latest/meta-data/",
        "http://10.0.0.1/router",
        "http://192.168.1.1/",
        "file:///etc/passwd",
        "gopher://127.0.0.1:6379/_INFO",
    ];
    for url in blocked {
        assert!(
            revo_stdlib::validate_http_url(url).is_err(),
            "expected SSRF guard to block `{url}`"
        );
    }
    assert!(revo_stdlib::validate_http_url("https://example.com").is_ok());
}

#[test]
fn base64_decode_rejects_malformed_input() {
    let caps = revo_runtime::Capabilities::default();
    let err = revo_stdlib::call_stdlib(
        "base64_decode",
        vec![revo_runtime::Value::Text("not!valid!b64".into())],
        &caps,
        Span::default(),
    )
    .unwrap_err();
    assert_eq!(err.kind, "ValueError");
}
