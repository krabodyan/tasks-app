mod envelope;
// mod event;

pub use envelope::Envelope;
// pub use event::TaskEventV1;

pub const EXCHANGE: &str = "taskflow.events";
pub const EXCHANGE_DLX: &str = "taskflow.dlx";

pub const RK_TASK_CREATED: &str = "task.lifecycle.created";
pub const RK_TASK_COMPLETED: &str = "task.lifecycle.completed";

pub const RK_TASK_UPDATED: &str = "task.data.updated";

pub const RK_TASK_ASSIGNMENT_REQUESTED: &str = "task.assignment.requested";
pub const RK_TASK_ASSIGNMENT_REVERTED: &str = "task.assignment.reverted";

pub const RK_ASSIGNMENT_CONFIRMED: &str = "assignment.confirmed";
pub const RK_ASSIGNMENT_REJECTED: &str = "assignment.rejected";

pub const RK_LIST_SHARED: &str = "collab.list.shared";
