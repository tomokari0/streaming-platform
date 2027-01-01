//! Async runtime utilities and helpers

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::runtime::Runtime;
use tokio::sync::oneshot;
use tracing::{debug, error, instrument};

/// Global Tokio runtime
static RUNTIME: once_cell::sync::OnceCell<Runtime> = once_cell::sync::OnceCell::new();

/// Initialize the global Tokio runtime
pub fn init_runtime() -> Result<&'static Runtime, Box<dyn std::error::Error + Send + Sync>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(num_cpus::get().max(4))
        .thread_name("streaming-platform-worker")
        .enable_all()
        .build()?;

    RUNTIME
        .set(runtime)
        .map_err(|_| "Runtime already initialized")?;
    Ok(RUNTIME.get().unwrap())
}

/// Get the global runtime
pub fn runtime() -> &'static Runtime {
    RUNTIME
        .get()
        .expect("Runtime not initialized. Call init_runtime() first.")
}

/// Spawn a task on the global runtime
pub fn spawn<F>(future: F) -> tokio::task::JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    runtime().spawn(future)
}

/// Spawn a blocking task on the global runtime
pub fn spawn_blocking<F, R>(f: F) -> tokio::task::JoinHandle<R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    runtime().spawn_blocking(f)
}

/// Run a future to completion on the global runtime
pub fn block_on<F: Future>(future: F) -> F::Output {
    runtime().block_on(future)
}

/// Run an async function with a timeout
pub async fn with_timeout<F, T>(future: F, timeout: Duration) -> Result<T, TimeoutError>
where
    F: Future<Output = T>,
{
    match tokio::time::timeout(timeout, future).await {
        Ok(result) => Ok(result),
        Err(_) => Err(TimeoutError),
    }
}

/// Timeout error
#[derive(Debug, thiserror::Error)]
#[error("Operation timed out")]
pub struct TimeoutError;

/// Retry configuration
#[derive(Debug, Clone)]
pub struct RetryConfig {
    pub max_attempts: u32,
    pub base_delay: Duration,
    pub max_delay: Duration,
    pub backoff_multiplier: f32,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay: Duration::from_millis(1000),
            max_delay: Duration::from_secs(30),
            backoff_multiplier: 2.0,
        }
    }
}

/// Execute a future with retry logic
#[instrument(skip(future, config), fields(attempt = 0))]
pub async fn retry<F, Fut, T, E>(mut future: F, config: RetryConfig) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: std::fmt::Display + std::fmt::Debug,
{
    let mut attempt = 0;
    let mut delay = config.base_delay;

    loop {
        attempt += 1;
        debug!(attempt, max_attempts = config.max_attempts, "Retry attempt");

        match future().await {
            Ok(result) => {
                if attempt > 1 {
                    debug!(attempt, "Retry succeeded");
                }
                return Ok(result);
            }
            Err(err) => {
                if attempt >= config.max_attempts {
                    error!(attempt, %err, "All retry attempts exhausted");
                    return Err(err);
                }

                debug!(attempt, %err, delay_ms = delay.as_millis(), "Retry failed, waiting");
                tokio::time::sleep(delay).await;

                delay = Duration::from_millis(
                    (delay.as_millis() as f32 * config.backoff_multiplier) as u64,
                )
                .min(config.max_delay);
            }
        }
    }
}

/// Execute a future with retry for specific error types
pub async fn retry_on<F, Fut, T, E, Pred>(
    mut future: F,
    config: RetryConfig,
    should_retry: Pred,
) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: std::fmt::Display + std::fmt::Debug,
    Pred: Fn(&E) -> bool,
{
    let mut attempt = 0;
    let mut delay = config.base_delay;

    loop {
        attempt += 1;

        match future().await {
            Ok(result) => return Ok(result),
            Err(err) => {
                if attempt >= config.max_attempts || !should_retry(&err) {
                    return Err(err);
                }

                tokio::time::sleep(delay).await;
                delay = Duration::from_millis(
                    (delay.as_millis() as f32 * config.backoff_multiplier) as u64,
                )
                .min(config.max_delay);
            }
        }
    }
}

/// Debounce utility - only executes the last call within the time window
pub struct Debouncer<F, Fut, T> {
    future: F,
    delay: Duration,
    pending: Option<oneshot::Sender<()>>,
    _phantom: std::marker::PhantomData<(Fut, T)>,
}

impl<F, Fut, T> Debouncer<F, Fut, T>
where
    F: Fn() -> Fut,
    Fut: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    pub fn new(future: F, delay: Duration) -> Self {
        Self {
            future,
            delay,
            pending: None,
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn call(&mut self) -> Option<tokio::task::JoinHandle<T>> {
        // Cancel previous pending call
        if let Some(sender) = self.pending.take() {
            let _ = sender.send(());
        }

        let (tx, rx) = oneshot::channel();
        self.pending = Some(tx);

        let future = self.future;
        let delay = self.delay;

        Some(tokio::spawn(async move {
            tokio::select! {
                _ = rx => {
                    // Cancelled
                    return None;
                }
                _ = tokio::time::sleep(delay) => {
                    // Execute after delay
                    Some(future().await)
                }
            }
        }))
    }
}

/// Throttle utility - limits execution rate
pub struct Throttler {
    min_interval: Duration,
    last_execution: std::time::Instant,
}

impl Throttler {
    pub fn new(min_interval: Duration) -> Self {
        Self {
            min_interval,
            last_execution: std::time::Instant::now() - min_interval,
        }
    }

    pub fn try_execute<F, T>(&mut self, f: F) -> Option<T>
    where
        F: FnOnce() -> T,
    {
        let now = std::time::Instant::now();
        if now.duration_since(self.last_execution) >= self.min_interval {
            self.last_execution = now;
            Some(f())
        } else {
            None
        }
    }

    pub async fn execute<F, Fut, T>(&mut self, f: F) -> T
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = T>,
    {
        let now = std::time::Instant::now();
        let elapsed = now.duration_since(self.last_execution);

        if elapsed < self.min_interval {
            tokio::time::sleep(self.min_interval - elapsed).await;
        }

        self.last_execution = std::time::Instant::now();
        f().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_retry_success() {
        let counter = Arc::new(AtomicU32::new(0));
        let c = counter.clone();

        let result = retry(
            move || {
                let count = c.fetch_add(1, Ordering::SeqCst) + 1;
                async move {
                    if count < 3 {
                        Err("not ready")
                    } else {
                        Ok(count)
                    }
                }
            },
            RetryConfig {
                max_attempts: 5,
                base_delay: Duration::from_millis(10),
                ..Default::default()
            },
        )
        .await;

        assert_eq!(result, Ok(3));
    }

    #[tokio::test]
    async fn test_retry_exhausted() {
        let result: Result<i32, &str> = retry(
            || async { Err("always fails") },
            RetryConfig {
                max_attempts: 3,
                base_delay: Duration::from_millis(10),
                ..Default::default()
            },
        )
        .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_debouncer() {
        let counter = Arc::new(AtomicU32::new(0));
        let c = counter.clone();

        let mut debouncer = Debouncer::new(
            move || {
                let count = c.fetch_add(1, Ordering::SeqCst) + 1;
                async move { count }
            },
            Duration::from_millis(50),
        );

        // Call multiple times quickly
        debouncer.call();
        debouncer.call();
        debouncer.call();

        // Wait for debounce
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Should only have executed once (the last call)
        assert_eq!(counter.load(Ordering::SeqCst), 1);
    }
}
