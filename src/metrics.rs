use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Instant,
};

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};

#[derive(Default)]
pub struct Metrics {
    requests_total: AtomicU64,
    server_errors_total: AtomicU64,
    request_duration_micros_total: AtomicU64,
}

impl Metrics {
    pub fn render(&self) -> String {
        format!(
            "# HELP a205f_node_http_requests_total Total HTTP requests handled.\n\
             # TYPE a205f_node_http_requests_total counter\n\
             a205f_node_http_requests_total {}\n\
             # HELP a205f_node_http_server_errors_total HTTP responses with status 5xx.\n\
             # TYPE a205f_node_http_server_errors_total counter\n\
             a205f_node_http_server_errors_total {}\n\
             # HELP a205f_node_http_request_duration_milliseconds_total Cumulative request duration in milliseconds.\n\
             # TYPE a205f_node_http_request_duration_milliseconds_total counter\n\
             a205f_node_http_request_duration_milliseconds_total {}\n",
            self.requests_total.load(Ordering::Relaxed),
            self.server_errors_total.load(Ordering::Relaxed),
            self.request_duration_micros_total.load(Ordering::Relaxed) / 1_000,
        )
    }
}

pub async fn track_requests(
    State(metrics): State<Arc<Metrics>>,
    request: Request,
    next: Next,
) -> Response {
    let started = Instant::now();
    let response = next.run(request).await;
    let elapsed_micros = started.elapsed().as_micros().min(u64::MAX as u128) as u64;

    metrics.requests_total.fetch_add(1, Ordering::Relaxed);
    metrics
        .request_duration_micros_total
        .fetch_add(elapsed_micros, Ordering::Relaxed);

    if response.status().is_server_error() {
        metrics.server_errors_total.fetch_add(1, Ordering::Relaxed);
    }

    response
}

pub async fn enforce_timeout(
    State(timeout): State<std::time::Duration>,
    request: Request,
    next: Next,
) -> Response {
    match tokio::time::timeout(timeout, next.run(request)).await {
        Ok(response) => response,
        Err(_) => (
            StatusCode::REQUEST_TIMEOUT,
            Json(serde_json::json!({
                "error": {
                    "code": "request_timeout",
                    "message": "request timed out"
                }
            })),
        )
            .into_response(),
    }
}
