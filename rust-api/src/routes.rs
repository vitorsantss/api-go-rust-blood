use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;

use crate::service::{User, UserError, UserRepo, UserService};

#[derive(Deserialize)]
struct NewUser {
    name: String,
}

type AppState<R> = State<Arc<UserService<R>>>;

pub fn router<R: UserRepo>(service: UserService<R>) -> Router {
    Router::new()
        .route("/users", post(create::<R>))
        .route("/users/{id}", get(find::<R>).delete(delete::<R>))
        .with_state(Arc::new(service))
}

async fn find<R: UserRepo>(State(service): AppState<R>, Path(id): Path<i64>) -> Result<Json<User>, UserError> {
    service.get(id).await.map(Json)
}

async fn create<R: UserRepo>(
    State(service): AppState<R>,
    Json(input): Json<NewUser>,
) -> Result<(StatusCode, Json<User>), UserError> {
    let user = service.create(&input.name).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

async fn delete<R: UserRepo>(State(service): AppState<R>, Path(id): Path<i64>) -> Result<StatusCode, UserError> {
    service.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

impl IntoResponse for UserError {
    fn into_response(self) -> Response {
        match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "user not found").into_response(),
            Self::InvalidName => (StatusCode::BAD_REQUEST, "name is required").into_response(),
            Self::Database(error) => {
                eprintln!("request failed: {error}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error").into_response()
            }
        }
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
