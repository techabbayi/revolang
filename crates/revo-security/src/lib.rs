//! Capability-based security policy, path traversal protection, and sandbox profiles for REVOLANG.

use revo_runtime::{Capabilities, ResourceLimits};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;
use thiserror::Error;

/// Structured security policy errors.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum SecurityError {
    /// Requested capability was not granted by the active policy.
    #[error("permission denied: capability `{0}` is not granted")]
    PermissionDenied(String),
    /// Path contained traversal segments (`..`) or fell outside allowed root prefixes.
    #[error("path policy violation for `{0}`: {1}")]
    PathViolation(String, String),
}

/// Fine-grained permission policy for executing REVOLANG programs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionPolicy {
    /// Allow writing to stdout (`io.stdout`).
    pub allow_stdout: bool,
    /// Allow reading from stdin (`io.stdin`).
    pub allow_stdin: bool,
    /// Allow reading files under the specified root directories (empty = denied).
    pub allowed_read_paths: Vec<PathBuf>,
    /// Allow writing files under the specified root directories (empty = denied).
    pub allowed_write_paths: Vec<PathBuf>,
    /// Allow reading specific environment variables (empty = denied).
    pub allowed_env_vars: Vec<String>,
    /// Resource limits enforced during execution.
    pub max_steps: u64,
    /// Maximum call stack depth.
    pub max_call_depth: usize,
    /// Execution timeout in milliseconds (`0` = no timeout).
    pub timeout_ms: u64,
    /// Maximum tracked heap bytes.
    pub max_heap_bytes: usize,
}

impl PermissionPolicy {
    /// Strict deny-by-default sandbox profile for untrusted or AI-generated code.
    pub fn sandboxed() -> Self {
        Self {
            allow_stdout: true,
            allow_stdin: false,
            allowed_read_paths: Vec::new(),
            allowed_write_paths: Vec::new(),
            allowed_env_vars: Vec::new(),
            max_steps: 200_000,
            max_call_depth: 64,
            timeout_ms: 2_000,
            max_heap_bytes: 16 * 1024 * 1024,
        }
    }

    /// Standard local development profile (interactive I/O allowed, FS/env still explicit).
    pub fn local_dev() -> Self {
        Self {
            allow_stdout: true,
            allow_stdin: true,
            allowed_read_paths: Vec::new(),
            allowed_write_paths: Vec::new(),
            allowed_env_vars: Vec::new(),
            max_steps: 10_000_000,
            max_call_depth: 256,
            timeout_ms: 30_000,
            max_heap_bytes: 128 * 1024 * 1024,
        }
    }

    /// Convert to runtime `Capabilities`.
    pub fn to_capabilities(&self) -> Capabilities {
        Capabilities {
            allow_stdout: self.allow_stdout,
            allow_stdin: self.allow_stdin,
            allow_fs_read: !self.allowed_read_paths.is_empty(),
            allow_fs_write: !self.allowed_write_paths.is_empty(),
            allow_env: !self.allowed_env_vars.is_empty(),
            allow_net: false,
        }
    }

    /// Convert to runtime `ResourceLimits`.
    pub fn to_limits(&self) -> ResourceLimits {
        ResourceLimits {
            max_steps: self.max_steps,
            max_call_depth: self.max_call_depth,
            timeout: (self.timeout_ms > 0).then(|| Duration::from_millis(self.timeout_ms)),
            max_heap_bytes: self.max_heap_bytes,
        }
    }

    /// Verify that a filesystem path is safe (no `..` traversal) and within an allowed root.
    pub fn check_path(&self, path: &Path, write: bool) -> Result<(), SecurityError> {
        let cap = if write { "fs.write" } else { "fs.read" };
        let roots = if write {
            &self.allowed_write_paths
        } else {
            &self.allowed_read_paths
        };
        if roots.is_empty() {
            return Err(SecurityError::PermissionDenied(cap.to_string()));
        }
        if path.components().any(|c| matches!(c, Component::ParentDir)) {
            return Err(SecurityError::PathViolation(
                path.display().to_string(),
                "parent directory traversal (`..`) is forbidden".to_string(),
            ));
        }
        if roots.iter().any(|root| path.starts_with(root)) {
            Ok(())
        } else {
            Err(SecurityError::PathViolation(
                path.display().to_string(),
                "path is outside allowed policy roots".to_string(),
            ))
        }
    }

    /// Verify whether reading environment variable `key` is permitted.
    pub fn check_env(&self, key: &str) -> Result<(), SecurityError> {
        if self.allowed_env_vars.iter().any(|k| k == key || k == "*") {
            Ok(())
        } else {
            Err(SecurityError::PermissionDenied(format!("env.read:{key}")))
        }
    }
}

/// Output captured from a policy-isolated subprocess execution.
#[derive(Debug, Clone)]
pub struct SandboxedProcessOutput {
    /// Exit code if the process exited normally.
    pub exit_code: Option<i32>,
    /// Captured stdout (truncated to `max_output_bytes`).
    pub stdout: String,
    /// Captured stderr (truncated to `max_output_bytes`).
    pub stderr: String,
    /// `true` if the process was forcefully killed after exceeding `timeout_ms`.
    pub timed_out: bool,
}

/// Execute a binary in a restricted subprocess with cleared environment (`env_clear()`),
/// explicit allowlisted environment variables, and hard wall-clock timeout termination.
pub fn run_sandboxed_process(
    program: &Path,
    args: &[&str],
    policy: &PermissionPolicy,
    max_output_bytes: usize,
) -> Result<SandboxedProcessOutput, std::io::Error> {
    use std::process::{Command, Stdio};
    use std::time::Instant;

    let mut cmd = Command::new(program);
    cmd.args(args)
        .env_clear()
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());

    for var in &policy.allowed_env_vars {
        if var != "*" {
            if let Ok(val) = std::env::var(var) {
                cmd.env(var, val);
            }
        }
    }

    let mut child = cmd.spawn()?;
    let timeout = (policy.timeout_ms > 0).then(|| Duration::from_millis(policy.timeout_ms));
    let started = Instant::now();
    let mut timed_out = false;

    loop {
        if child.try_wait()?.is_some() {
            break;
        }
        if let Some(limit) = timeout {
            if started.elapsed() >= limit {
                let _ = child.kill();
                timed_out = true;
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }

    let out = child.wait_with_output()?;
    let truncate = |mut bytes: Vec<u8>| -> String {
        if bytes.len() > max_output_bytes {
            bytes.truncate(max_output_bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    };

    Ok(SandboxedProcessOutput {
        exit_code: out.status.code(),
        stdout: truncate(out.stdout),
        stderr: truncate(out.stderr),
        timed_out,
    })
}
