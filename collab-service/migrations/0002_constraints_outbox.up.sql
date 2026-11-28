ALTER TABLE memberships ADD PRIMARY KEY (list_id, user_id);

DROP INDEX invites_one_pending_idx;

CREATE UNIQUE INDEX invites_one_pending_idx
ON invites (list_id, user_id)
WHERE status = 'pending';

CREATE UNIQUE INDEX memberships_one_owner_idx
ON memberships (list_id)
WHERE role = 'owner';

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
