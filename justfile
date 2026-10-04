pg := "postgres://taskflow:taskflow@127.0.0.1:5432"

_run service db port:
    TASKFLOW_PG_ADDR={{ pg }}/{{ db }} TASKFLOW_HTTP_PORT={{ port }} cargo run -p {{ service }}

run-task: (_run "task-service" "tasks" "5001")
run-collab: (_run "collab-service" "collab" "5002")
run-notify: (_run "notification-service" "notifications" "5003")
