mod auth;
mod db;
mod models;
mod routes;

use axum::Router;
use std::net::SocketAddr;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Logging
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL is required, example: mysql://root:ZAqbXlUeg0nnmWRXzyLbhSc9AXuZh4m9@127.0.0.1:3306/pledge_v21");
    let backend_port: u16 = std::env::var("BACKEND_PORT")
        .unwrap_or_else(|_| "3001".to_string())
        .parse()
        .expect("BACKEND_PORT must be a valid u16");

    let pool = db::connect(&database_url).await?;
    db::init_db(&pool).await?;

    let state = routes::AppState { pool };
    let app = Router::new()
        .merge(routes::router())
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], backend_port));
    tracing::info!("backend listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
