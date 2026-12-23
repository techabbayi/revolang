//! Safe, structured task execution and typed message-passing channels for REVOLANG.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use thiserror::Error;

/// Errors emitted by REVOLANG concurrency primitives.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum ConcurrencyError {
    /// Channel receiver was dropped before send completed.
    #[error("channel send failed: receiver disconnected")]
    Disconnected,
    /// Channel receive timed out.
    #[error("channel receive timed out after {0:?}")]
    Timeout(Duration),
    /// Spawned task panicked during execution.
    #[error("task panicked: {0}")]
    TaskPanicked(String),
}

/// Handle to a spawned concurrent task returning `T`.
pub struct TaskHandle<T> {
    handle: JoinHandle<T>,
}

impl<T> TaskHandle<T> {
    /// Wait for the task to complete and return its result (analogous to `await`).
    pub fn await_result(self) -> Result<T, ConcurrencyError> {
        self.handle.join().map_err(|payload| {
            let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "unknown panic".to_string()
            };
            ConcurrencyError::TaskPanicked(msg)
        })
    }
}

/// Spawn a concurrent OS-thread task with safe `Send + 'static` bounds.
pub fn spawn_task<F, T>(f: F) -> TaskHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    TaskHandle {
        handle: thread::spawn(f),
    }
}

/// Multi-producer, single-consumer unbounded channel.
pub struct Channel<T> {
    tx: Sender<T>,
    rx: Arc<Mutex<Receiver<T>>>,
}

impl<T> Channel<T> {
    /// Create a new unbounded channel.
    pub fn unbounded() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx: Arc::new(Mutex::new(rx)),
        }
    }

    /// Clone a sender handle for another producer task.
    pub fn sender(&self) -> ChannelSender<T> {
        ChannelSender {
            inner: SenderKind::Unbounded(self.tx.clone()),
        }
    }

    /// Receive the next value, blocking until one arrives or all senders disconnect.
    pub fn recv(&self) -> Result<T, ConcurrencyError> {
        let rx = self
            .rx
            .lock()
            .map_err(|_| ConcurrencyError::TaskPanicked("channel mutex poisoned".into()))?;
        rx.recv().map_err(|_| ConcurrencyError::Disconnected)
    }

    /// Receive the next value with a timeout.
    pub fn recv_timeout(&self, timeout: Duration) -> Result<T, ConcurrencyError> {
        let rx = self
            .rx
            .lock()
            .map_err(|_| ConcurrencyError::TaskPanicked("channel mutex poisoned".into()))?;
        match rx.recv_timeout(timeout) {
            Ok(v) => Ok(v),
            Err(RecvTimeoutError::Timeout) => Err(ConcurrencyError::Timeout(timeout)),
            Err(RecvTimeoutError::Disconnected) => Err(ConcurrencyError::Disconnected),
        }
    }
}

/// Bounded channel with backpressure capacity.
pub fn bounded_channel<T>(capacity: usize) -> (ChannelSender<T>, Receiver<T>) {
    let (tx, rx) = mpsc::sync_channel(capacity);
    (
        ChannelSender {
            inner: SenderKind::Bounded(tx),
        },
        rx,
    )
}

#[derive(Clone)]
enum SenderKind<T> {
    Unbounded(Sender<T>),
    Bounded(SyncSender<T>),
}

/// Cloneable channel sender handle.
#[derive(Clone)]
pub struct ChannelSender<T> {
    inner: SenderKind<T>,
}

impl<T> ChannelSender<T> {
    /// Send a value through the channel.
    pub fn send(&self, value: T) -> Result<(), ConcurrencyError> {
        match &self.inner {
            SenderKind::Unbounded(tx) => tx.send(value).map_err(|_| ConcurrencyError::Disconnected),
            SenderKind::Bounded(tx) => tx.send(value).map_err(|_| ConcurrencyError::Disconnected),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasks_and_channel_exchange_messages_safely() {
        let ch = Channel::unbounded();
        let tx1 = ch.sender();
        let tx2 = ch.sender();

        let t1 = spawn_task(move || {
            tx1.send(10_i64).unwrap();
            10_i64
        });
        let t2 = spawn_task(move || {
            tx2.send(32_i64).unwrap();
            32_i64
        });

        let a = ch.recv().unwrap();
        let b = ch.recv().unwrap();
        assert_eq!(a + b, 42);
        assert_eq!(t1.await_result().unwrap() + t2.await_result().unwrap(), 42);
    }

    #[test]
    fn bounded_channel_preserves_order() {
        let (tx, rx) = bounded_channel::<i64>(2);
        let producer = spawn_task(move || {
            tx.send(1).unwrap();
            tx.send(2).unwrap();
            tx.send(3).unwrap();
        });
        assert_eq!(rx.recv().unwrap(), 1);
        assert_eq!(rx.recv().unwrap(), 2);
        assert_eq!(rx.recv().unwrap(), 3);
        producer.await_result().unwrap();
    }

    #[test]
    fn two_tasks_run_concurrently_and_channel_times_out() {
        use std::sync::Barrier;
        // A Barrier of 2 proves both tasks execute concurrently without relying on
        // flaky wall-clock sleep timings on heavily loaded CI runners.
        let barrier = Arc::new(Barrier::new(2));
        let b1 = Arc::clone(&barrier);
        let b2 = Arc::clone(&barrier);
        let t1 = spawn_task(move || {
            b1.wait();
            1_i64
        });
        let t2 = spawn_task(move || {
            b2.wait();
            2_i64
        });
        let sum = t1.await_result().unwrap() + t2.await_result().unwrap();
        assert_eq!(sum, 3);

        let ch: Channel<i64> = Channel::unbounded();
        let err = ch.recv_timeout(Duration::from_millis(15)).unwrap_err();
        assert!(matches!(err, ConcurrencyError::Timeout(_)));
    }
}
