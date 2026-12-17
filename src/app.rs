use std::{path::PathBuf, sync::Arc, time::Duration};

use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use http::{header, HeaderName, HeaderValue, Method};
use sqlx::SqlitePool;
use tower::limit::ConcurrencyLimitLayer;
use tower_http::{
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};

use crate::{
    auth,
    handlers,
    metrics::{self, Metrics},
};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub api_key: Arc<str>,
    pub data_dir: PathBuf,
    pub database_path: PathBuf,
    pub metrics: Arc<Metrics>,
}

impl AppState {
    pub fn new(
        pool: SqlitePool,
        api_key: String,
        data_dir: PathBuf,
        database_path: PathBuf,
    ) -> Self {
        Self {
            pool,
            api_key: Arc::from(api_key),
            data_dir,
            database_path,
            metrics: Arc::new(Metrics::default()),
        }
    }
}

pub fn build_router(
    state: AppState,
    cors_origins: Vec<HeaderValue>,
    max_concurrent_requests: usize,
    request_timeout_secs: u64,
) -> Router {
    let api = Router::new()
        .route("/api/v1", get(handlers::api_root))
        .route(
            "/api/v1/notes",
            get(handlers::list_notes).post(handlers::create_note),
        )
        .route(
            "/api/v1/notes/{id}",
            get(handlers::get_note)
                .put(handlers::update_note)
                .delete(handlers::delete_note),
        )
        .route("/api/v1/system", get(handlers::system_info))
        .route("/api/v1/metrics", get(handlers::metrics))
        .route("/api/v1/admin/backup", post(handlers::create_backup))
        .route_layer(middleware::from_fn_with_state(
            state.api_key.clone(),
            auth::require_api_key,
        ))
        .with_state(state.clone());

    let cors = if cors_origins.is_empty() {
        CorsLayer::new()
    } else {
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(cors_origins))
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([
                header::CONTENT_TYPE,
                HeaderName::from_static("x-api-key"),
            ])
    };

    let public = Router::new()
        .route("/healthz", get(handlers::healthz))
        .route("/readyz", get(handlers::readyz))
        .with_state(state.clone());

    let request_id = HeaderName::from_static("x-request-id");

    public
        .merge(api)
        .layer(middleware::from_fn_with_state(
            state.metrics.clone(),
            metrics::track_requests,
        ))
        .layer(ConcurrencyLimitLayer::new(max_concurrent_requests))
        .layer(RequestBodyLimitLayer::new(1_048_576))
        .layer(middleware::from_fn_with_state(
            Duration::from_secs(request_timeout_secs),
            metrics::enforce_timeout,
        ))
        .layer(CompressionLayer::new())
        .layer(cors)
        .layer(SetRequestIdLayer::new(
            request_id.clone(),
            MakeRequestUuid,
        ))
        .layer(PropagateRequestIdLayer::new(request_id))
        .layer(TraceLayer::new_for_http())
}
