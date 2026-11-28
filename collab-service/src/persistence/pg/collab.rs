use async_trait::async_trait;
use contracts::events::CollabEventV1;
use kernel::{InviteId, ListId, UserId};
use sqlx::PgPool;

use crate::domain::{
	CollabRepository, DomainError, Invite, Membership, Result,
};

#[derive(Clone)]
pub struct PgCollabRepository {
	pool: PgPool,
}

impl PgCollabRepository {
	#[must_use]
	pub fn new(pool: PgPool) -> Self {
		Self { pool }
	}
}

fn map_unique(err: sqlx::Error) -> DomainError {
	match err {
		sqlx::Error::Database(e) if e.is_unique_violation() => {
			DomainError::AlreadyExists
		}
		other => DomainError::from(other),
	}
}

async fn write_outbox(
	tx: &mut sqlx::PgTransaction<'_>,
	event: CollabEventV1,
) -> Result<()> {
	infra::outbox::insert(
		tx,
		event.list_id().into(),
		event.routing_key(),
		event,
	)
	.await?;

	Ok(())
}

#[async_trait]
impl CollabRepository for PgCollabRepository {
	async fn create_invite(&self, invite: &Invite) -> Result<()> {
		let mut tx = self.pool.begin().await?;

		sqlx::query(
			"
			INSERT INTO invites
			(id, user_id, list_id, status, created_at)
			VALUES ($1, $2, $3, 'pending', $4)
			ON CONFLICT (id) DO NOTHING
			",
		)
		.bind(invite.id())
		.bind(invite.user_id())
		.bind(invite.list_id())
		.bind(invite.created_at())
		.execute(&mut *tx)
		.await
		.map_err(map_unique)?;

		write_outbox(
			&mut tx,
			CollabEventV1::InviteCreated {
				invite_id: invite.id(),
				list_id: invite.list_id(),
				user_id: invite.user_id(),
			},
		)
		.await?;

		tx.commit().await?;

		Ok(())
	}

	async fn accept_invite(
		&self,
		id: InviteId,
		user_id: UserId,
	) -> Result<Membership> {
		let mut tx = self.pool.begin().await?;

		let invite: Invite = sqlx::query_as(
			"
			UPDATE invites
			SET status = 'accepted'
			WHERE id = $1 and user_id = $2 AND status = 'pending'
			RETURNING *
			",
		)
		.bind(id)
		.bind(user_id)
		.fetch_optional(&mut *tx)
		.await?
		.ok_or(DomainError::NotFound)?;

		let membership = Membership::member(invite.list_id(), invite.user_id());

		sqlx::query(
			"
			INSERT INTO memberships
			(list_id, user_id, role)
			VALUES
			($1, $2, $3)
			",
		)
		.bind(membership.list_id())
		.bind(membership.user_id())
		.bind(membership.role())
		.execute(&mut *tx)
		.await
		.map_err(map_unique)?;

		write_outbox(
			&mut tx,
			CollabEventV1::MemberJoined {
				list_id: membership.list_id(),
				user_id: membership.user_id(),
			},
		)
		.await?;

		tx.commit().await?;

		Ok(membership)
	}

	async fn decline_invite(
		&self,
		id: InviteId,
		user_id: UserId,
	) -> Result<()> {
		let res = sqlx::query(
			"
			UPDATE invites
			SET status = 'declined'
			WHERE id = $1 AND user_id = $2 AND status = 'pending'
			",
		)
		.bind(id)
		.bind(user_id)
		.execute(&self.pool)
		.await?;

		if res.rows_affected() == 0 {
			return Err(DomainError::NotFound);
		}

		Ok(())
	}

	async fn find_invite(&self, id: InviteId) -> Result<Option<Invite>> {
		sqlx::query_as(
			"
			SELECT * FROM invites
			WHERE id = $1
			",
		)
		.bind(id)
		.fetch_optional(&self.pool)
		.await
		.map_err(Into::into)
	}

	async fn pending_invites(&self, user_id: UserId) -> Result<Vec<Invite>> {
		sqlx::query_as(
			"
			SELECT * FROM invites
			WHERE user_id = $1 AND status = 'pending'
			ORDER BY created_at DESC
			",
		)
		.bind(user_id)
		.fetch_all(&self.pool)
		.await
		.map_err(Into::into)
	}

	async fn add_member(&self, m: &Membership) -> Result<()> {
		let mut tx = self.pool.begin().await?;

		sqlx::query(
			"
			INSERT INTO memberships
			(list_id, user_id, role, joined_at)
			VALUES
			($1, $2, $3, $4)
			",
		)
		.bind(m.list_id())
		.bind(m.user_id())
		.bind(m.role())
		.bind(m.joined_at())
		.execute(&mut *tx)
		.await
		.map_err(map_unique)?;

		write_outbox(
			&mut tx,
			CollabEventV1::MemberJoined {
				list_id: m.list_id(),
				user_id: m.user_id(),
			},
		)
		.await?;

		tx.commit().await?;

		Ok(())
	}

	async fn is_member(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<bool> {
		sqlx::query(
			"
			SELECT 1 FROM memberships
			WHERE list_id = $1 AND user_id = $2
			",
		)
		.bind(list_id)
		.bind(user_id)
		.fetch_optional(&self.pool)
		.await
		.map_err(Into::into)
		.map(|row| row.is_some())
	}

	async fn is_owner(&self, list_id: ListId, user_id: UserId) -> Result<bool> {
		sqlx::query(
			"
			SELECT 1 FROM memberships
			WHERE list_id = $1 AND user_id = $2 AND role = 'owner'
			",
		)
		.bind(list_id)
		.bind(user_id)
		.fetch_optional(&self.pool)
		.await
		.map_err(Into::into)
		.map(|row| row.is_some())
	}

	async fn members(&self, list_id: ListId) -> Result<Vec<Membership>> {
		sqlx::query_as(
			"
			SELECT * FROM memberships
			WHERE list_id = $1
			",
		)
		.bind(list_id)
		.fetch_all(&self.pool)
		.await
		.map_err(Into::into)
	}

	async fn user_lists(&self, user_id: UserId) -> Result<Vec<Membership>> {
		sqlx::query_as(
			"
			SELECT * FROM memberships
			WHERE user_id = $1
			",
		)
		.bind(user_id)
		.fetch_all(&self.pool)
		.await
		.map_err(Into::into)
	}

	async fn remove_member(
		&self,
		list_id: ListId,
		user_id: UserId,
	) -> Result<()> {
		let mut tx = self.pool.begin().await?;

		let res = sqlx::query(
			"
			DELETE FROM memberships
			WHERE list_id = $1 AND user_id = $2 AND role = 'member'
			",
		)
		.bind(list_id)
		.bind(user_id)
		.execute(&mut *tx)
		.await?;

		if res.rows_affected() == 0 {
			return Err(DomainError::NotFound);
		}

		write_outbox(&mut tx, CollabEventV1::MemberLeft { list_id, user_id })
			.await?;

		tx.commit().await?;

		Ok(())
	}

	async fn delete_list(&self, list_id: ListId) -> Result<()> {
		let mut tx = self.pool.begin().await?;

		sqlx::query(
			"
			DELETE FROM memberships
			WHERE list_id = $1
			",
		)
		.bind(list_id)
		.execute(&mut *tx)
		.await?;

		sqlx::query(
			"
			DELETE FROM invites
			WHERE list_id = $1
			",
		)
		.bind(list_id)
		.execute(&mut *tx)
		.await?;

		tx.commit().await?;

		Ok(())
	}
}
