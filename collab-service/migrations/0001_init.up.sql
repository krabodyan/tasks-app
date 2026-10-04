CREATE TABLE memberships (
    list_id     UUID NOT NULL,
    user_id     UUID NOT NULL,
    role        TEXT NOT NULL,
    joined_at   TIMESTAMPTZ NOT NULL DEFAULT now(),

    CHECK (role IN ('member', 'owner'))
);

CREATE TABLE invites (
    id               UUID PRIMARY KEY,
    list_id          UUID NOT NULL,
    user_id          UUID NOT NULL,
    status           TEXT NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),

    CHECK (status IN ('penging', 'accepted', 'declined'))
);
