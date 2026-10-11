use std::sync::Arc;

use anyhow::{Context, Result};
use infra::auth::JwtVerifier;

use crate::clients::CollabMemberships;
use crate::config::ServiceConfig;
use crate::messaging::AmqpTaskEventPublisher;
use crate::persistence::{PgTaskListRepository, PgTaskRepository};
use crate::service::{ListAccess, TaskListService, TaskService};

mod api;
mod clients;
mod config;
mod domain;
mod messaging;
mod persistence;
mod service;

#[tokio::main]
async fn main() -> Result<()> {
	infra::tracing::init();

	let ServiceConfig {
		http,
		auth,
		amqp,
		pg,
		collab,
	} = ServiceConfig::extract()?;

	let amqp = infra::amqp::connect(&amqp)
		.await
		.context("amqp connection failed")?;

	let pg = infra::pg::connect_and_migrate(&pg).await?;

	let router = {
		let events = {
			let ch = infra::amqp::publisher_channel(&amqp).await?;
			infra::amqp::declare_topology(&ch).await?;
			Arc::new(AmqpTaskEventPublisher::new(ch))
		};

		let task_repo = Arc::new(PgTaskRepository::new(pg.clone()));
		let list_repo = Arc::new(PgTaskListRepository::new(pg.clone()));
		let memberships = Arc::new(CollabMemberships::new(collab));

		let access = ListAccess::new(list_repo.clone(), memberships.clone());

		let tasks =
			TaskService::new(access.clone(), task_repo.clone(), events.clone());

		let lists =
			TaskListService::new(access.clone(), list_repo, memberships);

		let auth = JwtVerifier::new(&auth).await?;

		let state = api::AppState::new(auth, tasks, lists);

		api::router(state)
	};

	infra::http::serve(http, router).await?;

	infra::amqp::close(&amqp).await;
	infra::pg::close(&pg).await;

	tracing::debug!("shutdown");

	Ok(())
}
