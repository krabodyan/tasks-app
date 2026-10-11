mod envelope;
pub mod events;

pub use envelope::Envelope;

pub const EXCHANGE: &str = "taskflow.events";

pub const Q_NOTIFY_EVENTS: &str = "notify.events";

pub const RK_TASK_CREATED: &str = "task.lifecycle.created";
pub const RK_TASK_COMPLETED: &str = "task.lifecycle.completed";

pub const RK_TASK_UPDATED: &str = "task.data.updated";

pub const BK_TASK_LIFECYCLE: &str = "task.lifecycle.*";
pub const BK_TASK_DATA: &str = "task.data.*";

// pub const RK_TASK_ASSIGNMENT_REQUESTED: &str = "task.assignment.requested";
// pub const RK_TASK_ASSIGNMENT_REVERTED: &str = "task.assignment.reverted";

// pub const RK_ASSIGNMENT_CONFIRMED: &str = "assignment.confirmed";
// pub const RK_ASSIGNMENT_REJECTED: &str = "assignment.rejected";

// pub const RK_LIST_SHARED: &str = "collab.list.shared";
