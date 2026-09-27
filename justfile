run-task:
    TASKFLOW_HTTP_PORT=5001 cargo run -p task-service

run-collab:
    TASKFLOW_HTTP_PORT=5002 cargo run -p collab-service

run-notify:
    TASKFLOW_HTTP_PORT=5003 cargo run -p notification-service
