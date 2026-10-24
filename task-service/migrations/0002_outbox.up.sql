CREATE TABLE outbox (
    id UUID PRIMARY KEY,
    routing_key TEXT NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    published_at TIMESTAMPTZ
);

CREATE INDEX output_unpublished_idx
ON outbox (created_at)
WHERE published_at IS NULL;
