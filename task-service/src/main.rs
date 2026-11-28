use std::sync::Arc;

use anyhow::{Context, Result};
use infra::auth::JwtVerifier;
use infra::outbox::OutboxRelay;
use infra::signal::exit_signal;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;

use crate::clients::CollabMemberships;
use crate::config::ServiceConfig;
use crate::handlers::{
	AssignmentDlqHandler, AssignmentResultHandler, CollabEventHandler,
};
use crate::persistence::{PgTaskListRepository, PgTaskRepository};
use crate::service::{ListAccess, TaskListService, TaskService};

mod api;
mod clients;
mod config;
mod domain;
mod handlers;
mod persistence;
mod service;

#[tokio::main]
async fn main() -> Result<()> {
	let ServiceConfig {
		http,
		auth,
		amqp,
		otel,
		pg,
		collab,
	} = ServiceConfig::extract()?;

	let _tracing = infra::tracing::init(&otel)?;
	infra::metrics::init(&otel)?;

	let amqp = infra::amqp::connect(&amqp)
		.await
		.context("amqp connection failed")?;

	let pg = infra::pg::connect_and_migrate(&pg).await?;

	let ch = infra::amqp::publisher_channel(&amqp).await?;
	infra::amqp::declare_topology(&ch).await?;

	let ct = CancellationToken::new();
	let mut joinset = JoinSet::new();

	let task_repo = Arc::new(PgTaskRepository::new(pg.clone()));
	let list_repo = Arc::new(PgTaskListRepository::new(pg.clone()));
	let memberships = Arc::new(CollabMemberships::new(collab));

	let access = ListAccess::new(list_repo.clone(), memberships.clone());
	let tasks = TaskService::new(access.clone(), task_repo.clone());
	let lists = TaskListService::new(access.clone(), list_repo, memberships);

	{
		let ct = ct.clone();
		let ch = ch.clone();

		let handler = AssignmentDlqHandler::new(tasks.clone());

		joinset.spawn(async move {
			let future = infra::amqp::consume(
				&ch,
				contracts::Q_ASSIGNMENT_REQUESTS_DLQ,
				"task-service-saga",
				ct,
				&handler,
			);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "saga task error");
			}

			tracing::info!("saga task shutdown");
		});
	}

	{
		let ct = ct.clone();
		let ch = ch.clone();

		let handler = AssignmentResultHandler::new(tasks.clone());

		joinset.spawn(async move {
			let future = infra::amqp::consume(
				&ch,
				contracts::Q_ASSIGNMENT_RESULTS,
				"task-service-results",
				ct,
				&handler,
			);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "results task error");
			}

			tracing::info!("results task shutdown");
		});
	}

	{
		let ct = ct.clone();
		let ch = ch.clone();

		let handler = CollabEventHandler::new(tasks.clone());

		joinset.spawn(async move {
			let future = infra::amqp::consume(
				&ch,
				contracts::Q_TASKS_COLLAB_EVENTS,
				"task-service-collab",
				ct,
				&handler,
			);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "collab events task error");
			}

			tracing::info!("collab events task shutdown");
		});
	}

	{
		let ct = ct.clone();
		let ch = ch.clone();

		let relay = OutboxRelay::new(pg.clone(), ch);

		joinset.spawn(async move {
			let future = relay.run(ct);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "outbox relay error");
			}

			tracing::info!("outbox relay shutdown");
		});
	};

	{
		let ct = ct.clone();

		let auth = JwtVerifier::new(&auth).await?;
		let state = api::AppState::new(auth, tasks, lists);
		let router = api::router(state);

		joinset.spawn(async move {
			let future = infra::http::serve(http, router, ct);

			if let Err(e) = future.await {
				tracing::error!(error = %e, "http error");
			}
		});
	};

	tokio::select! {
		() = ct.cancelled() => {}
		() = exit_signal() => ct.cancel(),
	}

	joinset.join_all().await;

	infra::amqp::channel_close(&ch).await;
	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	tracing::debug!("shutdown");

	Ok(())
}
