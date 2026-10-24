mod envelope;
pub mod events;

pub use envelope::Envelope;

pub const EXCHANGE: &str = "taskflow";
pub const EXCHANGE_DLX: &str = "taskflow.dlx";

pub const Q_NOTIFY_EVENTS: &str = "notify.events";
pub const Q_NOTIFY_EVENTS_DLQ: &str = "notify.events.dlq";

pub const RK_TASK_CREATED: &str = "task.lifecycle.created";
pub const RK_TASK_COMPLETED: &str = "task.lifecycle.completed";

pub const RK_TASK_UPDATED: &str = "task.data.updated";

pub const BK_TASK_LIFECYCLE: &str = "task.lifecycle.*";
pub const BK_TASK_DATA: &str = "task.data.*";
