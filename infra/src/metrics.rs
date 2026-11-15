use std::net::SocketAddrV4;
use std::time::Instant;

use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;
use metrics_exporter_prometheus::{Matcher, PrometheusBuilder};

use crate::config::OtelConfig;

const LATENCY: &str = "http_request_duration_seconds";
const REQUESTS: &str = "http_requests_total";

pub fn init(config: &OtelConfig) -> anyhow::Result<()> {
	let instance = std::env::var("HOSTNAME").unwrap_or_else(|_| "local".into());

	PrometheusBuilder::new()
		.with_http_listener(SocketAddrV4::new(
			config.exporter_host,
			config.exporter_port,
		))
		.add_global_label("service", &config.service)
		.add_global_label("instance", instance)
		.set_buckets_for_metric(
			Matcher::Full(LATENCY.into()),
			&[0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0],
		)?
		.install()?;

	tracing::info!(config.exporter_port, "metrics listening");

	Ok(())
}

pub async fn track_http(req: Request, next: Next) -> Response {
	let method = req.method().to_string();

	let route = req
		.extensions()
		.get::<MatchedPath>()
		.map_or_else(|| "unmatched".to_string(), |p| p.as_str().to_string());

	let start = Instant::now();
	let resp = next.run(req).await;
	let elapsed = start.elapsed().as_secs_f64();

	let status = resp.status().as_u16().to_string();

	metrics::histogram!(
		LATENCY,
		"method" => method.clone(),
		"route" => route.clone()
	)
	.record(elapsed);

	metrics::counter!(
		REQUESTS,
		"method" => method,
		"route" => route,
		"status" => status
	)
	.increment(1);

	resp
}
