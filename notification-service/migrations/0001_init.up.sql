CREATE TABLE list_members (
    list_id UUID NOT NULL,
    user_id UUID NOT NULL,

    PRIMARY KEY (list_id, user_id)
);

CREATE TABLE notifications (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL,
    list_id UUID,
    task_id UUID,
    kind TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    read_at TIMESTAMPTZ,

    CHECK (kind IN ('task_changed', 'assigned', 'invite', 'reminder'))
);

CREATE INDEX notifications_user_idx
ON notifications (user_id, created_at DESC);

CREATE TABLE reminders (
    id UUID PRIMARY KEY,
    task_id UUID NOT NULL,
    user_id UUID NOT NULL,
    remind_at TIMESTAMPTZ NOT NULL,
    state TEXT NOT NULL,

    CHECK (state IN ('scheduled', 'sent', 'cancelled'))
);

CREATE UNIQUE INDEX reminders_one_scheduled_idx
ON reminders (task_id, user_id)
WHERE state = 'scheduled';

CREATE TABLE processed_events (
    event_id UUID PRIMARY KEY,
    processed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE outbox (
    id UUID PRIMARY KEY,
    routing_key TEXT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    published_at TIMESTAMPTZ
);

CREATE INDEX outbox_unpublished_idx
ON outbox (created_at)
WHERE published_at IS NULL;
