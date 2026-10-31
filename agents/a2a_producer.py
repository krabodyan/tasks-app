import asyncio
import os

from a2a.server.agent_execution import AgentExecutor, RequestContext
from a2a.server.events import EventQueue
from a2a.types import AgentCapabilities, AgentCard, AgentSkill
from a2a.utils import new_agent_text_message

import a2a_common
import llm_client

PORT = 9001
CONSUMER_URL = os.getenv("A2A_CONSUMER_URL", "http://127.0.0.1:9002/")

card = AgentCard(
    name="taskflow-producer",
    description="Creates, updates and assigns tasks in task-service.",
    url=f"http://127.0.0.1:{PORT}/",
    version="1.0.0",
    default_input_modes=["text"],
    default_output_modes=["text"],
    capabilities=AgentCapabilities(streaming=False),
    skills=[
        AgentSkill(
            id="create_task",
            name="Create task",
            description="Create a task in a list.",
            tags=["tasks", "create"],
            examples=["In list <list_id> create a task 'Write report'"],
        ),
        AgentSkill(
            id="assign_task",
            name="Assign task",
            description="Find a task by title (create if missing) and assign it to alice or bob.",
            tags=["tasks", "assign"],
            examples=["In list <list_id> assign task 'Write report' to bob"],
        ),
    ],
)


class Producer(AgentExecutor):
    async def execute(self, context: RequestContext, event_queue: EventQueue) -> None:
        result = await asyncio.to_thread(
            llm_client.run_agent, context.get_user_input()
        )
        try:
            notice = await a2a_common.send(CONSUMER_URL, result)
        except Exception as e:
            notice = f"consumer unavailable: {e}"
        await event_queue.enqueue_event(
            new_agent_text_message(f"{result}\n\nConsumer notification: {notice}")
        )

    async def cancel(self, context: RequestContext, event_queue: EventQueue) -> None:
        raise NotImplementedError("cancel is not supported")


if __name__ == "__main__":
    a2a_common.serve(card, Producer(), PORT)
