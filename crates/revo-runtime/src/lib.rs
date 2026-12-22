//! Runtime values, lexical environments, capabilities, and resource limits for REVOLANG.

use revo_ast::{Block, Param};
use revo_source::Span;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};
use thiserror::Error;

/// Capability flags controlling host access for a REVOLANG runtime instance.
#[derive(Debug, Clone)]
pub struct Capabilities {
    /// Allow `show` output to stdout.
    pub allow_stdout: bool,
    /// Allow `ask` input from stdin.
    pub allow_stdin: bool,
    /// Allow reading files from disk (`file_read`, `path_exists`).
    pub allow_fs_read: bool,
    /// Allow writing files to disk (`file_write`).
    pub allow_fs_write: bool,
    /// Allow reading environment variables (`env_get`).
    pub allow_env: bool,
    /// Allow outbound network requests (`http_get`).
    pub allow_net: bool,
}

impl Default for Capabilities {
    fn default() -> Self {
        Self {
            allow_stdout: true,
            allow_stdin: true,
            allow_fs_read: false,
            allow_fs_write: false,
            allow_env: false,
            allow_net: false,
        }
    }
}

/// Configurable execution safety limits.
#[derive(Debug, Clone)]
pub struct ResourceLimits {
    /// Maximum AST evaluation steps before aborting.
    pub max_steps: u64,
    /// Maximum function call stack depth.
    pub max_call_depth: usize,
    /// Optional wall-clock execution timeout.
    pub timeout: Option<Duration>,
    /// Maximum tracked heap bytes for dynamically allocated collections/strings.
    pub max_heap_bytes: usize,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_steps: 10_000_000,
            max_call_depth: 256,
            timeout: Some(Duration::from_secs(30)),
            max_heap_bytes: 128 * 1024 * 1024, // 128 MiB
        }
    }
}

/// Runtime execution guard tracking steps, call depth, elapsed time, and heap budget.
#[derive(Debug)]
pub struct ExecutionGuard {
    limits: ResourceLimits,
    started_at: Instant,
    steps: u64,
    call_depth: usize,
    heap_bytes: usize,
}

impl ExecutionGuard {
    /// Create a new guard starting now.
    pub fn new(limits: ResourceLimits) -> Self {
        Self {
            limits,
            started_at: Instant::now(),
            steps: 0,
            call_depth: 0,
            heap_bytes: 0,
        }
    }

    /// Record a single execution step and enforce step/timeout limits.
    pub fn tick(&mut self, span: Span) -> Result<(), RuntimeError> {
        self.steps = self.steps.saturating_add(1);
        if self.steps > self.limits.max_steps {
            return Err(RuntimeError::new(
                "ResourceLimitError",
                format!("execution exceeded step limit ({})", self.limits.max_steps),
                span,
            ));
        }
        // Check wall-clock time periodically to avoid syscall overhead on every step.
        if self.steps.is_multiple_of(4096) {
            if let Some(timeout) = self.limits.timeout {
                if self.started_at.elapsed() > timeout {
                    return Err(RuntimeError::new(
                        "ResourceLimitError",
                        format!("execution timed out after {:?}", timeout),
                        span,
                    ));
                }
            }
        }
        Ok(())
    }

    /// Enter a function call frame and enforce recursion depth.
    pub fn enter_call(&mut self, span: Span) -> Result<(), RuntimeError> {
        if self.call_depth >= self.limits.max_call_depth {
            return Err(RuntimeError::new(
                "StackOverflowError",
                format!(
                    "maximum call depth ({}) exceeded",
                    self.limits.max_call_depth
                ),
                span,
            ));
        }
        self.call_depth += 1;
        Ok(())
    }

    /// Leave a function call frame.
    pub fn leave_call(&mut self) {
        self.call_depth = self.call_depth.saturating_sub(1);
    }

    /// Charge bytes against the runtime heap budget.
    pub fn charge_heap(&mut self, bytes: usize, span: Span) -> Result<(), RuntimeError> {
        self.heap_bytes = self.heap_bytes.saturating_add(bytes);
        if self.heap_bytes > self.limits.max_heap_bytes {
            return Err(RuntimeError::new(
                "MemoryLimitError",
                format!(
                    "heap allocation exceeded limit ({} bytes)",
                    self.limits.max_heap_bytes
                ),
                span,
            ));
        }
        Ok(())
    }

    /// Number of execution steps completed so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Current tracked heap bytes.
    pub fn heap_bytes(&self) -> usize {
        self.heap_bytes
    }

    /// Reclaim tracked heap bytes after cycle collection.
    pub fn release_heap(&mut self, bytes: usize) {
        self.heap_bytes = self.heap_bytes.saturating_sub(bytes);
    }

    /// Compute the remaining resource budget to propagate to a spawned worker task.
    pub fn remaining_limits(&self) -> ResourceLimits {
        let remaining_timeout = self.limits.timeout.map(|t| {
            let elapsed = self.started_at.elapsed();
            t.saturating_sub(elapsed)
        });
        ResourceLimits {
            max_steps: self.limits.max_steps.saturating_sub(self.steps),
            max_call_depth: self.limits.max_call_depth.saturating_sub(self.call_depth),
            timeout: remaining_timeout,
            max_heap_bytes: self.limits.max_heap_bytes.saturating_sub(self.heap_bytes),
        }
    }
}

/// Snapshot of runtime heap and cycle-collector metrics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeapStats {
    /// Number of currently tracked live containers (`List`, `Map`, `Object`).
    pub live_containers: usize,
    /// Total number of reference cycles broken by the collector.
    pub collected_cycles: usize,
    /// Peak number of tracked live containers observed.
    pub peak_containers: usize,
}

#[derive(Debug)]
enum TrackedContainer {
    List(Weak<RefCell<Vec<Value>>>),
    Map(Weak<RefCell<BTreeMap<String, Value>>>),
    Object(Weak<RefCell<BTreeMap<String, Value>>>),
}

/// Deterministic, safe pure-Rust cycle collector for `Rc<RefCell<...>>` containers.
///
/// Tracks weak handles to heap containers (`List`, `Map`, `Object`) and performs
/// trial-deletion reference-count analysis to identify and break unreachable cycles
/// so long-running REVOLANG programs do not leak cyclic graphs.
#[derive(Debug, Default)]
pub struct CycleCollector {
    tracked: Vec<TrackedContainer>,
    collected_cycles: usize,
    peak_containers: usize,
}

impl CycleCollector {
    /// Create an empty cycle collector.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a `List` container for cycle tracking.
    pub fn track_list(&mut self, list: &Rc<RefCell<Vec<Value>>>) {
        self.tracked
            .push(TrackedContainer::List(Rc::downgrade(list)));
        self.update_peak();
    }

    /// Register a `Map` container for cycle tracking.
    pub fn track_map(&mut self, map: &Rc<RefCell<BTreeMap<String, Value>>>) {
        self.tracked.push(TrackedContainer::Map(Rc::downgrade(map)));
        self.update_peak();
    }

    /// Register an `Object` field container for cycle tracking.
    pub fn track_object(&mut self, fields: &Rc<RefCell<BTreeMap<String, Value>>>) {
        self.tracked
            .push(TrackedContainer::Object(Rc::downgrade(fields)));
        self.update_peak();
    }

    fn update_peak(&mut self) {
        if self.tracked.len() > self.peak_containers {
            self.peak_containers = self.tracked.len();
        }
    }

    /// Return current collector statistics after pruning already-dropped entries.
    pub fn stats(&mut self) -> HeapStats {
        self.prune_dead();
        HeapStats {
            live_containers: self.tracked.len(),
            collected_cycles: self.collected_cycles,
            peak_containers: self.peak_containers,
        }
    }

    fn prune_dead(&mut self) {
        self.tracked.retain(|c| match c {
            TrackedContainer::List(w) => w.strong_count() > 0,
            TrackedContainer::Map(w) => w.strong_count() > 0,
            TrackedContainer::Object(w) => w.strong_count() > 0,
        });
    }

    /// Run trial-deletion cycle detection on all tracked containers.
    ///
    /// Any container whose strong reference count is completely accounted for by
    /// internal references from other tracked containers is part of an unreachable
    /// cycle; its contents are cleared to break the cycle and reclaim memory.
    /// Returns the number of cyclic containers cleared.
    pub fn collect_cycles(&mut self) -> usize {
        self.prune_dead();
        let n = self.tracked.len();
        if n == 0 {
            return 0;
        }

        // Map container raw pointer address -> index in `self.tracked`.
        let mut ptr_to_idx = BTreeMap::<usize, usize>::new();
        let mut strong_counts = vec![0usize; n];
        for (i, item) in self.tracked.iter().enumerate() {
            match item {
                TrackedContainer::List(w) => {
                    if let Some(rc) = w.upgrade() {
                        // Subtract 1 for this temporary upgrade handle.
                        strong_counts[i] = Rc::strong_count(&rc).saturating_sub(1);
                        ptr_to_idx.insert(Rc::as_ptr(&rc) as usize, i);
                    }
                }
                TrackedContainer::Map(w) | TrackedContainer::Object(w) => {
                    if let Some(rc) = w.upgrade() {
                        strong_counts[i] = Rc::strong_count(&rc).saturating_sub(1);
                        ptr_to_idx.insert(Rc::as_ptr(&rc) as usize, i);
                    }
                }
            }
        }

        // Subtract internal edges between tracked containers.
        let mut internal_refs = vec![0usize; n];
        for (i, item) in self.tracked.iter().enumerate() {
            match item {
                TrackedContainer::List(w) => {
                    if let Some(rc) = w.upgrade() {
                        for val in rc.borrow().iter() {
                            Self::count_edge(val, &ptr_to_idx, &mut internal_refs);
                        }
                    }
                }
                TrackedContainer::Map(w) | TrackedContainer::Object(w) => {
                    if let Some(rc) = w.upgrade() {
                        for val in rc.borrow().values() {
                            Self::count_edge(val, &ptr_to_idx, &mut internal_refs);
                        }
                    }
                }
            }
            let _ = i;
        }

        // Any node with `strong_counts[i] > internal_refs[i]` is externally rooted.
        let mut reachable = vec![false; n];
        let mut work = Vec::new();
        for i in 0..n {
            if strong_counts[i] > internal_refs[i] {
                reachable[i] = true;
                work.push(i);
            }
        }

        // Propagate reachability transitively from rooted nodes.
        while let Some(idx) = work.pop() {
            match &self.tracked[idx] {
                TrackedContainer::List(w) => {
                    if let Some(rc) = w.upgrade() {
                        for val in rc.borrow().iter() {
                            Self::mark_edge(val, &ptr_to_idx, &mut reachable, &mut work);
                        }
                    }
                }
                TrackedContainer::Map(w) | TrackedContainer::Object(w) => {
                    if let Some(rc) = w.upgrade() {
                        for val in rc.borrow().values() {
                            Self::mark_edge(val, &ptr_to_idx, &mut reachable, &mut work);
                        }
                    }
                }
            }
        }

        // Clear all unreachable containers to break reference cycles.
        let mut broken = 0usize;
        for (i, item) in self.tracked.iter().enumerate() {
            if !reachable[i] {
                match item {
                    TrackedContainer::List(w) => {
                        if let Some(rc) = w.upgrade() {
                            rc.borrow_mut().clear();
                            broken += 1;
                        }
                    }
                    TrackedContainer::Map(w) | TrackedContainer::Object(w) => {
                        if let Some(rc) = w.upgrade() {
                            rc.borrow_mut().clear();
                            broken += 1;
                        }
                    }
                }
            }
        }

        self.collected_cycles += broken;
        self.prune_dead();
        broken
    }

    fn count_edge(val: &Value, ptr_to_idx: &BTreeMap<usize, usize>, internal_refs: &mut [usize]) {
        let addr = match val {
            Value::List(rc) => Some(Rc::as_ptr(rc) as usize),
            Value::Map(rc) => Some(Rc::as_ptr(rc) as usize),
            Value::Object { fields, .. } => Some(Rc::as_ptr(fields) as usize),
            _ => None,
        };
        if let Some(a) = addr {
            if let Some(&target_idx) = ptr_to_idx.get(&a) {
                internal_refs[target_idx] = internal_refs[target_idx].saturating_add(1);
            }
        }
    }

    fn mark_edge(
        val: &Value,
        ptr_to_idx: &BTreeMap<usize, usize>,
        reachable: &mut [bool],
        work: &mut Vec<usize>,
    ) {
        let addr = match val {
            Value::List(rc) => Some(Rc::as_ptr(rc) as usize),
            Value::Map(rc) => Some(Rc::as_ptr(rc) as usize),
            Value::Object { fields, .. } => Some(Rc::as_ptr(fields) as usize),
            _ => None,
        };
        if let Some(a) = addr {
            if let Some(&target_idx) = ptr_to_idx.get(&a) {
                if !reachable[target_idx] {
                    reachable[target_idx] = true;
                    work.push(target_idx);
                }
            }
        }
    }
}

/// Structured runtime error info exposed to `catch` handlers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeErrorInfo {
    /// Error category (e.g. `DivisionByZeroError`, `TypeError`).
    pub kind: String,
    /// Human-readable error message.
    pub message: String,
}

/// Structured runtime error with source span and stack trace.
#[derive(Debug, Clone, Error)]
#[error("{kind}: {message}")]
pub struct RuntimeError {
    /// Error kind name.
    pub kind: String,
    /// Human-readable message.
    pub message: String,
    /// Source span where the error occurred.
    pub span: Span,
    /// Function call stack trace (innermost last).
    pub stack_trace: Vec<String>,
}

impl RuntimeError {
    /// Create a new runtime error.
    pub fn new(kind: impl Into<String>, message: impl Into<String>, span: Span) -> Self {
        Self {
            kind: kind.into(),
            message: message.into(),
            span,
            stack_trace: Vec::new(),
        }
    }

    /// Convert to a `Value::Error` accessible inside `catch error { show error.message }`.
    pub fn to_value(&self) -> Value {
        Value::Error(RuntimeErrorInfo {
            kind: self.kind.clone(),
            message: self.message.clone(),
        })
    }
}

/// A user-defined function value capturing its defining environment (closure).
#[derive(Debug, Clone)]
pub struct FunctionValue {
    /// Function name.
    pub name: String,
    /// Parameters (with optional default expressions).
    pub params: Vec<Param>,
    /// Function body block.
    pub body: Block,
    /// Captured lexical environment.
    pub env: Environment,
}

/// Runtime value representation in REVOLANG v0.1+.
#[derive(Debug, Clone)]
pub enum Value {
    /// 64-bit signed integer.
    Integer(i64),
    /// 64-bit floating-point number.
    Number(f64),
    /// UTF-8 string.
    Text(String),
    /// Unicode scalar character.
    Char(char),
    /// Boolean value.
    Boolean(bool),
    /// Explicit null.
    Null,
    /// Mutable ordered list.
    List(Rc<RefCell<Vec<Value>>>),
    /// Mutable deterministic map (key -> value).
    Map(Rc<RefCell<BTreeMap<String, Value>>>),
    /// Class instance object with reference semantics.
    Object {
        /// Runtime class name.
        class_name: String,
        /// Mutable instance fields.
        fields: Rc<RefCell<BTreeMap<String, Value>>>,
    },
    /// User-defined closure/function.
    Function(Rc<FunctionValue>),
    /// Built-in function name.
    Builtin(&'static str),
    /// Caught runtime error object.
    Error(RuntimeErrorInfo),
}

impl Value {
    /// Return the REVOLANG type name for this runtime value.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Integer(_) => "Integer",
            Value::Number(_) => "Number",
            Value::Text(_) => "Text",
            Value::Char(_) => "Character",
            Value::Boolean(_) => "Boolean",
            Value::Null => "Null",
            Value::List(_) => "List",
            Value::Map(_) => "Map",
            Value::Object { .. } => "Object",
            Value::Function(_) | Value::Builtin(_) => "Function",
            Value::Error(_) => "Error",
        }
    }

    /// Structural equality check matching REVOLANG semantics.
    pub fn equals(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Integer(a), Value::Integer(b)) => a == b,
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Text(a), Value::Text(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Boolean(a), Value::Boolean(b)) => a == b,
            (Value::Null, Value::Null) => true,
            (Value::List(a), Value::List(b)) => {
                let la = a.borrow();
                let lb = b.borrow();
                la.len() == lb.len() && la.iter().zip(lb.iter()).all(|(x, y)| x.equals(y))
            }
            (Value::Map(a), Value::Map(b)) => {
                let ma = a.borrow();
                let mb = b.borrow();
                ma.len() == mb.len()
                    && ma
                        .iter()
                        .all(|(k, v)| mb.get(k).is_some_and(|ov| v.equals(ov)))
            }
            (Value::Error(a), Value::Error(b)) => a == b,
            (Value::Object { fields: a, .. }, Value::Object { fields: b, .. }) => Rc::ptr_eq(a, b),
            (Value::Builtin(a), Value::Builtin(b)) => a == b,
            (Value::Function(a), Value::Function(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Integer(v) => write!(f, "{v}"),
            Value::Number(v) => {
                if v.fract() == 0.0 && v.is_finite() {
                    write!(f, "{v:.1}")
                } else {
                    write!(f, "{v}")
                }
            }
            Value::Text(s) => write!(f, "{s}"),
            Value::Char(c) => write!(f, "{c}"),
            Value::Boolean(b) => write!(f, "{b}"),
            Value::Null => write!(f, "null"),
            Value::List(items) => {
                let list = items.borrow();
                let parts: Vec<String> = list.iter().map(format_repr).collect();
                write!(f, "[{}]", parts.join(", "))
            }
            Value::Map(entries) => {
                let map = entries.borrow();
                let parts: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("{k:?}: {}", format_repr(v)))
                    .collect();
                write!(f, "{{{}}}", parts.join(", "))
            }
            Value::Object { class_name, .. } => write!(f, "<{class_name} object>"),
            Value::Function(func) => write!(f, "<function {}>", func.name),
            Value::Builtin(name) => write!(f, "<builtin {name}>"),
            Value::Error(info) => write!(f, "{}: {}", info.kind, info.message),
        }
    }
}

fn format_repr(v: &Value) -> String {
    match v {
        Value::Text(s) => format!("{s:?}"),
        Value::Char(c) => format!("'{c}'"),
        other => other.to_string(),
    }
}

#[derive(Debug)]
struct Binding {
    value: Value,
    mutable: bool,
}

#[derive(Debug)]
struct EnvFrame {
    bindings: BTreeMap<String, Binding>,
    parent: Option<Environment>,
}

/// Reference-counted lexical environment chain.
#[derive(Debug, Clone)]
pub struct Environment(Rc<RefCell<EnvFrame>>);

impl Environment {
    /// Create a new root environment.
    pub fn new_root() -> Self {
        Self(Rc::new(RefCell::new(EnvFrame {
            bindings: BTreeMap::new(),
            parent: None,
        })))
    }

    /// Create a child scope inheriting from `self`.
    pub fn child(&self) -> Self {
        Self(Rc::new(RefCell::new(EnvFrame {
            bindings: BTreeMap::new(),
            parent: Some(self.clone()),
        })))
    }

    /// Define a binding in the current frame.
    pub fn define(&self, name: impl Into<String>, value: Value, mutable: bool) {
        self.0
            .borrow_mut()
            .bindings
            .insert(name.into(), Binding { value, mutable });
    }

    /// Look up a binding walking outward through parent frames.
    pub fn get(&self, name: &str) -> Option<Value> {
        let frame = self.0.borrow();
        if let Some(b) = frame.bindings.get(name) {
            return Some(b.value.clone());
        }
        frame.parent.as_ref().and_then(|p| p.get(name))
    }

    /// Assign to an existing mutable binding walking outward.
    pub fn assign(&self, name: &str, value: Value, span: Span) -> Result<(), RuntimeError> {
        let mut frame = self.0.borrow_mut();
        if let Some(b) = frame.bindings.get_mut(name) {
            if !b.mutable {
                return Err(RuntimeError::new(
                    "ImmutableError",
                    format!("cannot mutate constant `{name}`"),
                    span,
                ));
            }
            b.value = value;
            return Ok(());
        }
        if let Some(parent) = frame.parent.clone() {
            drop(frame);
            return parent.assign(name, value, span);
        }
        Err(RuntimeError::new(
            "NameError",
            format!("undeclared variable `{name}`"),
            span,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_collector_breaks_unreachable_object_and_map_cycles() {
        let mut cc = CycleCollector::new();
        {
            let a = Rc::new(RefCell::new(BTreeMap::new()));
            let b = Rc::new(RefCell::new(BTreeMap::new()));
            cc.track_object(&a);
            cc.track_object(&b);
            a.borrow_mut().insert(
                "peer".to_string(),
                Value::Object {
                    class_name: "Node".to_string(),
                    fields: Rc::clone(&b),
                },
            );
            b.borrow_mut().insert(
                "peer".to_string(),
                Value::Object {
                    class_name: "Node".to_string(),
                    fields: Rc::clone(&a),
                },
            );
            // While rooted locally, collector must NOT break them.
            assert_eq!(cc.collect_cycles(), 0);
            assert_eq!(cc.stats().live_containers, 2);
        }
        // Now both local handles are dropped — only the cycle keeps them alive.
        // Clearing one container drops the peer's Rc count to 0 immediately, reclaiming both.
        let broken = cc.collect_cycles();
        assert!(broken >= 1);
        let stats = cc.stats();
        assert_eq!(stats.live_containers, 0);
        assert_eq!(stats.collected_cycles, broken);
    }

    #[test]
    fn cycle_collector_breaks_list_self_cycle_while_keeping_rooted_list() {
        let mut cc = CycleCollector::new();
        let rooted = Rc::new(RefCell::new(Vec::new()));
        cc.track_list(&rooted);
        rooted.borrow_mut().push(Value::Integer(42));

        {
            let cyclic = Rc::new(RefCell::new(Vec::new()));
            cc.track_list(&cyclic);
            cyclic.borrow_mut().push(Value::List(Rc::clone(&cyclic)));
        }

        let broken = cc.collect_cycles();
        assert_eq!(broken, 1);
        assert_eq!(cc.stats().live_containers, 1);
        assert!(matches!(rooted.borrow().first(), Some(Value::Integer(42))));
    }
}
