mod routes;
mod service;
mod sqlite;

use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = SqliteConnectOptions::new().filename("users.db").create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    let repo = sqlite::SqliteRepo::new(pool).await?;
    let app = routes::router(service::UserService::new(repo));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8082").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
