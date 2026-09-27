use tokio::signal::unix::{SignalKind, signal};

pub async fn exit_signal() {
	tracing::trace!("signal start");

	let mut sigint = signal(SignalKind::interrupt())
		.expect("failed to install SIGINT handler");

	let mut sigterm = signal(SignalKind::terminate())
		.expect("failed to install SIGTERM handler");

	tokio::select! {
		_ = sigint.recv() => {
			tracing::warn!("SIGINT received");
		},
		_ = sigterm.recv() => {
			tracing::warn!("SIGTERM received");
		},
	}
}
