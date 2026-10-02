CREATE TABLE task_lists (
    id    UUID PRIMARY KEY,
    owner UUID NOT NULL,
    name  TEXT NOT NULL
);

CREATE TABLE tasks (
    id               UUID PRIMARY KEY,
    list_id          UUID NOT NULL REFERENCES task_lists (id) ON DELETE CASCADE,

    title            TEXT NOT NULL,
    description      TEXT,

    status           TEXT NOT NULL,
    due_date         TIMESTAMPTZ,

    assignee         UUID,
    assignment_state TEXT NOT NULL,

    CHECK ((assignee IS NULL) = (assignment_state = 'none')),
    CHECK (assignment_state IN ('none', 'pending', 'confirmed')),
    CHECK (status IN ('todo', 'in_progress', 'done'))
);
