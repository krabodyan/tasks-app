use log::level_filters::LevelFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, registry};

pub fn init() {
	let timer = ChronoLocal::new("[%H:%M:%S]".to_string());

	let layer_fmt = tracing_subscriber::fmt::layer()
		.compact()
		.with_timer(timer)
		.with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
		.with_line_number(true);

	let level = EnvFilter::builder()
		.with_default_directive(LevelFilter::INFO.into())
		.from_env_lossy();

	registry().with(level).with(layer_fmt).init();
}
