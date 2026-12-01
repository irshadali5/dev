use moka::sync::Cache;
use serde::{de::DeserializeOwned, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub struct MemoryCache;

static STRING_CACHE: OnceLock<Cache<String, String>> = OnceLock::new();
static BINARY_CACHE: OnceLock<Cache<String, Vec<u8>>> = OnceLock::new();
static CACHE_HITS: AtomicU64 = AtomicU64::new(0);
static CACHE_MISSES: AtomicU64 = AtomicU64::new(0);

impl MemoryCache {
    fn string_cache() -> &'static Cache<String, String> {
        STRING_CACHE.get_or_init(|| {
            Cache::builder()
                .time_to_live(Duration::from_secs(300))
                .max_capacity(1000)
                .build()
        })
    }

    fn binary_cache() -> &'static Cache<String, Vec<u8>> {
        BINARY_CACHE.get_or_init(|| {
            Cache::builder()
                .time_to_live(Duration::from_secs(300))
                .max_capacity(2000)
                .build()
        })
    }

    pub fn get(key: &str) -> Option<String> {
        let res = Self::string_cache().get(key);
        if res.is_some() {
            CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        } else {
            CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
        }
        res
    }

    pub fn insert(key: String, value: String) {
        Self::string_cache().insert(key, value);
    }

    /// Fast, compact binary serialization using Postcard.
    pub fn get_postcard<T: DeserializeOwned>(key: &str) -> Option<T> {
        let Some(bytes) = Self::binary_cache().get(key) else {
            CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
            return None;
        };
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        postcard::from_bytes(&bytes).ok()
    }

    /// Fast, compact binary serialization using Postcard.
    pub fn insert_postcard<T: Serialize>(key: String, value: &T) {
        if let Ok(bytes) = postcard::to_allocvec(value) {
            Self::binary_cache().insert(key, bytes);
        }
    }

    pub fn invalidate(key: &str) {
        Self::string_cache().invalidate(key);
        Self::binary_cache().invalidate(key);
    }

    pub fn invalidate_all() {
        Self::string_cache().invalidate_all();
        Self::binary_cache().invalidate_all();
    }

    /// Returns `(hits, misses)` recorded across string and postcard caches.
    pub fn stats() -> (u64, u64) {
        (
            CACHE_HITS.load(Ordering::Relaxed),
            CACHE_MISSES.load(Ordering::Relaxed),
        )
    }
}

pub struct RateLimiter;

type WindowEntry = Arc<Mutex<(u32, Instant)>>;
static RATE_LIMIT_CACHE: OnceLock<Cache<String, WindowEntry>> = OnceLock::new();

impl RateLimiter {
    fn cache() -> &'static Cache<String, WindowEntry> {
        RATE_LIMIT_CACHE.get_or_init(|| {
            Cache::builder()
                .time_to_live(Duration::from_secs(3600))
                .max_capacity(10_000)
                .build()
        })
    }

    /// Thread-safe fixed-window in-memory rate limiter backed by `moka`.
    /// Returns `true` if the request is allowed, `false` if the limit is exceeded.
    pub fn check(key: &str, max_requests: u32, window_secs: u64) -> bool {
        if max_requests == 0 {
            return false;
        }
        let now = Instant::now();
        let window = Duration::from_secs(window_secs);
        let entry = Self::cache()
            .get_with(key.to_string(), || Arc::new(Mutex::new((0u32, now))));

        let mut guard = entry.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if now.duration_since(guard.1) >= window {
            guard.0 = 1;
            guard.1 = now;
            return true;
        }
        if guard.0 >= max_requests {
            return false;
        }
        guard.0 += 1;
        true
    }

    /// Returns remaining requests in the current window for `key`.
    pub fn remaining(key: &str, max_requests: u32, window_secs: u64) -> u32 {
        let Some(entry) = Self::cache().get(key) else {
            return max_requests;
        };
        let guard = entry.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if Instant::now().duration_since(guard.1) >= Duration::from_secs(window_secs) {
            return max_requests;
        }
        max_requests.saturating_sub(guard.0)
    }

    /// Clears the rate-limit window for `key`.
    pub fn reset(key: &str) {
        Self::cache().invalidate(key);
    }
}

/// Lightweight in-memory circuit breaker to fail fast when external upstream APIs degrade.
pub struct CircuitBreaker;

#[derive(Debug, Clone)]
struct CircuitState {
    consecutive_failures: u32,
    opened_at: Option<Instant>,
}

static CIRCUIT_CACHE: OnceLock<Cache<String, Arc<Mutex<CircuitState>>>> = OnceLock::new();

impl CircuitBreaker {
    fn cache() -> &'static Cache<String, Arc<Mutex<CircuitState>>> {
        CIRCUIT_CACHE.get_or_init(|| {
            Cache::builder()
                .time_to_live(Duration::from_secs(3600))
                .max_capacity(256)
                .build()
        })
    }

    /// Returns `true` if a call to `service` is allowed; `false` while circuit is open.
    pub fn allow(service: &str, cooldown_secs: u64) -> bool {
        let Some(entry) = Self::cache().get(service) else {
            return true;
        };
        let mut guard = entry.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(opened) = guard.opened_at {
            if Instant::now().duration_since(opened) < Duration::from_secs(cooldown_secs) {
                return false;
            }
            // Half-open: allow probe and reset open timestamp.
            guard.opened_at = None;
        }
        true
    }

    /// Records a successful upstream response, closing the circuit.
    pub fn record_success(service: &str) {
        if let Some(entry) = Self::cache().get(service) {
            let mut guard = entry.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.consecutive_failures = 0;
            guard.opened_at = None;
        }
    }

    /// Records an upstream failure; opens the circuit once `failure_threshold` is reached.
    pub fn record_failure(service: &str, failure_threshold: u32) {
        let entry = Self::cache().get_with(service.to_string(), || {
            Arc::new(Mutex::new(CircuitState {
                consecutive_failures: 0,
                opened_at: None,
            }))
        });
        let mut guard = entry.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.consecutive_failures = guard.consecutive_failures.saturating_add(1);
        if guard.consecutive_failures >= failure_threshold.max(1) {
            guard.opened_at = Some(Instant::now());
        }
    }
}


/// Converts arbitrary text into a clean ASCII URL slug.
pub fn slugify(input: &str) -> String {
    let slug: String = input
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        "untitled".to_string()
    } else {
        slug
    }
}

/// Computes bounded exponential backoff in milliseconds (`base_ms * 2^attempt`, capped at `max_ms`).
pub fn retry_backoff_ms(attempt: u32, base_ms: u64, max_ms: u64) -> u64 {
    let shift = attempt.min(20);
    let delay = base_ms.saturating_mul(1u64 << shift);
    delay.min(max_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
    struct BenchmarkPayload {
        id: u64,
        title: String,
        tags: Vec<String>,
    }

    #[test]
    fn test_postcard_cache_roundtrip() {
        let item = BenchmarkPayload {
            id: 101,
            title: "Zero Copy High Performance Serialization".to_string(),
            tags: vec![
                "rust".to_string(),
                "postcard".to_string(),
                "systems".to_string(),
            ],
        };

        MemoryCache::insert_postcard("test_bench_item".to_string(), &item);
        let retrieved: Option<BenchmarkPayload> = MemoryCache::get_postcard("test_bench_item");
        assert_eq!(retrieved, Some(item));
    }

    #[test]
    fn test_rate_limiter() {
        let key = "test_rl_user_1";
        RateLimiter::reset(key);
        assert_eq!(RateLimiter::remaining(key, 2, 60), 2);
        assert!(RateLimiter::check(key, 2, 60));
        assert_eq!(RateLimiter::remaining(key, 2, 60), 1);
        assert!(RateLimiter::check(key, 2, 60));
        assert_eq!(RateLimiter::remaining(key, 2, 60), 0);
        assert!(!RateLimiter::check(key, 2, 60));
    }

    #[test]
    fn test_circuit_breaker_trips_and_recovers() {
        let svc = "test_cb_service";
        assert!(CircuitBreaker::allow(svc, 60));
        CircuitBreaker::record_failure(svc, 2);
        assert!(CircuitBreaker::allow(svc, 60));
        CircuitBreaker::record_failure(svc, 2);
        assert!(!CircuitBreaker::allow(svc, 60));
        CircuitBreaker::record_success(svc);
        assert!(CircuitBreaker::allow(svc, 60));
    }

    #[test]
    fn test_slugify_and_backoff() {
        assert_eq!(slugify("Hello, Rust & Systems!"), "hello-rust-systems");
        assert_eq!(slugify("   "), "untitled");
        assert_eq!(retry_backoff_ms(0, 100, 5000), 100);
        assert_eq!(retry_backoff_ms(3, 100, 5000), 800);
        assert_eq!(retry_backoff_ms(10, 100, 5000), 5000);
    }
}
