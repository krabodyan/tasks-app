use uuid::Uuid;

pub async fn insert(
	tx: &mut sqlx::PgTransaction<'_>,
	event_id: Uuid,
) -> sqlx::Result<bool> {
	let res = sqlx::query(
		"
		INSERT INTO processed_events (event_id)
		VALUES ($1)
		ON CONFLICT (event_id) DO NOTHING
		",
	)
	.bind(event_id)
	.execute(&mut **tx)
	.await?;

	Ok(res.rows_affected() == 1)
}
