//! Integration tests: build the real router against an in-memory SQLite
//! database and send requests to it directly (no network needed).
//!
//! Run with: cargo test

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use axum_project::{routes, state::AppState};
use http_body_util::BodyExt;
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database};
use serde_json::{Value, json};
use tower::ServiceExt; // for `oneshot`

async fn test_app() -> Router {
    // Each in-memory SQLite connection is its own empty database, so keep the
    // pool at exactly one connection.
    let mut opts = ConnectOptions::new("sqlite::memory:");
    opts.max_connections(1).min_connections(1).sqlx_logging(false);
    let db = Database::connect(opts).await.unwrap();
    Migrator::up(&db, None).await.unwrap();
    // These tests don't touch files, so a bucket handle that's never used is fine
    // (creating one doesn't connect to anything).
    let bucket = s3::Bucket::new(
        "test",
        s3::Region::Custom { region: "us-east-1".into(), endpoint: "http://127.0.0.1:1".into() },
        s3::creds::Credentials::new(Some("x"), Some("x"), None, None, None).unwrap(),
    )
    .unwrap();
    routes::router(AppState { db, bucket })
}

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(json) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

#[tokio::test]
async fn health_is_ok() {
    let app = test_app().await;
    let (status, body) = send(&app, "GET", "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn user_crud_flow() {
    let app = test_app().await;

    let (status, created) = send(
        &app,
        "POST",
        "/auth/users",
        Some(json!({ "username": "simon", "email": "Simon@Example.com" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["email"], "simon@example.com"); // normalised
    assert_eq!(created["isActive"], true); // DB default
    let id = created["id"].as_i64().unwrap();

    let (status, list) = send(&app, "GET", "/auth/users", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);

    let (status, updated) = send(
        &app,
        "PATCH",
        &format!("/auth/users/{id}"),
        Some(json!({ "isActive": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["isActive"], false);

    let (status, _) = send(&app, "DELETE", &format!("/auth/users/{id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = send(&app, "GET", &format!("/auth/users/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}

#[tokio::test]
async fn duplicate_email_is_409() {
    let app = test_app().await;
    let user = json!({ "username": "simon", "email": "simon@example.com" });
    send(&app, "POST", "/auth/users", Some(user)).await;

    let (status, body) = send(
        &app,
        "POST",
        "/auth/users",
        Some(json!({ "username": "other", "email": "simon@example.com" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "conflict");
}

#[tokio::test]
async fn validation_and_bad_json_return_json_errors() {
    let app = test_app().await;

    let (status, body) = send(
        &app,
        "POST",
        "/auth/users",
        Some(json!({ "username": "ab", "email": "simon@example.com" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "bad_request");

    // Missing `email` field: axum's rejection is converted into our JSON shape.
    let (status, body) = send(&app, "POST", "/auth/users", Some(json!({ "username": "simon" }))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "invalid_json");
}

#[tokio::test]
async fn openapi_spec_is_served() {
    let app = test_app().await;
    let (status, spec) = send(&app, "GET", routes::OPENAPI_PATH, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(spec["openapi"].as_str().unwrap().starts_with("3."));

    // Documented paths line up with the real routes.
    // Each module's paths are nested under its prefix (/auth, /settings, ...).
    let expected = [
        "/health",
        "/auth/users",
        "/auth/users/{id}",
        "/auth/roles",
        "/auth/roles/{id}",
        "/settings/email_settings",
        "/settings/email_settings/{id}",
        "/settings/user_settings",
        "/settings/user_settings/{id}",
        "/files",
        "/files/{id}",
        "/files/{id}/download",
    ];
    for path in expected {
        assert!(spec["paths"][path].is_object(), "missing path {path}");
    }
    assert_eq!(
        spec["paths"].as_object().unwrap().len(),
        expected.len(),
        "unexpected documented paths: {:?}",
        spec["paths"].as_object().unwrap().keys().collect::<Vec<_>>()
    );
    for method in ["get", "patch", "delete"] {
        assert!(spec["paths"]["/auth/users/{id}"][method].is_object(), "missing {method} /auth/users/{{id}}");
    }

    let schemas = &spec["components"]["schemas"];
    for name in ["UserResponse", "CreateUser", "UpdateUser", "ErrorResponse"] {
        assert!(schemas[name].is_object(), "missing schema {name}");
    }
    // serde's camelCase renaming is reflected in the schema.
    assert!(schemas["UserResponse"]["properties"]["isActive"].is_object());
}

#[tokio::test]
async fn user_settings_crud_flow() {
    let app = test_app().await;

    let (_, user) = send(
        &app,
        "POST",
        "/auth/users",
        Some(json!({ "username": "simon", "email": "simon@example.com" })),
    )
    .await;
    let user_id = user["id"].as_i64().unwrap();

    // Create
    let (status, created) = send(
        &app,
        "POST",
        "/settings/user_settings",
        Some(json!({ "theme": "dark", "systemName": "  My Workspace  ", "userId": user_id })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["theme"], "dark");
    assert_eq!(created["systemName"], "My Workspace"); // trimmed
    // The owning user is embedded, not just its id.
    assert!(created.get("userId").is_none());
    assert_eq!(created["user"]["id"], user_id);
    assert_eq!(created["user"]["username"], "simon");
    assert_eq!(created["user"]["email"], "simon@example.com");
    assert_eq!(created["isActive"], true);
    let id = created["id"].as_i64().unwrap();

    // List + get
    let (status, list) = send(&app, "GET", "/settings/user_settings", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["user"]["id"], user_id);
    let (status, one) = send(&app, "GET", &format!("/settings/user_settings/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(one["user"]["username"], "simon");

    // Partial update: only the fields sent change.
    let (status, updated) = send(
        &app,
        "PATCH",
        &format!("/settings/user_settings/{id}"),
        Some(json!({ "theme": "light", "isActive": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["theme"], "light");
    assert_eq!(updated["isActive"], false);
    assert_eq!(updated["systemName"], "My Workspace");
    assert_eq!(updated["user"]["id"], user_id);

    // Delete
    let (status, _) = send(&app, "DELETE", &format!("/settings/user_settings/{id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = send(&app, "GET", &format!("/settings/user_settings/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}

#[tokio::test]
async fn user_settings_rejects_bad_input() {
    let app = test_app().await;
    let (_, user) = send(
        &app,
        "POST",
        "/auth/users",
        Some(json!({ "username": "simon", "email": "simon@example.com" })),
    )
    .await;
    let user_id = user["id"].as_i64().unwrap();

    // Unknown user -> 400
    let (status, _) = send(
        &app,
        "POST",
        "/settings/user_settings",
        Some(json!({ "theme": "dark", "systemName": "x", "userId": 9999 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Blank system name -> 400
    let (status, _) = send(
        &app,
        "POST",
        "/settings/user_settings",
        Some(json!({ "theme": "dark", "systemName": "   ", "userId": user_id })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Unknown theme -> 422
    let (status, _) = send(
        &app,
        "POST",
        "/settings/user_settings",
        Some(json!({ "theme": "purple", "systemName": "x", "userId": user_id })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Second settings row for the same user -> 409
    let body = json!({ "theme": "dark", "systemName": "x", "userId": user_id });
    let (status, _) = send(&app, "POST", "/settings/user_settings", Some(body.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = send(&app, "POST", "/settings/user_settings", Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Deleting the user deletes their settings (foreign key cascade).
    let (status, _) = send(&app, "DELETE", &format!("/auth/users/{user_id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, list) = send(&app, "GET", "/settings/user_settings", None).await;
    assert_eq!(list.as_array().unwrap().len(), 0);
}
