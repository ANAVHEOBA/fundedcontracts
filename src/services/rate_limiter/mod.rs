use std::time::{Duration, Instant};
use tokio::time::sleep;
use tokio::sync::Mutex;

pub struct RateLimiter {
    max_calls: usize,
    window: Duration,
    calls: Mutex<Vec<Instant>>,
}

impl RateLimiter {
    pub fn new(max_calls: usize, window_secs: u64) -> Self {
        Self {
            max_calls,
            window: Duration::from_secs(window_secs),
            calls: Mutex::new(Vec::new()),
        }
    }
    
    pub async fn wait(&self) {
        let mut calls = self.calls.lock().await;
        let now = Instant::now();
        
        // Remove old calls outside window
        calls.retain(|&call_time| now.duration_since(call_time) < self.window);
        
        // Wait if at limit
        if calls.len() >= self.max_calls {
            if let Some(&oldest) = calls.first() {
                let sleep_duration = self.window
                    .checked_sub(now.duration_since(oldest))
                    .unwrap_or(Duration::from_secs(0));
                
                if sleep_duration > Duration::from_secs(0) {
                    drop(calls); // Release lock before sleeping
                    sleep(sleep_duration).await;
                    calls = self.calls.lock().await;
                }
            }
        }
        
        calls.push(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_rate_limiter() {
        let limiter = RateLimiter::new(2, 1);
        
        // First two calls should be instant
        let start = Instant::now();
        limiter.wait().await;
        limiter.wait().await;
        assert!(start.elapsed() < Duration::from_millis(100));
        
        // Third call should wait
        let start = Instant::now();
        limiter.wait().await;
        assert!(start.elapsed() >= Duration::from_millis(900));
    }
}
