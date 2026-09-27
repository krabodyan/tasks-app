use anyhow::Result;
use axum::Router;
use tokio::net::TcpListener;
use tower_http::trace::{DefaultMakeSpan, TraceLayer};

use crate::config::http::HttpConfig;
use crate::signal::exit_signal;

pub async fn serve(config: HttpConfig, router: Router) -> Result<()> {
	let addr = config.addr();

	tracing::info!("listening on: {addr}");

	let listener = TcpListener::bind(addr).await?;

	let trace_layer = {
		let make_span = DefaultMakeSpan::default().include_headers(true);
		TraceLayer::new_for_http().make_span_with(make_span)
	};

	let app = router.layer(trace_layer);

	axum::serve(listener, app)
		.with_graceful_shutdown(exit_signal())
		.into_future()
		.await?;

	tracing::info!("shutdown");

	Ok(())
}
