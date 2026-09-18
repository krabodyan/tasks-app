use anyhow::Result;
use axum::Router;
use axum::response::IntoResponse;
use axum::routing::get;
use shared_infra::signal::exit_signal;
use tokio::net::TcpListener;

async fn hello_path() -> impl IntoResponse {
	"hello world"
}

#[tokio::main]
async fn main() -> Result<()> {
	shared_infra::telemetry::init();

	let listener = TcpListener::bind("0.0.0.0:8080").await?;

	let app = Router::new().route("/health", get(hello_path));

	axum::serve(listener, app)
		.with_graceful_shutdown(exit_signal())
		.into_future()
		.await?;

	log::info!("shutdown");

	Ok(())
}
