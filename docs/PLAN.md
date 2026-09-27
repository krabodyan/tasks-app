# TaskFlow — план реалізації по спринтах

Один спринт ≈ одна лабораторна. Кожен спринт закінчується **демо-скриптом**, який
відтворює те, що треба показати в протоколі. Пиши демо одразу — скріншоти для протоколу
беруться з нього, а не відтворюються вручну за тиждень.

Легенда: `[ ]` — задача, **DoD** — критерій готовності.

---

## Sprint 0 — ЛР1: декомпозиція (ти зараз тут)

Коду майже немає, лише прибирання. Основна робота — діаграми.

### Документи (це і є протокол ЛР1)
- [x] Event Storming борда (Miro / EventStorming.com): domain events на помаранчевих →
      commands на синіх → aggregates на жовтих → bounded contexts як рамки. Скріншот у протокол.
- [x] Context map: 3 контексти + Keycloak, підписані відношення
      (Customer/Supplier, Published Language, Conformist). Є в `ARCHITECTURE.md` §1 як mermaid.
- [x] Entities / Aggregates / Value objects для **Task Management** і **Collaboration** — готово в `ARCHITECTURE.md` §1.
- [x] Ubiquitous language — глосарій, `ARCHITECTURE.md` §1.
- [x] Компонентна діаграма мікросервісів + інфраструктури — `ARCHITECTURE.md` §2.
- [x] Sequence-діаграма міжсервісних викликів — `ARCHITECTURE.md` §4 (сага) + додати простішу
      для «створити задачу в спільному списку» (sync-перевірка прав + async-подія).
- [x] Висновки: чому саме 3 сервіси; переваги (незалежний деплой, ізоляція відмов, масштабування
      лише гарячого task-service) і недоліки (eventual consistency, розподілені транзакції,
      операційна складність) **для цієї конкретної задачі**, не загальні слова.

### Код (легке прибирання, ~30 хв)
- [x] Видалити крейт `scheduler-service`, прибрати з `[workspace] members`.
- [x] Видалити `redpanda` з `docker-compose.yml`.
- [ ] Перейменувати `TOPIC_*` у `contracts` на routing keys RabbitMQ (`RK_TASK_CREATED` і т.д.).
- [x] Додати конструктори/`Display` для `TaskId`/`ListId`/`UserId` (зараз поле приватне — крейт непридатний до використання).

**DoD:** протокол ЛР1 зібраний, workspace збирається (`cargo check`), 3 сервісні крейти.

---

## Sprint 1 — ЛР2/A: walking skeleton

Мета: три сервіси, один `docker compose up`, запити ходять через Traefik.

- [ ] `shared-infra`: `config` (env через `envy`/`figment`), `http::serve` (спільний bootstrap:
      telemetry + listener + graceful shutdown + `/health`, `/ready`, `X-Instance` з `HOSTNAME`).
- [ ] Dockerfile на сервіс: multi-stage, `cargo-chef` для кешу залежностей, `distroless`/`debian-slim` runtime, non-root.
- [ ] `deploy/docker-compose.yml`: `traefik`, `postgres` (init-скрипт на 3 БД), 3 сервіси з Docker-лейблами.
- [ ] `sqlx` + міграції на сервіс, `sqlx::migrate!` на старті.
- [ ] **task-service**: домен `Task`/`TaskList` + CRUD
      (`POST/GET/PATCH/DELETE /api/tasks/lists`, `/api/tasks/tasks`, `POST .../complete`).
- [ ] **collab-service**: `ListMembership`, `POST /api/collab/lists/{id}/members`,
      `GET /api/collab/lists/{id}/members/{user_id}` (той самий ендпоінт потім викликає task-service).
- [ ] **notification-service**: `GET /api/notify/feed`, поки що порожня таблиця.
- [ ] Postman/`.http`-колекція або `scripts/demo-crud.sh`.

**DoD:** `docker compose up -d` → `curl localhost/api/tasks/lists` працює; всі три сервіси
видно в дашборді Traefik; міграції накатуються самі.

---

## Sprint 2 — ЛР2/B: синхронна взаємодія, discovery, масштабування

- [ ] `shared-infra::client`: `reqwest` + timeout + retry з jitter + **circuit breaker**
      (Closed/Open/HalfOpen, поріг 5, cooldown 10s) + прокид `traceparent`.
      `pool_max_idle_per_host(0)` для internal-викликів — щоб DNS round-robin реально працював.
- [ ] task-service → collab-service: перед створенням/редагуванням задачі в чужому списку —
      `GET /api/collab/lists/{id}/members/{user}`; `403` якщо не учасник, `503` якщо breaker відкритий.
- [ ] Traefik: healthcheck на бекендах, дашборд на `:8081`.
- [ ] `scripts/demo-scaling.sh`: `docker compose up -d --scale task-service=3`, потім
      `for i in (seq 20); curl -s -D- localhost/api/tasks/health | grep X-Instance; end`.
- [ ] `scripts/demo-breaker.sh`: `docker compose stop collab-service` → показати fail-fast 503.
- [ ] **Текст у протокол:** які кроки зроблені для discovery (Docker provider + лейбли для edge;
      embedded DNS 127.0.0.11 для internal), як працює WRR-балансування Traefik.

**DoD:** у логах видно, що запити розкидуються по трьох інстансах; breaker відкривається і закривається.

---

## Sprint 3 — ЛР2/C: асинхронна взаємодія

- [ ] `rabbitmq:3-management` у compose.
- [ ] `shared-infra::amqp`: підключення з reconnect, `declare_topology()` (exchange + черги + DLX + retry-черги),
      `publish<T>(Envelope<T>)`, `consume(queue, handler)` з ручним ack/nack.
- [ ] `contracts`: фіналізувати `TaskEventV1` / `CollabEventV1` + константи routing keys.
- [ ] task-service публікує `task.created`, `task.completed`, `task.due_date_changed` (поки що прямо з хендлера — outbox буде в Sprint 4).
- [ ] notification-service: консьюмер → пише `notification_delivery` + read-model `activity_feed`
      (це і є мінімальний CQRS для контрольного питання).
- [ ] Таблиця `inbox(event_id PK)` + ідемпотентна обробка в одній транзакції з бізнес-записом.
- [ ] `scripts/demo-async.sh`: створити задачу → показати повідомлення в RabbitMQ UI → показати запис у `/api/notify/feed`.

**DoD:** створення/зміна сутності кладе повідомлення в чергу, консьюмер його споживає; повторна доставка не дублює ефект.

---

## Sprint 4 — ЛР3: transactional outbox + SAGA

- [ ] Таблиця `outbox` + `OutboxWriter` (пише в тій же транзакції, що й агрегат).
- [ ] `OutboxRelay`: фоновий таск, `FOR UPDATE SKIP LOCKED LIMIT 100`, публікація, `published_at = now()`.
      Перевести **весь** паблішинг із Sprint 3 на outbox.
- [ ] Ендпоінт саги: `POST /api/tasks/tasks/{id}/assign` → `state=Pending` + outbox `task.assignment.requested` → `202`.
- [ ] collab-service: консьюмер `collab.assignment-requests` → створює `Assignment`,
      публікує `assignment.confirmed`. **Керована помилка:** `COLLAB_FAIL_ASSIGNMENT=true` → `nack(requeue=false)`.
- [ ] Retry-черга `x-message-ttl=5000` + DLX; після 3 спроб → `.dlq`.
- [ ] task-service: консьюмер результатів (`assignment.confirmed/rejected`) + **консьюмер DLQ** → компенсація.
- [ ] `AssignmentTimeoutSweeper`: раз на 10 s шукає `Pending` старші за 30 s → компенсація, `state=TimedOut`.
- [ ] Метрики `saga_compensations_total{reason="dlq"|"timeout"}`, `outbox_lag_seconds`.
- [ ] `scripts/demo-saga.sh`: happy path; шлях через DLQ; шлях через таймаут (глушимо collab-service).

**DoD:** три сценарії відтворюються скриптом; після компенсації `assignee` знову `NULL`, БД консистентна.

---

## Sprint 5 — ЛР4: **зарезервовано**

Методички немає. За натяками в ЛР6 — шардування + реплікація (coordinator/shards, replication lag).

- [ ] Отримати методичку, уточнити обсяг.
- [ ] Заготовка: `TaskRepository` як трейт, ключ партиціонування `list_id`,
      `ShardRouter{ shard = hash(list_id) % N }` поверх трейта. Домен і use-cases не змінюються.
- [ ] Ймовірно: streaming replication Postgres (primary + replica), читання з репліки,
      метрика `replication_lag_seconds` (потрібна для дашборда ЛР6).

---

## Sprint 6 — ЛР5: безпека

- [ ] Keycloak у compose (realm `taskflow` імпортується з JSON — щоб не клікати руками щоразу).
- [ ] Зовнішній IdP у realm (GitHub або Google — «Login with …»). Скріншот у протокол.
- [ ] Auth Code Grant: зареєструвати public client + PKCE; показати повний flow через
      браузер/`curl` до `/protocol/openid-connect/token`.
- [ ] `shared-infra::auth`: `jsonwebtoken`, JWKS з кешем + refresh по `kid`, перевірка
      `iss`/`aud`/`exp`; axum-екстрактори `Claims` і `RequireScope("tasks:write")`.
- [ ] Client scopes у Keycloak: `tasks:read/write`, `collab:read/write`, `notify:read`.
      Показати, що токен зі `scope=tasks:read` дає `403` на `POST /api/tasks/tasks`.
- [ ] `CorsLayer` в axum: `allow_origin(https://cad.kpi.ua)`, `allow_credentials`,
      потрібні методи й хедери; перевірити, що Traefik **не** перетирає `Access-Control-*`
      (жодного `headers`-middleware на цих хедерах, `passHostHeader=true`).
- [ ] Traefik `rateLimit` middleware, продемонструвати `429`.

**DoD:** без токена — `401`; з чужим scope — `403`; preflight з `Origin: https://cad.kpi.ua` повертає правильні заголовки **через gateway**.

---

## Sprint 7 — ЛР6: спостережуваність + AIOps

- [ ] `tracing-opentelemetry` + `opentelemetry-otlp` → OTel Collector → Jaeger.
      `traceparent` через HTTP-хедери **і через `Envelope.traceparent`** — трейс має
      переживати перехід через RabbitMQ.
- [ ] JSON-логи з `trace_id`/`span_id`/`service`/`instance`.
- [ ] `/metrics` на кожному сервісі; Prometheus scrape через Docker SD.
      Histogram-и для p50/p95/p99, `http_requests_total`, error rate; бізнес-метрики
      (`tasks_created_total`, `saga_compensations_total`, `dlq_depth`, `outbox_lag_seconds`).
- [ ] Grafana dashboard (provisioned JSON у репо): health, latency-квантилі, error rate,
      глибина черг, лаг реплікації/outbox.
- [ ] Alertmanager: `InstanceDown`, `HighLatencyP99`, `DlqNotEmpty`, `ReplicationLagHigh`.
- [ ] n8n: webhook-receiver від Alertmanager → створення інциденту (Slack/Jira) → опційно автоперезапуск контейнера.
- [ ] Демо деградації: `scripts/demo-incident.sh` — навантаження + штучна затримка →
      алерт спрацював → n8n створив тікет. Скріншоти трасування End-to-End у Jaeger.

**DoD:** один `trace_id` видно наскрізь у Jaeger через Traefik → task-service → RabbitMQ → notification-service.

---

## Наскрізні задачі (робити потроху щоспринт)

- [ ] Unit-тести доменних інваріантів (чистий `domain/`, без I/O) — дешево і швидко.
- [ ] Інтеграційні тести на `testcontainers` (Postgres + RabbitMQ) для репозиторіїв і саги.
- [ ] `justfile` / `Makefile`: `just up`, `just demo-saga`, `just logs task-service`.
- [ ] `docs/PROTOCOLS/ЛР{N}.md` — писати по ходу, а не в останню ніч.
- [ ] `.env.example` з усіма змінними.

---

## Ризики

| Ризик | Мітигація |
|---|---|
| ЛР4 невідома, може вимагати перебудови шару даних | `TaskRepository` як трейт із самого початку (Sprint 1) |
| Час збірки Rust у Docker | `cargo-chef` + окремий layer для залежностей — з першого Dockerfile |
| `reqwest` connection pool ламає демо DNS-балансування | `pool_max_idle_per_host(0)` на internal-клієнті |
| Traefik OSS не вміє JWT/OIDC | валідація JWT у сервісах (`shared-infra::auth`) — так і треба за ЛР5 |
| Трейс рветься на RabbitMQ | `traceparent` уже є в `Envelope` — не забути реально заповнювати |
