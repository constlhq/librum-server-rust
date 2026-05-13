use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::{collections::HashMap, sync::Mutex, time::Instant};

/// In-memory per-IP rate limiter, shared across workers via Mutex.
static COUNTERS: std::sync::LazyLock<Mutex<HashMap<String, (u32, Instant)>>> =
    std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));

const MAX_REQUESTS: u32 = 6;
const WINDOW_SECS: u64 = 15 * 60; // 15 minutes

/// Applies rate limiting to POST /authentication/register only.
/// Matches original C# server: 6 requests per 15 minutes per IP.
pub async fn register_rate_limit(req: Request, next: Next) -> Result<Response, Response> {
    if req.method() != "POST" || req.uri().path() != "/authentication/register" {
        return Ok(next.run(req).await);
    }

    let ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .split(',')
        .next()
        .unwrap_or("unknown")
        .trim();

    let blocked = {
        let mut map = COUNTERS.lock().unwrap();
        let entry = map.entry(ip.to_string()).or_insert((0, Instant::now()));
        let age = entry.1.elapsed().as_secs();
        if age > WINDOW_SECS {
            *entry = (1, Instant::now());
            false
        } else if entry.0 >= MAX_REQUESTS {
            true
        } else {
            entry.0 += 1;
            false
        }
    };

    if blocked {
        Err(common::AppError::too_many_requests().into_response())
    } else {
        Ok(next.run(req).await)
    }
}
