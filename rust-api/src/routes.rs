use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use crate::service::{User, UserError, UserRepo, UserService};

#[derive(Deserialize)]
struct NewUser {
    name: String,
}

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
}

enum ApiError {
    InvalidBody,
    InvalidId,
    User(UserError),
}

impl From<JsonRejection> for ApiError {
    fn from(_: JsonRejection) -> Self {
        Self::InvalidBody
    }
}

impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        Self::InvalidId
    }
}

impl From<UserError> for ApiError {
    fn from(error: UserError) -> Self {
        Self::User(error)
    }
}

type AppState<R> = State<Arc<UserService<R>>>;

pub fn router<R: UserRepo>(service: UserService<R>) -> Router {
    Router::new()
        .route("/users", post(create::<R>))
        .route("/users/{id}", get(find::<R>).delete(delete::<R>))
        .with_state(Arc::new(service))
}

async fn find<R: UserRepo>(
    State(service): AppState<R>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<Json<User>, ApiError> {
    let Path(id) = id?;
    Ok(Json(service.get(id).await?))
}

async fn create<R: UserRepo>(
    State(service): AppState<R>,
    input: Result<Json<NewUser>, JsonRejection>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    let Json(input) = input?;
    let user = service.create(&input.name).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

async fn delete<R: UserRepo>(
    State(service): AppState<R>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = id?;
    service.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::InvalidBody => (StatusCode::BAD_REQUEST, "invalid body"),
            Self::InvalidId => (StatusCode::BAD_REQUEST, "invalid id"),
            Self::User(UserError::NotFound) => (StatusCode::NOT_FOUND, "user not found"),
            Self::User(UserError::InvalidName) => (StatusCode::BAD_REQUEST, "name is required"),
            Self::User(UserError::Database(error)) => {
                eprintln!("request failed: {error}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
        };
        (status, Json(ErrorBody { error })).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use sqlx::sqlite::SqlitePoolOptions;
    use tower::ServiceExt;

    use super::*;
    use crate::sqlite::SqliteRepo;

    #[tokio::test]
    async fn user_lifecycle() {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        let app = router(UserService::new(SqliteRepo::new(pool).await.unwrap()));
        let steps = [
            ("POST", "/users", r#"{"name":"Ada"}"#, 201),
            ("GET", "/users/1", "", 200),
            ("POST", "/users", r#"{"name":"  "}"#, 400),
            ("DELETE", "/users/1", "", 204),
            ("GET", "/users/1", "", 404),
        ];
        for (method, path, body, want) in steps {
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status().as_u16(), want, "{method} {path}");
        }
    }
}
