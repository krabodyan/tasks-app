import base64
import json
import os
import re
import threading
import time
from uuid import UUID

import httpx

API = os.getenv("TASKFLOW_API", "http://taskflow.local/api/tasks")
KC_TOKEN_URL = os.getenv(
    "TASKFLOW_KC_TOKEN_URL",
    "http://auth.taskflow.local/realms/taskflow/protocol/openid-connect/token",
)
KC_CLIENT = "taskflow"

USERS = dict(
    pair.split(":", 1)
    for pair in os.getenv("AGENT_USERS", "alice:alice,bob:bob").split(",")
)
ACTING_USER = os.getenv("AGENT_USER", "alice")

MAX_TASKS = 30
MAX_TEXT = 300
RATE_LIMIT = 30

_http = httpx.Client(timeout=10)
_tokens: dict[str, tuple[str, float]] = {}
_calls: list[float] = []
_lock = threading.Lock()

_INJECTION = re.compile(
    r"ignore (all |any )?(previous|prior|above)|disregard .{0,30}instructions"
    r"|system prompt|you are now|reveal .{0,20}(key|token|password)"
    r"|ігноруй .{0,30}інструкц|забудь .{0,30}інструкц",
    re.IGNORECASE,
)


def clean(text: str | None) -> str | None:
    if text is None:
        return None
    return _INJECTION.sub("[filtered]", text[:MAX_TEXT])


def _claims(token: str) -> dict:
    part = token.split(".")[1]
    part += "=" * (-len(part) % 4)
    return json.loads(base64.urlsafe_b64decode(part))


def _token(username: str) -> str:
    cached = _tokens.get(username)
    if cached and cached[1] > time.time() + 30:
        return cached[0]
    if username not in USERS:
        raise ValueError(f"unknown user: {username}")
    res = _http.post(
        KC_TOKEN_URL,
        data={
            "grant_type": "password",
            "client_id": KC_CLIENT,
            "username": username,
            "password": USERS[username],
        },
    )
    res.raise_for_status()
    token = res.json()["access_token"]
    _tokens[username] = (token, _claims(token)["exp"])
    return token


def user_id(username: str) -> str:
    return _claims(_token(username))["sub"]


def _request(method: str, path: str, body: dict | None = None):
    with _lock:
        now = time.time()
        _calls[:] = [t for t in _calls if now - t < 60]
        if len(_calls) >= RATE_LIMIT:
            raise RuntimeError("rate limit exceeded, try again later")
        _calls.append(now)

    res = _http.request(
        method,
        f"{API}{path}",
        json=body,
        headers={"Authorization": f"Bearer {_token(ACTING_USER)}"},
    )
    if res.status_code >= 400:
        raise RuntimeError(f"task-service returned HTTP {res.status_code}")
    return res.json() if res.content else None


def _task(t: dict) -> dict:
    return {
        "id": t["id"],
        "list_id": t["list_id"],
        "title": clean(t["title"]),
        "description": clean(t["description"]),
        "status": t["status"],
        "assignee_id": t["assignee_id"],
        "assignment_state": t["assignment_state"],
    }


def create_list(name: str) -> dict:
    return _request("POST", "/lists", {"name": name})


def get_list(list_id: UUID) -> dict:
    res = _request("GET", f"/lists/{list_id}")
    return {"name": clean(res["name"]), "owner_id": res["owner_id"]}


def list_tasks(list_id: UUID) -> list[dict]:
    tasks = _request("GET", f"/lists/{list_id}/tasks")
    return [_task(t) for t in tasks[:MAX_TASKS]]


def get_task(task_id: UUID) -> dict:
    return _task(_request("GET", f"/tasks/{task_id}"))


def create_task(list_id: UUID, title: str, description: str | None) -> dict:
    body = {"list_id": str(list_id), "title": title, "description": description}
    return _request("POST", "/tasks", body)


def update_task(task_id: UUID, fields: dict) -> dict:
    _request("PATCH", f"/tasks/{task_id}", fields)
    return get_task(task_id)


def assign_task(task_id: UUID, username: str) -> dict:
    _request("PATCH", f"/tasks/{task_id}/assign", {"assignee_id": user_id(username)})
    return get_task(task_id)
