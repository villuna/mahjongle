use axum::Router;
use tokio::net::TcpListener;
use tower_http::services::ServeDir;
use tracing::info;

const FRONTEND_PATH: &str = "./frontend/dist";
const SERVE_ADDR: &str = "0.0.0.0:2611";

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    tracing_subscriber::fmt::init();

    let app = Router::new().fallback_service(ServeDir::new(FRONTEND_PATH));
    let listener = TcpListener::bind(SERVE_ADDR).await?;

    info!("listening on address: http://{SERVE_ADDR}/");

    axum::serve(listener, app).await?;
    Ok(())
}
