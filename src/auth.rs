use std::sync::Arc;

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use subtle::ConstantTimeEq;

use crate::error::AppError;

pub async fn require_api_key(
    State(expected): State<Arc<str>>,
    request: Request,
    next: Next,
) -> Response {
    let supplied = request
        .headers()
        .get("x-api-key")
        .and_then(|value| value.to_str().ok());

    let authorized = supplied
        .filter(|candidate| candidate.len() == expected.len())
        .map(|candidate| bool::from(candidate.as_bytes().ct_eq(expected.as_bytes())))
        .unwrap_or(false);

    if !authorized {
        return AppError::Unauthorized.into_response();
    }

    next.run(request).await
}
