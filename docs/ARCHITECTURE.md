# TaskFlow — архітектура

Хмарна інформаційна система для обліку списку необхідних справ (ToDo), варіант 12.
Стек: Rust (axum + tokio + sqlx + lapin), PostgreSQL, RabbitMQ, Traefik, Keycloak,
OpenTelemetry + Prometheus + Grafana + Jaeger. Бекенд без фронтенду.

---

## 1. Bounded contexts (ЛР1)

Три власні мікросервіси — по одному на контекст. Identity ми **не пишемо**, а беремо
готовий (Keycloak): це generic subdomain, будувати свій OAuth-сервер — антипатерн.

| Контекст | Тип | Сервіс | БД |
|---|---|---|---|
| Task Management — планування справ | **Core** | `task-service` | `tasks` |
| Collaboration — спільний доступ і призначення | Supporting | `collab-service` | `collab` |
| Notification & Reminders — нагадування, сповіщення, стрічка | Generic | `notification-service` | `notify` |
| Identity & Access | Generic (buy) | Keycloak | власна |

### Task Management (детально, для п.4 ЛР1)

- **Aggregates:** `TaskList` (root), `Task` (root; посилається на `list_id` за ID, не за обʼєктом)
- **Entities:** `Task`, `TaskList`, `Subtask`
- **Value objects:** `Title`, `Description`, `DueDate`, `Priority{Low|Normal|High}`,
  `TaskStatus{Todo|InProgress|Done}`, `Tag`, `RecurrenceRule`, `AssignmentState{None|Pending|Confirmed|Rejected}`
- **Commands:** CreateList, CreateTask, EditTask, CompleteTask, ReopenTask, SetDueDate, AssignTask
- **Domain events:** `TaskCreated`, `TaskUpdated`, `TaskCompleted`, `TaskReopened`,
  `TaskDueDateChanged`, `TaskAssignmentRequested`, `TaskAssignmentReverted`
- **Інваріанти:** не можна завершити вже завершену задачу; `due_date` не в минулому при створенні;
  задача належить рівно одному списку; призначення можливе лише на учасника списку (перевіряється синхронно).

### Collaboration (детально, для п.4 ЛР1)

- **Aggregates:** `ListMembership` (root), `Assignment` (root), `Invitation` (root)
- **Entities:** `Member`, `Invitation`, `Assignment`
- **Value objects:** `Role{Owner|Editor|Viewer}`, `InviteToken`, `Email`, `InviteStatus`
- **Commands:** ShareList, AcceptInvite, RevokeAccess, ConfirmAssignment, RejectAssignment
- **Domain events:** `ListShared`, `AccessRevoked`, `AssignmentConfirmed`, `AssignmentRejected`
- **Інваріанти:** у списку рівно один Owner; не можна відкликати доступ в Owner-а;
  один активний Assignment на задачу.

### Notification & Reminders

- **Aggregates:** `ReminderSchedule`, `NotificationDelivery`
- **Value objects:** `Channel{Email|Webhook|Push}`, `DeliveryStatus`, `LeadTime`, `QuietHours`
- Тільки **downstream**: слухає події, нічого синхронно не викликає. Тримає read-model
  `activity_feed` — це наш мінімальний CQRS (write-модель у task/collab, read-модель тут).

### Ubiquitous language (глосарій)

Task, List, Owner, Editor, Viewer, Assignee, Due date, Complete, Reopen, Share,
Invitation, Assignment, Reminder, Delivery, Feed. Ці ж слова — в коді, API і подіях.

### Context map

```mermaid
flowchart LR
  subgraph Core
    TM[Task Management<br/>task-service]
  end
  subgraph Supporting
    CO[Collaboration<br/>collab-service]
  end
  subgraph Generic
    NO[Notification & Reminders<br/>notification-service]
    ID[(Keycloak<br/>Identity)]
  end

  TM -- "Customer/Supplier<br/>sync HTTP: can user X write to list Y?" --> CO
  TM -- "Published Language<br/>async: task.*" --> NO
  CO -- "Published Language<br/>async: collab.*" --> NO
  CO -- "async: assignment.confirmed/rejected" --> TM
  ID -. "Conformist (OIDC/JWT)" .-> TM
  ID -. .-> CO
  ID -. .-> NO
```

Published language живе в крейті `contracts` (версіоновані `*_V1` події). Кожен сервіс
мапить їх у свою внутрішню модель — це ACL (anti-corruption layer) на рівні `infra`.

---

## 2. Компонентна схема (ЛР2 п.1, п.3)

```mermaid
flowchart TB
  C[Client / curl / Postman] --> TR

  subgraph edge[Edge]
    TR[Traefik<br/>router + LB + discovery + CORS + rate limit]
  end

  TR -->|/api/tasks/**| TS1[task-service #1]
  TR -->|/api/tasks/**| TS2[task-service #2]
  TR -->|/api/tasks/**| TS3[task-service #3]
  TR -->|/api/collab/**| CS[collab-service]
  TR -->|/api/notify/**| NS[notification-service]

  TS1 -->|sync HTTP| CS

  TS1 --> PG[(PostgreSQL<br/>tasks / collab / notify)]
  CS --> PG
  NS --> PG

  TS1 -->|outbox relay| MQ{{RabbitMQ<br/>topic exchange + DLX}}
  CS --> MQ
  MQ --> NS
  MQ --> CS
  MQ --> TS1

  KC[(Keycloak)] -. JWKS .-> TS1
  TS1 & CS & NS -.-> OT[OTel Collector] --> JG[Jaeger]
  PR[Prometheus] -.scrape.-> TS1
  PR --> GR[Grafana] --> AM[Alertmanager] --> N8[n8n]
```

### Маршрутизація

Кожен сервіс має власний непересічний префікс — жодних неоднозначностей у правилах Traefik:

| Префікс | Сервіс |
|---|---|
| `/api/tasks/**` | task-service (списки + задачі) |
| `/api/collab/**` | collab-service (учасники, запрошення, призначення) |
| `/api/notify/**` | notification-service (нагадування, доставки, feed) |

### Service discovery — два рівні (відповідь на ЛР2 п.2)

1. **Edge discovery.** Traefik працює через Docker provider: читає `/var/run/docker.sock`,
   бачить події старту/зупинки контейнерів і сам будує router + service з Docker-лейблів.
   Жодного статичного конфігу бекендів — піднімаєш репліку, вона зʼявляється в пулі за секунди.
   ```yaml
   labels:
     - traefik.enable=true
     - traefik.http.routers.tasks.rule=PathPrefix(`/api/tasks`)
     - traefik.http.services.tasks.loadbalancer.server.port=8080
   ```
2. **Internal discovery.** Сервіс-до-сервісу — через вбудований DNS Docker (`127.0.0.11`):
   `http://collab-service:8080`. При кількох репліках DNS віддає кілька A-записів →
   client-side round-robin.
   **Пастка:** `reqwest` тримає connection pool і залипне на одному IP. Для демо ЛР2
   ставимо `.pool_max_idle_per_host(0)` на internal-клієнті, щоб кожен запит ре-резолвився.

### Балансування та горизонтальне масштабування (ЛР2 п.4)

```bash
docker compose up -d --scale task-service=3
```
- у scaled-сервісів **не має бути** `ports:` з фіксованим хост-портом (конфлікт), назовні
  світить лише Traefik;
- Traefik балансує WRR між усіма здоровими інстансами;
- кожна відповідь несе заголовок `X-Instance: $HOSTNAME` — у циклі `curl` видно, як
  чергуються інстанси. Це і є ілюстрація для протоколу.

### Стійкість (контрольне питання про Circuit Breaker)

Синхронний виклик `task-service → collab-service` обгорнутий у: timeout (500 ms) →
retry (2 спроби, jitter) → circuit breaker (Closed/Open/HalfOpen, поріг 5 помилок,
cooldown 10 s). При відкритому breaker-і — fail-fast з `503`, без каскаду.

---

## 3. Асинхронна взаємодія (ЛР2 п.5–6)

**Брокер: RabbitMQ**, не Kafka/Redpanda. Чому — див. §7.

```
exchange: taskflow.events   (topic, durable)

routing keys           queue                        consumer
task.created           notify.task-events           notification-service
task.completed         notify.task-events           notification-service
task.assignment.requested  collab.assignment-requests  collab-service
assignment.confirmed   tasks.assignment-results     task-service
assignment.rejected    tasks.assignment-results     task-service
collab.list.shared     notify.collab-events         notification-service

DLX: taskflow.dlx  →  <queue>.dlq   (для кожної черги)
retry: <queue>.retry  (x-message-ttl=5000, x-dead-letter-exchange=taskflow.events)
```

**Ідемпотентність споживача:** таблиця `inbox(event_id PK, handled_at)`. Обробка події
і вставка в `inbox` — в одній транзакції; дубль ловиться на unique violation і тихо
ack-ається. Це дає at-least-once доставку з ефективно-одноразовим ефектом.

---

## 4. Transactional Outbox + SAGA (ЛР3)

### Outbox

```sql
create table outbox (
  id          bigserial primary key,
  aggregate_id uuid not null,
  routing_key text not null,
  payload     jsonb not null,
  traceparent text,
  created_at  timestamptz not null default now(),
  published_at timestamptz
);
create index on outbox (published_at) where published_at is null;
```

Бізнес-зміна і запис у `outbox` — **одна локальна транзакція Postgres**. Окремий
relay-таск у тому ж процесі опитує таблицю:

```sql
select * from outbox where published_at is null
order by id for update skip locked limit 100;
```

`FOR UPDATE SKIP LOCKED` — критичний момент: дозволяє кільком інстансам сервісу
крутити relay паралельно без дублів і без глобального локу.

### SAGA «Призначити задачу співвиконавцю» (хореографія)

```mermaid
sequenceDiagram
  actor U as Client
  participant T as task-service
  participant Q as RabbitMQ
  participant C as collab-service

  U->>T: POST /api/tasks/tasks/{id}/assign {assignee_id}
  Note over T: TX: assignee=X, state=Pending<br/>+ INSERT outbox(task.assignment.requested)
  T-->>U: 202 Accepted
  T->>Q: task.assignment.requested (relay)
  Q->>C: deliver

  alt успіх
    Note over C: TX: INSERT assignment<br/>+ outbox(assignment.confirmed)
    C->>Q: assignment.confirmed
    Q->>T: deliver
    Note over T: TX: state=Confirmed
  else помилка запису в консьюмері
    Note over C: throw → basic_nack(requeue=false)
    C->>Q: → retry queue (TTL 5s) → 3 спроби → DLQ
    Q->>T: повідомлення з DLQ
    Note over T: КОМПЕНСАЦІЯ<br/>TX: assignee=NULL, state=Rejected<br/>+ outbox(task.assignment.reverted)
  else таймаут
    Note over T: sweeper кожні 10s:<br/>state=Pending AND age > 30s<br/>→ та сама компенсація, state=TimedOut
  end
```

Дві незалежні гілки відкату — **по DLQ** і **по таймауту** — саме те, що вимагає ЛР3.
Помилка в консьюмері вмикається змінною `COLLAB_FAIL_ASSIGNMENT=true` (або магічним
`assignee_id`), щоб демо було відтворюваним.

---

## 5. Безпека (ЛР5)

| Вимога | Де реалізовано |
|---|---|
| OAuth2 Authorization Code Grant | Keycloak realm `taskflow`, public client |
| Зовнішній IdP | Identity provider у Keycloak (GitHub / Google / Atlassian) |
| Захист ендпоінтів JWT | `shared-infra::auth` — axum middleware, валідація RS256 по JWKS Keycloak-а з кешем |
| Окремі OAuth scopes | `tasks:read`, `tasks:write`, `collab:read`, `collab:write`, `notify:read` — client scopes у Keycloak, екстрактор `RequireScope("...")` в кожному сервісі |
| CORS для `cad.kpi.ua` | `tower_http::cors::CorsLayer` **у самому axum** (ЛР5 прямо вимагає «вбудованим функціоналом вашого фреймворку») |
| Gateway не перезаписує заголовки | Traefik без `headers`-middleware на `Access-Control-*`; `passHostHeader=true`; preflight `OPTIONS` доходить до сервісу |
| Rate limiting / throttling | Traefik middleware `rateLimit` (average/burst) |

**Про Traefik і авторизацію — важливо.** OSS-Traefik **не має** вбудованих JWT/OIDC
middleware (вони є лише в Traefik Hub/Enterprise). Тому:
- Traefik робить: маршрутизацію, discovery, LB, rate limit, TLS, health checks;
- перевірку JWT і scope робить **кожен сервіс сам** через спільний код у `shared-infra`.

Це не обхідний шлях, а те, що вимагає ЛР5: scopes мають бути **різні для ресурсів різних
сервісів**, а gateway не знає семантики ресурсів. Плюс це Zero Trust — сервіс не довіряє
викликачу лише тому, що той всередині мережі. Опційно можна додати `forwardAuth` на
Traefik як грубий перший фільтр, але це дублювання; для лаби не потрібно.

---

## 6. Спостережуваність (ЛР6)

- **Логи:** `tracing` + JSON-формат, у кожному рядку `trace_id`, `span_id`, `service`, `instance`.
- **Трасування:** `tracing-opentelemetry` + `opentelemetry-otlp` → OTel Collector → Jaeger.
  `traceparent` (W3C) пробрасується через HTTP-хедери **і через поле в `Envelope`** —
  тому трейс не рветься на межі RabbitMQ.
- **Метрики:** `metrics` + `metrics-exporter-prometheus`, `/metrics` на кожному інстансі.
  RED: `http_request_duration_seconds` (histogram → p50/p95/p99), `http_requests_total`,
  `http_requests_errors_total`. Бізнес: `tasks_created_total`, `saga_compensations_total`,
  `outbox_lag_seconds`, `dlq_depth`.
- **Дашборд Grafana:** health інстансів, latency-квантилі, error rate, глибина черг, лаг outbox.
- **Alerting:** Alertmanager — `InstanceDown`, `HighLatencyP99`, `DlqNotEmpty`, `OutboxLagHigh`.
- **n8n:** webhook від Alertmanager → створення інциденту (Slack/Jira) → опційно автоперезапуск.

---

## 7. Прийняті рішення (ADR-коротко)

**RabbitMQ замість Redpanda/Kafka.** ЛР2 рекомендує RabbitMQ або SQS; ЛР3 і її контрольні
питання сформульовані в термінах RabbitMQ/SQS — visibility timeout, DLQ, ack/nack. У Kafka
немає нативних DLQ і per-message ack — це довелося б писати руками. Додатково: Rust-клієнт
`lapin` — чистий Rust, а `rdkafka` тягне C-бібліотеку `librdkafka` і ускладнює Docker-збірку.
→ **прибрати `redpanda` з docker-compose.yml, додати `rabbitmq:management`.**

**Три сервіси, не пʼять.** `scheduler-service` прибираємо: таймери нагадувань — це
периодичний таск усередині `notification-service`, окремий сервіс тут не заробляє свій
оперативний коштів. Мінімум ЛР2 — три, і кожен із наших трьох має власну причину існувати.

**Database per service, один Postgres-контейнер.** Три логічні БД (`tasks`, `collab`, `notify`),
створюються init-скриптом у `/docker-entrypoint-initdb.d`. Ізоляція схем дотримана,
інфраструктура не роздувається. Жодних крос-сервісних JOIN-ів і FK.

**Kernel crate.** `kernel` тримає лише newtype-ID (`TaskId`, `ListId`, `UserId`) — це shared
kernel у термінах DDD, свідомо мінімальний. Бізнес-логіка туди не потрапляє ніколи.

**Хореографія, не оркестрація.** Три сервіси, одна сага з двох кроків — окремий
оркестратор був би зайвим компонентом. У висновках ЛР2 це якраз і треба обґрунтувати.

---

## 8. Структура коду

```
tasks-app/
  kernel/          # newtype ID (shared kernel)
  contracts/       # published language: Envelope<T>, *_V1 події, routing keys
  shared-infra/    # telemetry, signal, config, auth(JWT/JWKS), amqp, outbox,
                   # inbox, http client + circuit breaker, metrics
  task-service/
    src/
      main.rs      # bootstrap
      config.rs
      api/         # axum routers, handlers, DTO (+ mapping DTO <-> domain)
      domain/      # entities, VO, інваріанти — чистий Rust, без I/O
      app/         # use-cases, saga handlers, компенсації
      infra/       # pg repos, outbox writer, amqp publisher/consumer, collab client
    migrations/
  collab-service/  # та сама структура
  notification-service/
  deploy/
    docker-compose.yml
    traefik/
    postgres/init/
    prometheus/  grafana/  otel/
```

`domain/` не знає ні про axum, ні про sqlx, ні про lapin — це дає тестованість
інваріантів без підняття інфраструктури.

---

## 9. ЛР4 — зарезервовано

Методички ЛР4 у `docs/` немає. З формулювань ЛР6 («metrics for **coordinator and shards**»,
«**replication lag**», «**shard distribution**») майже напевно йдеться про шардування і
реплікацію даних.

**Гачок закладений заздалегідь:** доступ до БД у `task-service` йде через трейт
`TaskRepository`, а ключ партиціонування — `list_id`. Додати шард-роутер (`shard = hash(list_id) % N`)
поверх трейта можна без зміни доменного і прикладного шарів.
