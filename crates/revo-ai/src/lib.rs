//! Modular, provider-independent AI-native development ecosystem for REVOLANG.
//!
//! REVOLANG has **zero** AI runtime dependency. This crate provides:
//! - Provider-independent adapter configuration (OpenAI, Gemini, Groq compatible; no hardcoded keys).
//! - Mandatory validation pipeline for AI-generated `.revo` code (Section 8.5).
//! - Diagnostic-aware prompt builders.
//! - MCP-compatible controlled agent tool definitions and dispatcher.

/// Live HTTP provider adapter reading API keys strictly from environment variables.
pub mod http;

use revo_diagnostics::{RevoDiagnostic, Severity};
use revo_interpreter::InterpreterConfig;
use revo_security::PermissionPolicy;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Provider-independent LLM endpoint configuration (no hardcoded secrets).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// Provider identifier (e.g. `openai`, `gemini`, `groq`).
    pub provider: String,
    /// Model name.
    pub model: String,
    /// API endpoint URL.
    pub endpoint_url: String,
    /// Name of the environment variable holding the API key.
    pub api_key_env: String,
}

impl ProviderConfig {
    /// OpenAI-compatible default configuration.
    pub fn openai(model: impl Into<String>) -> Self {
        Self {
            provider: "openai".to_string(),
            model: model.into(),
            endpoint_url: "https://api.openai.com/v1/chat/completions".to_string(),
            api_key_env: "OPENAI_API_KEY".to_string(),
        }
    }

    /// Google Gemini-compatible default configuration.
    pub fn gemini(model: impl Into<String>) -> Self {
        Self {
            provider: "gemini".to_string(),
            model: model.into(),
            endpoint_url: "https://generativelanguage.googleapis.com/v1beta".to_string(),
            api_key_env: "GEMINI_API_KEY".to_string(),
        }
    }

    /// Groq-compatible default configuration.
    pub fn groq(model: impl Into<String>) -> Self {
        Self {
            provider: "groq".to_string(),
            model: model.into(),
            endpoint_url: "https://api.groq.com/openai/v1/chat/completions".to_string(),
            api_key_env: "GROQ_API_KEY".to_string(),
        }
    }
}

/// Trait implemented by pluggable AI provider adapters.
pub trait AiProvider {
    /// Human-readable provider name.
    fn name(&self) -> &str;
    /// Send a structured prompt and return the generated text response.
    fn complete(&self, system_prompt: &str, user_prompt: &str) -> Result<String, String>;
}

/// Validation result produced for AI-generated `.revo` code before any execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    /// `true` only if parsing, semantic analysis, and bytecode validation all succeed.
    pub valid: bool,
    /// All errors and lint warnings collected.
    pub diagnostics: Vec<RevoDiagnostic>,
    /// Formatted version of the source code when syntactically valid.
    pub formatted_source: Option<String>,
}

/// Enforce the mandatory REVOLANG AI-code validation pipeline (parse -> semantic -> lint -> bytecode validate).
pub fn validate_generated_code(source: &str) -> ValidationReport {
    let parsed = revo_parser::parse(source);
    let mut diagnostics = parsed.diagnostics.clone();
    if !diagnostics.is_empty() {
        return ValidationReport {
            valid: false,
            diagnostics,
            formatted_source: None,
        };
    }

    let sem = revo_semantic::analyze(&parsed.program);
    diagnostics.extend(sem.diagnostics);
    diagnostics.extend(revo_lint::lint_program(&parsed.program));

    let has_errors = diagnostics.iter().any(|d| d.severity == Severity::Error);
    if has_errors {
        return ValidationReport {
            valid: false,
            diagnostics,
            formatted_source: Some(revo_format::format_source(source)),
        };
    }

    let bc = revo_bytecode::compile_program(&parsed.program);
    if let Err(err) = revo_bytecode::validate_module(&bc) {
        diagnostics.push(RevoDiagnostic::error(
            "E4001",
            revo_diagnostics::DiagnosticPhase::Semantic,
            format!("bytecode validation failed: {err}"),
            revo_source::Span::default(),
        ));
        return ValidationReport {
            valid: false,
            diagnostics,
            formatted_source: Some(revo_format::format_source(source)),
        };
    }

    ValidationReport {
        valid: true,
        diagnostics,
        formatted_source: Some(revo_format::format_source(source)),
    }
}

/// Build a structured diagnostic-explanation prompt for any AI provider.
pub fn build_diagnostic_prompt(source: &str, diagnostics: &[RevoDiagnostic]) -> String {
    let mut prompt = String::from(
        "Explain the following REVOLANG diagnostics and suggest valid curly-brace `.revo` fixes.\n\nSource:\n```text\n",
    );
    prompt.push_str(source);
    prompt.push_str("\n```\n\nDiagnostics:\n");
    for d in diagnostics {
        prompt.push_str(&format!("- [{}] {}\n", d.code, d.message));
    }
    prompt
}

/// Return MCP-compatible tool schema definitions exposed by REVOLANG.
pub fn mcp_tools() -> Value {
    json!([
        {
            "name": "revo_check",
            "description": "Parse, semantically type-check, lint, and validate bytecode for a REVOLANG program.",
            "inputSchema": {
                "type": "object",
                "properties": { "code": { "type": "string" } },
                "required": ["code"]
            }
        },
        {
            "name": "revo_format",
            "description": "Format REVOLANG source code using canonical 4-space curly-brace style.",
            "inputSchema": {
                "type": "object",
                "properties": { "code": { "type": "string" } },
                "required": ["code"]
            }
        },
        {
            "name": "revo_run_sandboxed",
            "description": "Validate and execute REVOLANG code inside the strict deny-by-default sandbox policy.",
            "inputSchema": {
                "type": "object",
                "properties": { "code": { "type": "string" } },
                "required": ["code"]
            }
        }
    ])
}

/// Execute a controlled MCP tool call, strictly enforcing compiler validation and `PermissionPolicy`.
pub fn handle_mcp_call(
    tool_name: &str,
    args: &Value,
    policy: &PermissionPolicy,
) -> Result<Value, String> {
    let code = args
        .get("code")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing string field `code`".to_string())?;

    match tool_name {
        "revo_check" => {
            let report = validate_generated_code(code);
            serde_json::to_value(report).map_err(|e| e.to_string())
        }
        "revo_format" => Ok(json!({ "formatted": revo_format::format_source(code) })),
        "revo_run_sandboxed" => {
            let report = validate_generated_code(code);
            if !report.valid {
                return Ok(json!({
                    "executed": false,
                    "validation": report
                }));
            }
            let parsed = revo_parser::parse(code);
            let config = InterpreterConfig {
                capabilities: policy.to_capabilities(),
                limits: policy.to_limits(),
            };
            match revo_interpreter::execute_captured(&parsed.program, config, vec![]) {
                Ok(summary) => Ok(json!({
                    "executed": true,
                    "stdout": summary.stdout,
                    "steps": summary.steps
                })),
                Err(err) => Ok(json!({
                    "executed": false,
                    "error": { "kind": err.kind, "message": err.message }
                })),
            }
        }
        other => Err(format!("unknown MCP tool `{other}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_sandbox_validates_and_runs_safe_code() {
        let policy = PermissionPolicy::sandboxed();
        let res = handle_mcp_call(
            "revo_run_sandboxed",
            &json!({ "code": "show \"hello from agent\"" }),
            &policy,
        )
        .unwrap();
        assert_eq!(res["executed"], true);
        assert_eq!(res["stdout"], json!(["hello from agent"]));
    }

    #[test]
    fn mcp_sandbox_blocks_invalid_and_unauthorized_code() {
        let policy = PermissionPolicy::sandboxed();
        let bad_type = handle_mcp_call(
            "revo_run_sandboxed",
            &json!({ "code": "remember x as 1 plus \"2\"" }),
            &policy,
        )
        .unwrap();
        assert_eq!(bad_type["executed"], false);

        let unauth_fs = handle_mcp_call(
            "revo_run_sandboxed",
            &json!({ "code": "show file_read(\"Cargo.toml\")" }),
            &policy,
        )
        .unwrap();
        assert_eq!(unauth_fs["executed"], false);
        assert_eq!(unauth_fs["error"]["kind"], "PermissionError");
    }
}
