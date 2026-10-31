import inspect
from typing import Annotated, Literal, get_type_hints
from uuid import UUID

from pydantic import Field, create_model

import api

Title = Annotated[str, Field(min_length=1, max_length=200)]
Description = Annotated[str, Field(max_length=2000)]
Username = Annotated[
    Literal["alice", "bob"], Field(description="username of the assignee")
]


def create_list(name: Annotated[str, Field(min_length=1, max_length=100)]) -> dict:
    """Create a new task list. Returns its id."""
    return api.create_list(name)


def get_list(list_id: UUID) -> dict:
    """Get a task list (name and owner) by id."""
    return api.get_list(list_id)


def list_tasks(list_id: UUID) -> list[dict]:
    """List tasks of a task list (at most 30). Use it to find a task by title."""
    return api.list_tasks(list_id)


def get_task(task_id: UUID) -> dict:
    """Get one task by id."""
    return api.get_task(task_id)


def create_task(
    list_id: UUID, title: Title, description: Description | None = None
) -> dict:
    """Create a task in a list. Returns the id of the new task."""
    return api.create_task(list_id, title, description)


def update_task(
    task_id: UUID,
    title: Title | None = None,
    description: Description | None = None,
    status: Literal["todo", "in_progress", "done"] | None = None,
) -> dict:
    """Update title, description or status of a task. Pass only fields to change."""
    fields = {
        k: v
        for k, v in {"title": title, "description": description, "status": status}.items()
        if v is not None
    }
    if not fields:
        raise ValueError("nothing to update")
    return api.update_task(task_id, fields)


def assign_task(task_id: UUID, assignee: Username) -> dict:
    """Assign a task to a user (alice or bob). Assignment is confirmed asynchronously."""
    return api.assign_task(task_id, assignee)


TOOLS = [create_list, get_list, list_tasks, get_task, create_task, update_task, assign_task]


def args_model(fn):
    hints = get_type_hints(fn, include_extras=True)
    fields = {
        name: (hints[name], ... if p.default is p.empty else p.default)
        for name, p in inspect.signature(fn).parameters.items()
    }
    return create_model(fn.__name__, **fields)


def openai_schemas() -> list[dict]:
    return [
        {
            "type": "function",
            "function": {
                "name": fn.__name__,
                "description": inspect.getdoc(fn),
                "parameters": args_model(fn).model_json_schema(),
            },
        }
        for fn in TOOLS
    ]


def call(name: str, arguments: dict):
    fn = next((f for f in TOOLS if f.__name__ == name), None)
    if fn is None:
        raise ValueError(f"unknown tool: {name}")
    args = args_model(fn).model_validate(arguments)
    return fn(**{k: getattr(args, k) for k in type(args).model_fields})
