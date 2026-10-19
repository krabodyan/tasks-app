use kernel::{ListId, UserId};

use super::error::{ApiError, Result};
use crate::domain::CollabRepository;

pub async fn ensure_owner(
	collab: &dyn CollabRepository,
	list_id: ListId,
	user_id: UserId,
) -> Result<()> {
	if collab.is_owner(list_id, user_id).await? {
		Ok(())
	} else {
		Err(ApiError::Forbidden)
	}
}
