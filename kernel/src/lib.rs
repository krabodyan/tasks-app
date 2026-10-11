use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! impl_id {
	($ty:ty) => {
		impl $ty {
			#[must_use]
			pub fn new() -> Self {
				Self(Uuid::new_v4())
			}
		}

		impl Default for $ty {
			fn default() -> Self {
				Self::new()
			}
		}

		impl From<$ty> for Uuid {
			fn from(value: $ty) -> Self {
				value.0
			}
		}

		impl From<Uuid> for $ty {
			fn from(value: Uuid) -> Self {
				Self(value)
			}
		}

		impl std::fmt::Display for $ty {
			fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
				write!(f, "{}", self.0)
			}
		}
	};
}

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct TaskId(Uuid);

impl_id!(TaskId);

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct ListId(Uuid);

impl_id!(ListId);

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct UserId(Uuid);

impl_id!(UserId);

#[derive(
	Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type,
)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct InviteId(Uuid);

impl_id!(InviteId);
