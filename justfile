pg := "postgres://taskflow:taskflow@127.0.0.1:5432"
public := env("PUBLIC_URL", "https://taskflow.leopon-palermo.ts.net")

_run service db port:
    TASKFLOW_AUTH__ISSUER="{{ public }}/auth/realms/taskflow" \
    TASKFLOW_AUTH__JWKS="{{ public }}/auth/realms/taskflow/protocol/openid-connect/certs" \
    TASKFLOW_COLLAB__URL="127.0.0.1:5002" \
    TASKFLOW_PG__URL={{ pg }}/{{ db }} \
    TASKFLOW_PG__MIGRATIONS_DIR={{ service }}/migrations  \
    TASKFLOW_HTTP__PORT={{ port }} \
    TASKFLOW_AMQP__URL="amqp://taskflow:taskflow@127.0.0.1:5672/%2f" \
    cargo run -p {{ service }}

run-task: (_run "task-service" "tasks" "5001")
run-collab: (_run "collab-service" "collab" "5002")
run-notify: (_run "notification-service" "notifications" "5003")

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
