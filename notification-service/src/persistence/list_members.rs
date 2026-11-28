use kernel::{ListId, UserId};

pub async fn insert(
	tx: &mut sqlx::PgTransaction<'_>,
	list_id: ListId,
	user_id: UserId,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		INSERT INTO list_members (list_id, user_id)
		VALUES ($1, $2)
		ON CONFLICT DO NOTHING
		",
	)
	.bind(list_id)
	.bind(user_id)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn delete(
	tx: &mut sqlx::PgTransaction<'_>,
	list_id: ListId,
	user_id: UserId,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		DELETE FROM list_members
		WHERE list_id = $1 AND user_id = $2
		",
	)
	.bind(list_id)
	.bind(user_id)
	.execute(&mut **tx)
	.await?;

	Ok(())
}

pub async fn delete_list(
	tx: &mut sqlx::PgTransaction<'_>,
	list_id: ListId,
) -> sqlx::Result<()> {
	sqlx::query(
		"
		DELETE FROM list_members
		WHERE list_id = $1
		",
	)
	.bind(list_id)
	.execute(&mut **tx)
	.await?;

	Ok(())
}
