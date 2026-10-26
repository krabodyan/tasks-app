CREATE TABLE task_lists (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    owner_id UUID NOT NULL
);

CREATE TABLE tasks (
    id UUID PRIMARY KEY,
    list_id UUID NOT NULL REFERENCES task_lists (id) ON DELETE CASCADE,

    title TEXT NOT NULL,
    description TEXT,

    status TEXT NOT NULL,
    due_date TIMESTAMPTZ,

    assignee_id UUID,
    assigned_at TIMESTAMPTZ,
    assignment_state TEXT NOT NULL,

    CHECK (status IN ('todo', 'in_progress', 'done')),
    CHECK (assignment_state IN ('none', 'pending', 'confirmed')),
    CHECK ((assignee_id IS NULL) = (assignment_state = 'none')),
    CHECK ((assigned_at IS NULL) = (assignment_state = 'none'))
);
