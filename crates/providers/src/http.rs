use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;
use tokio::sync::Mutex;
use tokio::time::{Instant, sleep};

#[derive(Debug, Error)]
pub enum TransportError {
    #[error("request failed: {0}")]
    Request(String),
    #[error("HTTP status {0}")]
    Status(u16),
    #[error("response is not valid JSON: {0}")]
    Json(String),
    #[error("HTTP client could not be created: {0}")]
    Client(String),
}

#[async_trait]
pub trait HttpTransport: Send + Sync {
    async fn get_json(&self, url: &str) -> Result<Value, TransportError>;
}

#[derive(Clone, Debug)]
pub struct TransportOptions {
    pub proxy_url: String,
    pub delay_ms: u64,
    pub max_attempts: u32,
    pub timeout: Duration,
}

impl Default for TransportOptions {
    fn default() -> Self {
        Self {
            proxy_url: String::new(),
            delay_ms: 100,
            max_attempts: 3,
            timeout: Duration::from_secs(20),
        }
    }
}

struct RateLimiter {
    interval: Duration,
    next: Mutex<Instant>,
}

impl RateLimiter {
    fn new(delay_ms: u64) -> Self {
        Self {
            interval: Duration::from_millis(delay_ms),
            next: Mutex::new(Instant::now()),
        }
    }

    async fn wait(&self) {
        let mut next = self.next.lock().await;
        let now = Instant::now();
        if *next > now {
            sleep(*next - now).await;
        }
        *next = Instant::now() + self.interval;
    }
}

pub struct ReqwestTransport {
    client: reqwest::Client,
    limiter: RateLimiter,
    max_attempts: u32,
}

impl ReqwestTransport {
    pub fn new(options: &TransportOptions) -> Result<Self, TransportError> {
        let mut builder = reqwest::Client::builder()
            .timeout(options.timeout)
            .user_agent(format!("NeoApeRadar/{}", env!("CARGO_PKG_VERSION")));

        if !options.proxy_url.trim().is_empty() {
            let proxy = reqwest::Proxy::all(options.proxy_url.trim())
                .map_err(|error| TransportError::Client(error.to_string()))?;
            builder = builder.proxy(proxy);
        }

        let client = builder
            .build()
            .map_err(|error| TransportError::Client(error.to_string()))?;
        Ok(Self {
            client,
            limiter: RateLimiter::new(options.delay_ms),
            max_attempts: options.max_attempts.clamp(1, 10),
        })
    }
}

#[async_trait]
impl HttpTransport for ReqwestTransport {
    async fn get_json(&self, url: &str) -> Result<Value, TransportError> {
        let mut last_error = None;

        for attempt in 1..=self.max_attempts {
            self.limiter.wait().await;
            match self.client.get(url).send().await {
                Ok(response) => {
                    let status = response.status();
                    let text = response
                        .text()
                        .await
                        .map_err(|error| TransportError::Request(error.to_string()))?;
                    if status.is_success() {
                        return serde_json::from_str(&text)
                            .map_err(|error| TransportError::Json(error.to_string()));
                    }
                    if status.as_u16() == 429 || status.is_server_error() {
                        last_error = Some(TransportError::Status(status.as_u16()));
                        if attempt < self.max_attempts {
                            sleep(backoff(attempt)).await;
                            continue;
                        }
                        return Err(last_error.unwrap());
                    }
                    return Err(TransportError::Status(status.as_u16()));
                }
                Err(error) => {
                    last_error = Some(TransportError::Request(error.to_string()));
                    if attempt < self.max_attempts {
                        sleep(backoff(attempt)).await;
                        continue;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| TransportError::Request("retry budget exhausted".into())))
    }
}

fn backoff(attempt: u32) -> Duration {
    Duration::from_millis(350 * u64::from(attempt))
}

/// Shared dictionary parsing helper for tests and future transports.
pub fn parse_json<T: DeserializeOwned>(value: Value) -> Result<T, TransportError> {
    serde_json::from_value(value).map_err(|error| TransportError::Json(error.to_string()))
}

pub type SharedTransport = Arc<dyn HttpTransport>;
