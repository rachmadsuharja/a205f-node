use std::path::PathBuf;

use a20_node::{
    app::{build_router, AppState},
    db,
};
use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use tempfile::TempDir;
use tower::ServiceExt;

const TEST_API_KEY: &str = "test-key-that-is-long-enough-for-tests-only";

async fn test_app() -> (Router, TempDir) {
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path: PathBuf = directory.path().join("test.sqlite3");
    let pool = db::connect(&database_path)
        .await
        .expect("database initializes");
    let state = AppState::new(
        pool,
        TEST_API_KEY.to_owned(),
        directory.path().to_path_buf(),
        database_path,
    );

    (build_router(state, vec![], 8, 10), directory)
}

fn authorized_request(method: &str, uri: &str, body: Body) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("x-api-key", TEST_API_KEY)
        .body(body)
        .unwrap()
}

fn authorized_json_request(method: &str, uri: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("x-api-key", TEST_API_KEY)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap()
}

#[tokio::test]
async fn health_endpoint_is_public() {
    let (app, _directory) = test_app().await;
    let request = Request::builder()
        .uri("/healthz")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn api_requires_a_valid_api_key() {
    let (app, _directory) = test_app().await;
    let request = Request::builder()
        .uri("/api/v1")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn authenticated_client_can_create_update_read_and_delete_notes() {
    let (app, _directory) = test_app().await;
    let create = authorized_json_request(
        "POST",
        "/api/v1/notes",
        r#"{"title":"First note","content":"Stored on SQLite"}"#,
    );
    let created = app.clone().oneshot(create).await.unwrap();
    assert_eq!(created.status(), StatusCode::CREATED);

    let created_body = to_bytes(created.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let created_json: serde_json::Value = serde_json::from_slice(&created_body).unwrap();
    let note_id = created_json["id"].as_str().expect("note id").to_owned();

    let get = authorized_request("GET", &format!("/api/v1/notes/{note_id}"), Body::empty());
    let response = app.clone().oneshot(get).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let update = authorized_json_request(
        "PUT",
        &format!("/api/v1/notes/{note_id}"),
        r#"{"title":"Updated note","content":"Updated content"}"#,
    );
    let response = app.clone().oneshot(update).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let delete = authorized_request("DELETE", &format!("/api/v1/notes/{note_id}"), Body::empty());
    let response = app.oneshot(delete).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn admin_can_create_an_online_database_backup() {
    let (app, directory) = test_app().await;
    let create = authorized_json_request(
        "POST",
        "/api/v1/notes",
        r#"{"title":"Backup test","content":"Persist me"}"#,
    );
    let response = app.clone().oneshot(create).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let backup = authorized_request("POST", "/api/v1/admin/backup", Body::empty());
    let response = app.oneshot(backup).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let filename = json["file"].as_str().expect("backup filename");
    assert!(directory.path().join("backups").join(filename).exists());
}
