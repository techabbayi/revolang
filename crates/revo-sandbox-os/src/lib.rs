//! OS-level kernel sandbox isolation for untrusted REVOLANG processes.
//!
//! This is the **sole** crate in the REVOLANG workspace permitted to contain narrowly scoped
//! `unsafe` OS FFI calls (for Windows Job Objects). Every other crate remains `unsafe_code = "forbid"`.

#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use thiserror::Error;

/// Resource constraints enforced by the OS sandbox.
#[derive(Debug, Clone)]
pub struct OsSandboxLimits {
    /// Maximum virtual/commit memory allowed for the child process in bytes.
    pub max_memory_bytes: usize,
    /// Maximum concurrent active processes (1 prevents fork bombs).
    pub max_processes: u32,
    /// Wall-clock timeout after which the child process is killed.
    pub timeout: Duration,
    /// Maximum captured stdout/stderr bytes.
    pub max_output_bytes: usize,
}

impl Default for OsSandboxLimits {
    fn default() -> Self {
        Self {
            max_memory_bytes: 64 * 1024 * 1024, // 64 MiB
            max_processes: 1,
            timeout: Duration::from_secs(5),
            max_output_bytes: 1024 * 1024,
        }
    }
}

/// Output captured from a kernel-sandboxed process.
#[derive(Debug, Clone)]
pub struct OsSandboxOutput {
    /// Exit status code if exited normally.
    pub exit_code: Option<i32>,
    /// Captured stdout.
    pub stdout: String,
    /// Captured stderr.
    pub stderr: String,
    /// `true` if terminated due to timeout.
    pub timed_out: bool,
    /// `true` if OS kernel Job Object limits were attached (Windows).
    pub kernel_enforced: bool,
}

/// Errors produced while configuring or running an OS sandbox.
#[derive(Debug, Error)]
pub enum OsSandboxError {
    /// Underlying OS I/O error.
    #[error("sandbox I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// Failed configuring kernel Job Object limits.
    #[error("failed configuring OS sandbox: {0}")]
    Config(String),
}

/// Execute `program` with cleared environment, wall-clock timeout, and Windows Job Object
/// memory/process limits (when running on Windows).
pub fn run_in_os_sandbox(
    program: &Path,
    args: &[&str],
    limits: &OsSandboxLimits,
) -> Result<OsSandboxOutput, OsSandboxError> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .env_clear()
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());

    let mut child = cmd.spawn()?;

    #[cfg(windows)]
    let (job_guard, kernel_enforced) = {
        use std::os::windows::io::AsRawHandle;
        match win_job::JobObject::new_limited(limits.max_memory_bytes, limits.max_processes) {
            Ok(job) => {
                let assigned = job.assign_process(child.as_raw_handle()).is_ok();
                (Some(job), assigned)
            }
            Err(_) => (None, false),
        }
    };

    #[cfg(not(windows))]
    let kernel_enforced = false;

    let started = Instant::now();
    let mut timed_out = false;
    loop {
        if child.try_wait()?.is_some() {
            break;
        }
        if started.elapsed() >= limits.timeout {
            let _ = child.kill();
            timed_out = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }

    let out = child.wait_with_output()?;
    #[cfg(windows)]
    drop(job_guard);

    let trunc = |mut b: Vec<u8>| {
        if b.len() > limits.max_output_bytes {
            b.truncate(limits.max_output_bytes);
        }
        String::from_utf8_lossy(&b).into_owned()
    };

    Ok(OsSandboxOutput {
        exit_code: out.status.code(),
        stdout: trunc(out.stdout),
        stderr: trunc(out.stderr),
        timed_out,
        kernel_enforced,
    })
}

#[cfg(windows)]
mod win_job {
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};
    use std::ptr::null;

    type Handle = *mut c_void;
    type Bool = i32;

    const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS: i32 = 9;
    const JOB_OBJECT_LIMIT_ACTIVE_PROCESS: u32 = 0x0000_0008;
    const JOB_OBJECT_LIMIT_PROCESS_MEMORY: u32 = 0x0000_0100;
    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct JobObjectBasicLimitInformation {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct JobObjectExtendedLimitInformation {
        basic_limit_information: JobObjectBasicLimitInformation,
        io_info: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    extern "system" {
        fn CreateJobObjectW(lp_job_attributes: *const c_void, lp_name: *const u16) -> Handle;
        fn SetInformationJobObject(
            h_job: Handle,
            info_class: i32,
            info: *const c_void,
            info_len: u32,
        ) -> Bool;
        fn AssignProcessToJobObject(h_job: Handle, h_process: Handle) -> Bool;
        fn CloseHandle(h_object: Handle) -> Bool;
    }

    pub struct JobObject(Handle);

    impl JobObject {
        pub fn new_limited(max_mem_bytes: usize, max_procs: u32) -> Result<Self, ()> {
            // SAFETY: Passing null attributes and name creates an unnamed, private Job Object.
            let handle = unsafe { CreateJobObjectW(null(), null()) };
            if handle.is_null() {
                return Err(());
            }
            // SAFETY: Zeroed POD struct required by Win32 SetInformationJobObject.
            let mut info: JobObjectExtendedLimitInformation = unsafe { zeroed() };
            info.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
            info.basic_limit_information.active_process_limit = max_procs;
            info.process_memory_limit = max_mem_bytes;

            // SAFETY: `handle` is valid and `info` points to initialized memory of the exact size.
            let ok = unsafe {
                SetInformationJobObject(
                    handle,
                    JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
                    (&info as *const JobObjectExtendedLimitInformation).cast(),
                    size_of::<JobObjectExtendedLimitInformation>() as u32,
                )
            };
            if ok == 0 {
                // SAFETY: `handle` is owned by us and closing it releases kernel resources.
                unsafe { CloseHandle(handle) };
                return Err(());
            }
            Ok(Self(handle))
        }

        pub fn assign_process(&self, process_handle: Handle) -> Result<(), ()> {
            // SAFETY: Both `self.0` and `process_handle` are valid Win32 handles during this call.
            let ok = unsafe { AssignProcessToJobObject(self.0, process_handle) };
            if ok == 0 {
                Err(())
            } else {
                Ok(())
            }
        }
    }

    impl Drop for JobObject {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: Owned Job Object handle closed exactly once on drop.
                unsafe { CloseHandle(self.0) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_child_inside_os_job_object_sandbox() {
        let limits = OsSandboxLimits::default();
        let (prog, args): (&str, &[&str]) = if cfg!(windows) {
            ("cmd", &["/C", "echo", "revo-sandbox-ok"])
        } else {
            ("echo", &["revo-sandbox-ok"])
        };
        let out = run_in_os_sandbox(Path::new(prog), args, &limits).unwrap();
        assert!(!out.timed_out);
        assert_eq!(out.exit_code, Some(0));
        assert!(out.stdout.contains("revo-sandbox-ok"));
        #[cfg(windows)]
        assert!(out.kernel_enforced, "Windows Job Object should be enforced");
    }
}
