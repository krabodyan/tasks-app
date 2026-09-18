use tokio::signal::unix::{SignalKind, signal};

pub async fn exit_signal() {
	log::info!("signal start");

	let mut sigint = signal(SignalKind::interrupt())
		.expect("failed to install SIGINT handler");

	let mut sigterm = signal(SignalKind::terminate())
		.expect("failed to install SIGTERM handler");

	tokio::select! {
		_ = sigint.recv() => {
			log::info!("SIGINT received");
		},
		_ = sigterm.recv() => {
			log::info!("SIGTERM received");
		},
	}
}
