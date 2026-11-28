pg := "postgres://taskflow:taskflow@127.0.0.1:5432"
public := "https://auth.taskflow.local"

_run service db port scope:
    TASKFLOW_AUTH__ISSUER="{{ public }}/realms/taskflow" \
    TASKFLOW_AUTH__JWKS="{{ public }}/realms/taskflow/protocol/openid-connect/certs" \
    TASKFLOW_AUTH__SCOPE="{{ scope }}" \
    TASKFLOW_COLLAB__URL="127.0.0.1:5002" \
    TASKFLOW_PG__URL={{ pg }}/{{ db }} \
    TASKFLOW_PG__MIGRATIONS_DIR={{ service }}/migrations  \
    TASKFLOW_HTTP__PORT={{ port }} \
    TASKFLOW_OTEL__ENDPOINT="http://127.0.0.1:4317" \
    TASKFLOW_OTEL__SERVICE={{ service }} \
    TASKFLOW_OTEL__EXPORTER_HOST="0.0.0.0" \
    TASKFLOW_OTEL__EXPORTER_PORT=$(({{ port }} + 4000)) \
    TASKFLOW_AMQP__URL="amqp://taskflow:taskflow@127.0.0.1:5672/%2f" \
    cargo run -p {{ service }}

run-task: (_run "task-service" "tasks" "5001" "tasks")
run-collab: (_run "collab-service" "collab" "5002" "collab")
run-notify: (_run "notification-service" "notifications" "5003" "")

scale count:
    docker compose -p taskflow scale collab-service={{ count }} task-service={{ count }} notification-service={{ count }}

dev:
    docker compose up -d

up:
    docker compose --profile build up -d

up-build:
    docker compose --profile build up -d --build

down:
    docker compose --profile build down
