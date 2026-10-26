use anyhow::Result;
use axum::Router;
use axum::http::{HeaderName, HeaderValue};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tower_http::LatencyUnit;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer};

use crate::config::HttpConfig;

pub async fn serve(
	config: HttpConfig,
	router: Router,
	ct: CancellationToken,
) -> Result<()> {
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

	let instance_layer = {
		let instance = std::env::var("HOSTNAME").unwrap_or_else(|e| {
			tracing::error!(error = %e, "HOSTNAME var error");
			"local".into()
		});
		SetResponseHeaderLayer::overriding(
			HeaderName::from_static("x-instance"),
			HeaderValue::from_str(&instance)?,
		)
	};

	let app = router.layer(trace_layer).layer(instance_layer);

	axum::serve(listener, app)
		.with_graceful_shutdown(ct.cancelled_owned())
		.into_future()
		.await?;

	tracing::info!("shutdown");

	Ok(())
}
