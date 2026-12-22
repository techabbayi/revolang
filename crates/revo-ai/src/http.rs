//! Live HTTP adapter implementing `AiProvider` for OpenAI/Groq-compatible endpoints.
//!
//! Reads API keys strictly from environment variables (never hardcoded secrets) and delegates
//! TLS/HTTP transport to the system `curl` binary so no extra HTTP crate is required offline.

use crate::{AiProvider, ProviderConfig};
use serde_json::{json, Value};
use std::process::Command;

/// OpenAI/Groq-compatible live HTTP adapter.
#[derive(Debug, Clone)]
pub struct HttpAiProvider {
    /// Endpoint, model, and env-var key configuration.
    pub config: ProviderConfig,
}

impl HttpAiProvider {
    /// Create a new live adapter from a `ProviderConfig`.
    pub fn new(config: ProviderConfig) -> Self {
        Self { config }
    }
}

impl AiProvider for HttpAiProvider {
    fn name(&self) -> &str {
        &self.config.provider
    }

    fn complete(&self, system_prompt: &str, user_prompt: &str) -> Result<String, String> {
        let api_key = std::env::var(&self.config.api_key_env).map_err(|_| {
            format!(
                "missing API key environment variable `{}`",
                self.config.api_key_env
            )
        })?;
        if api_key.trim().is_empty() {
            return Err(format!(
                "API key environment variable `{}` is empty",
                self.config.api_key_env
            ));
        }

        let payload = json!({
            "model": self.config.model,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ],
            "temperature": 0.2
        });
        let body = serde_json::to_string(&payload).map_err(|e| e.to_string())?;

        let output = Command::new("curl")
            .args([
                "-sS",
                "-X",
                "POST",
                &self.config.endpoint_url,
                "-H",
                "Content-Type: application/json",
                "-H",
                &format!("Authorization: Bearer {api_key}"),
                "-d",
                &body,
            ])
            .output()
            .map_err(|e| format!("failed invoking curl: {e}"))?;

        if !output.status.success() {
            return Err(format!(
                "HTTP request failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        let resp: Value = serde_json::from_slice(&output.stdout)
            .map_err(|e| format!("invalid JSON response from provider: {e}"))?;
        resp.pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(String::from)
            .ok_or_else(|| format!("provider response missing content: {resp}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_api_key_env_fails_cleanly() {
        let mut cfg = ProviderConfig::openai("gpt-4o-mini");
        cfg.api_key_env = "REVO_DEFINITELY_UNSET_TEST_KEY_999".to_string();
        let provider = HttpAiProvider::new(cfg);
        let err = provider.complete("sys", "hello").unwrap_err();
        assert!(err.contains("REVO_DEFINITELY_UNSET_TEST_KEY_999"));
    }
}
