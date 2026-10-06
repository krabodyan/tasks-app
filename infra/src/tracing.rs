use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::prelude::*;
use tracing_subscriber::{EnvFilter, registry};

pub fn init() {
	let timer = ChronoLocal::new(String::from("[%H:%M:%S]"));

	let layer_fmt = tracing_subscriber::fmt::layer()
		.compact()
		.with_timer(timer)
		.with_line_number(true);

	let level = EnvFilter::builder()
		.parse("debug,sqlx=warn,lapin=warn,hyper_util=warn")
		.expect("bad directive");

	registry().with(level).with(layer_fmt).init();
}
