use opentelemetry::trace::{TraceContextExt as _, TracerProvider as _};
use opentelemetry_otlp::{SpanExporter, WithExportConfig as _};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_opentelemetry::OpenTelemetrySpanExt as _;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, registry};

use crate::config::OtelConfig;

const DEFAULT_LOG: &str = "debug,sqlx=warn,lapin=warn,hyper_util=warn,h2=warn,tonic=warn,tower=warn,hyper=warn,reqwest=warn";

pub struct TracingGuard(SdkTracerProvider);

impl Drop for TracingGuard {
	fn drop(&mut self) {
		if let Err(e) = self.0.shutdown() {
			tracing::error!(error = %e, "tracing shutdown failed");
		}
	}
}

pub fn init(config: &OtelConfig) -> anyhow::Result<TracingGuard> {
	let layer_fmt = tracing_subscriber::fmt::layer()
		.json()
		.with_line_number(true)
		.with_span_list(true)
		.with_current_span(true)
		.with_span_events(FmtSpan::CLOSE);

	let level = EnvFilter::builder().parse(DEFAULT_LOG)?;

	opentelemetry::global::set_text_map_propagator(
		TraceContextPropagator::new(),
	);

	let provider = {
		let exporter = SpanExporter::builder()
			.with_tonic()
			.with_endpoint(&config.endpoint)
			.build()?;

		let resource = Resource::builder()
			.with_service_name(config.service.clone())
			.build();

		SdkTracerProvider::builder()
			.with_batch_exporter(exporter)
			.with_resource(resource)
			.build()
	};

	let layer_otel = tracing_opentelemetry::layer()
		.with_tracer(provider.tracer(config.service.clone()));

	registry()
		.with(level)
		.with(layer_fmt)
		.with(layer_otel)
		.init();

	Ok(TracingGuard(provider))
}

#[must_use]
pub fn extract(headers: &http::HeaderMap) -> opentelemetry::Context {
	opentelemetry::global::get_text_map_propagator(|p| {
		p.extract(&opentelemetry_http::HeaderExtractor(headers))
	})
}

pub fn inject(headers: &mut http::HeaderMap) {
	let cx = tracing::Span::current().context();
	opentelemetry::global::get_text_map_propagator(|p| {
		p.inject_context(&cx, &mut opentelemetry_http::HeaderInjector(headers));
	});
}

#[must_use]
pub fn trace_id(span: &tracing::Span) -> Option<String> {
	let cx = span.context();
	let span = cx.span();
	let scx = span.span_context();
	scx.is_valid().then(|| scx.trace_id().to_string())
}

#[must_use]
pub fn current_traceparent() -> Option<String> {
	let cx = tracing::Span::current().context();
	let mut carrier = std::collections::HashMap::new();

	opentelemetry::global::get_text_map_propagator(|p| {
		p.inject_context(&cx, &mut carrier);
	});

	carrier.remove("traceparent")
}

#[must_use]
pub fn extract_traceparent(traceparent: &str) -> opentelemetry::Context {
	let carrier = std::collections::HashMap::from([(
		"traceparent".to_string(),
		traceparent.to_string(),
	)]);

	opentelemetry::global::get_text_map_propagator(|p| p.extract(&carrier))
}
