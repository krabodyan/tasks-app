import uuid

import httpx
import uvicorn
from a2a.server.agent_execution import AgentExecutor
from a2a.server.apps import A2AStarletteApplication
from a2a.server.request_handlers import DefaultRequestHandler
from a2a.server.tasks import InMemoryTaskStore
from a2a.types import AgentCard


def serve(card: AgentCard, executor: AgentExecutor, port: int) -> None:
    handler = DefaultRequestHandler(
        agent_executor=executor, task_store=InMemoryTaskStore()
    )
    app = A2AStarletteApplication(agent_card=card, http_handler=handler).build()
    uvicorn.run(app, host="127.0.0.1", port=port)


async def send(url: str, text: str) -> str:
    payload = {
        "jsonrpc": "2.0",
        "id": str(uuid.uuid4()),
        "method": "message/send",
        "params": {
            "message": {
                "role": "user",
                "parts": [{"kind": "text", "text": text}],
                "messageId": str(uuid.uuid4()),
            }
        },
    }
    async with httpx.AsyncClient(timeout=60) as http:
        res = await http.post(url, json=payload)
        res.raise_for_status()
        body = res.json()
    if "error" in body:
        raise RuntimeError(body["error"].get("message", "a2a error"))
    parts = body["result"].get("parts", [])
    return " ".join(p["text"] for p in parts if p.get("kind") == "text")
