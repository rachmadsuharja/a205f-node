use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderValue, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use sqlx::{Connection, SqliteConnection};
use uuid::Uuid;

use crate::{
    app::AppState,
    error::AppError,
    models::{validate_note, CreateNote, ListNotesQuery, Note, UpdateNote},
    system,
};

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
}

#[derive(Serialize)]
pub struct NotesListResponse {
    data: Vec<Note>,
    pagination: Pagination,
}

#[derive(Serialize)]
pub struct Pagination {
    limit: i64,
    offset: i64,
}

#[derive(Serialize)]
pub struct BackupResponse {
    status: &'static str,
    file: String,
}

pub async fn healthz() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub async fn readyz(State(state): State<AppState>) -> Result<Json<HealthResponse>, AppError> {
    sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&state.pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "readiness check failed");
            AppError::Unavailable
        })?;

    Ok(Json(HealthResponse { status: "ready" }))
}

pub async fn api_root() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "A205F Node",
        "version": env!("CARGO_PKG_VERSION"),
        "api_version": "v1",
        "documentation": "https://github.com/rachmadsuharja/a205f-node"
    }))
}

pub async fn list_notes(
    State(state): State<AppState>,
    Query(query): Query<ListNotesQuery>,
) -> Result<Json<NotesListResponse>, AppError> {
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);

    if !(1..=100).contains(&limit) {
        return Err(AppError::BadRequest(
            "limit must be between 1 and 100".to_owned(),
        ));
    }
    if offset < 0 {
        return Err(AppError::BadRequest(
            "offset must be zero or greater".to_owned(),
        ));
    }

    let data = sqlx::query_as::<_, Note>(
        "SELECT id, title, content, created_at, updated_at \
         FROM notes ORDER BY updated_at DESC LIMIT ? OFFSET ?",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(NotesListResponse {
        data,
        pagination: Pagination { limit, offset },
    }))
}

pub async fn create_note(
    State(state): State<AppState>,
    Json(payload): Json<CreateNote>,
) -> Result<impl IntoResponse, AppError> {
    let title = payload.title.trim().to_owned();
    validate_note(&title, &payload.content).map_err(AppError::BadRequest)?;

    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
    let note = Note {
        id: Uuid::new_v4().to_string(),
        title,
        content: payload.content,
        created_at: now.clone(),
        updated_at: now,
    };

    sqlx::query(
        "INSERT INTO notes (id, title, content, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&note.id)
    .bind(&note.title)
    .bind(&note.content)
    .bind(&note.created_at)
    .bind(&note.updated_at)
    .execute(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(note)))
}

pub async fn get_note(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Note>, AppError> {
    let note = sqlx::query_as::<_, Note>(
        "SELECT id, title, content, created_at, updated_at FROM notes WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(note))
}

pub async fn update_note(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateNote>,
) -> Result<Json<Note>, AppError> {
    let title = payload.title.trim().to_owned();
    validate_note(&title, &payload.content).map_err(AppError::BadRequest)?;
    let updated_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);

    let result =
        sqlx::query("UPDATE notes SET title = ?, content = ?, updated_at = ? WHERE id = ?")
            .bind(title)
            .bind(payload.content)
            .bind(updated_at)
            .bind(&id)
            .execute(&state.pool)
            .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    get_note(State(state), Path(id)).await
}

pub async fn delete_note(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM notes WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn system_info() -> Json<system::SystemInfo> {
    Json(system::collect().await)
}

pub async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    let mut response = state.metrics.render().into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; version=0.0.4; charset=utf-8"),
    );
    response
}

pub async fn create_backup(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<BackupResponse>), AppError> {
    let backup_dir: PathBuf = state.data_dir.join("backups");
    tokio::fs::create_dir_all(&backup_dir)
        .await
        .map_err(|error| {
            tracing::error!(%error, "failed to create backup directory");
            AppError::Internal
        })?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let filename = format!(
        "a205f-node-{timestamp}-{}.sqlite3",
        &Uuid::new_v4().to_string()[..8]
    );
    let destination = backup_dir.join(&filename);

    let mut connection = SqliteConnection::connect_with(
        &sqlx::sqlite::SqliteConnectOptions::new()
            .filename(&state.database_path)
            .create_if_missing(false),
    )
    .await?;

    let destination_string = destination.to_string_lossy().to_string();
    let backup_result = sqlx::query("VACUUM INTO ?")
        .bind(destination_string)
        .execute(&mut connection)
        .await;
    connection.close().await?;
    backup_result?;

    Ok((
        StatusCode::CREATED,
        Json(BackupResponse {
            status: "created",
            file: filename,
        }),
    ))
}
