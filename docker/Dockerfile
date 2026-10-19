FROM lukemathwalker/cargo-chef:latest-rust-1.99-bookworm AS chef

ENV CARGO_HOME=/usr/local/cargo
WORKDIR /app

# ----------------------------------------------

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ----------------------------------------------

FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

RUN --mount=type=cache,sharing=locked,target=${CARGO_HOME}/registry \
    --mount=type=cache,sharing=locked,target=${CARGO_HOME}/git \
    cargo chef cook \
    --recipe-path recipe.json \
    --locked

COPY . .

RUN --mount=type=cache,sharing=locked,target=${CARGO_HOME}/registry \
    --mount=type=cache,sharing=locked,target=${CARGO_HOME}/git \
    cargo build --locked \
    -p task-service \
    -p collab-service \
    -p notification-service


# ----------------------------------------------

FROM debian:bookworm-slim AS runtime-base

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 app

USER app

# ----------------------------------------------

FROM runtime-base AS task-service
COPY /task-service/migrations/ /app/migrations
COPY --from=builder /app/target/debug/task-service /usr/local/bin/

ENTRYPOINT [ "/usr/local/bin/task-service" ]

# ----------------------------------------------

FROM runtime-base AS collab-service
COPY /collab-service/migrations/ /app/migrations
COPY --from=builder /app/target/debug/collab-service /usr/local/bin/

ENTRYPOINT [ "/usr/local/bin/collab-service" ]

# ----------------------------------------------

FROM runtime-base AS notification-service
COPY --from=builder /app/target/debug/notification-service /usr/local/bin/

ENTRYPOINT [ "/usr/local/bin/notification-service" ]




