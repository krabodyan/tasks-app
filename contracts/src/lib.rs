mod envelope;
pub mod events;

pub use envelope::Envelope;

pub const EXCHANGE: &str = "taskflow";
pub const EXCHANGE_DLX: &str = "taskflow.dlx";

pub const Q_NOTIFY_EVENTS: &str = "notify.events";
pub const Q_NOTIFY_EVENTS_DLQ: &str = "notify.events.dlq";
pub const Q_NOTIFY_EVENTS_RETRY: &str = "notify.events.retry";

pub const Q_ASSIGNMENT_REQUESTS: &str = "assignment.requests";
pub const Q_ASSIGNMENT_REQUESTS_DLQ: &str = "assignment.requests.dlq";
pub const Q_ASSIGNMENT_REQUESTS_RETRY: &str = "assignment.requests.retry";

pub const Q_ASSIGNMENT_RESULTS: &str = "assignment.results";
pub const Q_TASKS_COLLAB_EVENTS: &str = "tasks.collab.events";
pub const Q_COLLAB_TASK_EVENTS: &str = "collab.task.events";

pub const RK_TASK_CREATED: &str = "task.lifecycle.created";
pub const RK_TASK_COMPLETED: &str = "task.lifecycle.completed";
pub const RK_TASK_UPDATED: &str = "task.data.updated";
pub const RK_TASK_ASSIGNMENT_REQUESTED: &str = "task.assignment.requested";
pub const RK_TASK_ASSIGNMENT_REVERTED: &str = "task.assignment.reverted";
pub const RK_TASK_LIST_DELETED: &str = "task.list.deleted";

pub const RK_COLLAB_INVITE_CREATED: &str = "collab.invite.created";
pub const RK_COLLAB_MEMBER_JOINED: &str = "collab.member.joined";
pub const RK_COLLAB_MEMBER_LEFT: &str = "collab.member.left";

pub const RK_NOTIFY_ASSIGNMENT_CONFIRMED: &str = "notify.assignment.confirmed";

pub const BK_TASK_LIFECYCLE: &str = "task.lifecycle.*";
pub const BK_TASK_DATA: &str = "task.data.*";
pub const BK_TASK_ASSIGNMENT: &str = "task.assignment.*";
pub const BK_TASK_LIST: &str = "task.list.*";
pub const BK_COLLAB: &str = "collab.#";
