use anyhow::Result;
use axum::Router;
use tokio::net::TcpListener;
use tower_http::LatencyUnit;
use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer};

use crate::config::HttpConfig;
use crate::signal::exit_signal;

pub async fn serve(config: HttpConfig, router: Router) -> Result<()> {
	let addr = config.addr();

	tracing::info!("listening on: {addr}");

	let listener = TcpListener::bind(addr).await?;

	let trace_layer = {
		let on_request = DefaultOnRequest::new().level(tracing::Level::DEBUG);

		let on_response = DefaultOnResponse::new()
			.level(tracing::Level::INFO)
			.latency_unit(LatencyUnit::Millis);

		TraceLayer::new_for_http()
			.make_span_with(|req: &axum::http::Request<_>| {
				tracing::info_span!("http", method = %req.method(), path = %req.uri().path())
			})
			.on_request(on_request)
			.on_response(on_response)
			.on_eos(())
	};

	let app = router.layer(trace_layer);

	axum::serve(listener, app)
		.with_graceful_shutdown(exit_signal())
		.into_future()
		.await?;

	tracing::info!("shutdown");

	Ok(())
}
