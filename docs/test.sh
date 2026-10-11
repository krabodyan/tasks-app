#!/usr/bin/env bash
# E2E-тесты task-service + collab-service с авторизацией через Keycloak.
# Нужны: curl, jq. Два юзера в realm'е (по умолчанию alice/alice и bob/bob).
#
# Переопределяется через env:
#   KC_URL, KC_REALM, KC_CLIENT, USER_A, PASS_A, USER_B, PASS_B, TASK_URL, COLLAB_URL

# set -euxo pipefail
set -uo pipefail

KC_URL="${KC_URL:-http://auth.taskflow.local}"
KC_REALM="${KC_REALM:-taskflow}"
KC_CLIENT="${KC_CLIENT:-taskflow}"

USER_A="${USER_A:-alice}"
PASS_A="${PASS_A:-alice}"
USER_B="${USER_B:-bob}"
PASS_B="${PASS_B:-bob}"

TASK_URL="${TASK_URL:-http://taskflow.local}/api/tasks"
COLLAB_URL="${COLLAB_URL:-http://taskflow.local}/api/collab"

PASS=0
FAIL=0
BODY=""
STATUS=""

GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[0;33m'
GRAY='\033[0;90m'
NC='\033[0m'

for bin in curl jq; do
	command -v "$bin" > /dev/null 2>&1 || {
		echo "нужен $bin"
		exit 1
	}
done

# --- helpers --------------------------------------------------------------

uuid() {
	if command -v uuidgen > /dev/null 2>&1; then
		uuidgen | tr 'A-Z' 'a-z'
	else
		cat /proc/sys/kernel/random/uuid
	fi
}

section() {
	echo
	echo -e "${YELLOW}== $1 ==${NC}"
}

die() {
	echo -e "${RED}$1${NC}"
	[[ -n "$BODY" ]] && echo -e "${GRAY}body: $BODY${NC}"
	exit 1
}

# get_token USER PASS -> печатает access_token
get_token() {
	local resp token
	resp="$(curl -s -X POST "$KC_URL/realms/$KC_REALM/protocol/openid-connect/token" \
		-d grant_type=password -d client_id="$KC_CLIENT" \
		-d username="$1" -d password="$2")"
	token="$(echo "$resp" | jq -r '.access_token // empty' 2> /dev/null)"
	[[ -n "$token" ]] || {
		BODY="$resp"
		die "не удалось получить токен для $1"
	}
	echo "$token"
}

# jwt_sub TOKEN -> печатает sub
jwt_sub() {
	local p
	p="$(echo "$1" | cut -d. -f2 | tr '_-' '/+')"
	case $((${#p} % 4)) in
		2) p="$p==" ;;
		3) p="$p=" ;;
	esac
	echo "$p" | base64 -d 2> /dev/null | jq -r .sub
}

# request TOKEN METHOD URL [JSON_BODY]  ->  $STATUS, $BODY
# TOKEN пустой = запрос без Authorization
request() {
	local token="$1" method="$2" url="$3" data="${4:-}"
	local tmp
	tmp="$(mktemp)"

	local args=(-s -o "$tmp" -w '%{http_code}' -X "$method")
	[[ -n "$token" ]] && args+=(-H "Authorization: Bearer $token")
	[[ -n "$data" ]] && args+=(-H 'Content-Type: application/json' -d "$data")

	STATUS="$(curl "${args[@]}" "$url")"
	BODY="$(cat "$tmp")"
	rm -f "$tmp"
}

as_a() { request "$TOKEN_A" "$@"; }
as_b() { request "$TOKEN_B" "$@"; }

pass() {
	echo -e "${GREEN}PASS${NC} $1"
	PASS=$((PASS + 1))
}

fail() {
	echo -e "${RED}FAIL${NC} $1 ${GRAY}$2${NC}"
	[[ -n "$BODY" ]] && echo -e "${GRAY}     body: $(echo "$BODY" | jq -c . 2> /dev/null || echo "$BODY")${NC}"
	FAIL=$((FAIL + 1))
	exit 1
}

# expect_status NAME REGEX
expect_status() {
	if [[ "$STATUS" =~ ^($2)$ ]]; then
		pass "$1 ${GRAY}[$STATUS]${NC}"
	else
		fail "$1" "[got $STATUS, expected $2]"
	fi
}

# expect_json NAME JQ_FILTER [jq args...]  (фильтр должен вернуть true)
expect_json() {
	local name="$1" filter="$2"
	shift 2
	if echo "$BODY" | jq -e "$@" "$filter" > /dev/null 2>&1; then
		pass "$name"
	else
		fail "$name" "[jq: $filter]"
	fi
}

json_id() {
	echo "$BODY" | jq -r '.id // empty' 2> /dev/null
}

# --- токены ---------------------------------------------------------------

section "Keycloak"

TOKEN_A="$(get_token "$USER_A" "$PASS_A")" || exit 1
TOKEN_B="$(get_token "$USER_B" "$PASS_B")" || exit 1

ID_A="$(jwt_sub "$TOKEN_A")"
ID_B="$(jwt_sub "$TOKEN_B")"

[[ -n "$ID_A" && "$ID_A" != "null" ]] || die "в токене $USER_A нет sub"
[[ -n "$ID_B" && "$ID_B" != "null" ]] || die "в токене $USER_B нет sub"

echo -e "${GRAY}$USER_A = $ID_A${NC}"
echo -e "${GRAY}$USER_B = $ID_B${NC}"
echo -e "${GRAY}TASK_URL=$TASK_URL COLLAB_URL=$COLLAB_URL${NC}"

# --- авторизация ----------------------------------------------------------

section "Авторизация"

request "" POST "$TASK_URL/lists" '{"name":"x"}'
expect_status "task: без токена -> 401" "401"

request "garbage" POST "$TASK_URL/lists" '{"name":"x"}'
expect_status "task: мусорный токен -> 401" "401"

request "" GET "$COLLAB_URL/invites"
expect_status "collab: без токена -> 401" "401"

request "" GET "$TASK_URL/health"
expect_status "task: /health без токена" "200"

# --- списки ---------------------------------------------------------------

section "Списки"

as_a POST "$TASK_URL/lists" '{"name":"Alice list"}'
expect_status "$USER_A создаёт список" "201"
LIST_ID="$(json_id)"
[[ -n "$LIST_ID" ]] || die "POST /lists не вернул id"

as_a GET "$TASK_URL/lists/$LIST_ID"
expect_status "$USER_A видит свой список" "200"
expect_json "owner взят из токена" '.owner_id == $id and .name == "Alice list"' --arg id "$ID_A"

as_b GET "$TASK_URL/lists/$LIST_ID"
expect_status "$USER_B не видит чужой список -> 403" "403"

as_a GET "$TASK_URL/lists/$(uuid)"
expect_status "несуществующий список -> 404" "404"

# --- таски ----------------------------------------------------------------

section "Таски"

as_a POST "$TASK_URL/tasks" "$(jq -nc --arg l "$LIST_ID" '{
	list_id: $l, title: "First", description: "hello", due_date: "2026-12-31T12:00:00Z"
}')"
expect_status "$USER_A создаёт таску" "201"
TASK_ID="$(json_id)"
[[ -n "$TASK_ID" ]] || die "POST /tasks не вернул id"

as_a GET "$TASK_URL/tasks/$TASK_ID"
expect_status "$USER_A видит таску" "200"
expect_json "новая таска: todo, без исполнителя" \
	'.status == "todo" and .assignee == null and .assignment_state == "none"'

as_a PATCH "$TASK_URL/tasks/$TASK_ID" '{"title":"Renamed"}'
expect_status "PATCH title" "200"
as_a GET "$TASK_URL/tasks/$TASK_ID"
expect_json "title изменился, description на месте" '.title == "Renamed" and .description == "hello"'

as_a PATCH "$TASK_URL/tasks/$TASK_ID" '{"description":null}'
expect_status "PATCH description: null" "200"
as_a GET "$TASK_URL/tasks/$TASK_ID"
expect_json "description очищен, due_date на месте" '.description == null and .due_date != null'

as_a POST "$TASK_URL/tasks" "$(jq -nc --arg l "$(uuid)" '{list_id: $l, title: "orphan"}')"
expect_status "таска в несуществующий список -> 404" "404"

as_a GET "$TASK_URL/tasks/$(uuid)"
expect_status "несуществующая таска -> 404" "404"

as_b GET "$TASK_URL/tasks/$TASK_ID"
expect_status "$USER_B не видит таску -> 403" "403"

as_b PATCH "$TASK_URL/tasks/$TASK_ID" '{"title":"hacked"}'
expect_status "$USER_B не может менять таску -> 403" "403"

as_b POST "$TASK_URL/tasks" "$(jq -nc --arg l "$LIST_ID" '{list_id: $l, title: "intruder"}')"
expect_status "$USER_B не может создать таску в чужом списке -> 403" "403"

as_b GET "$TASK_URL/lists/$LIST_ID/tasks"
expect_status "$USER_B не видит таски чужого списка -> 403" "403"

# --- internal (в dev доступны напрямую) -----------------------------------

section "Internal API"

request "" GET "$COLLAB_URL/internal/members/$LIST_ID/$ID_B"
expect_status "internal недоступен снаружи" "403|404|418"

# request "" GET "$TASK_URL/internal/lists/$LIST_ID/owner"
# expect_status "task: owner списка" "200"
# expect_json "owner = $USER_A" '.owner == $id' --arg id "$ID_A"

# request "" GET "$TASK_URL/internal/lists/$(uuid)/owner"
# expect_status "task: owner несуществующего списка -> 404" "404"

# request "" GET "$COLLAB_URL/internal/members/$LIST_ID/$ID_B"
# expect_status "collab: $USER_B ещё не участник -> 404" "404"

# --- приглашения ----------------------------------------------------------

section "Приглашения"

as_b POST "$COLLAB_URL/invites" "$(jq -nc --arg l "$LIST_ID" --arg u "$ID_B" '{list_id: $l, user_id: $u}')"
expect_status "$USER_B не владелец, не может приглашать -> 403" "403"

as_a POST "$COLLAB_URL/invites" "$(jq -nc --arg l "$(uuid)" --arg u "$ID_B" '{list_id: $l, user_id: $u}')"
expect_status "приглашение в несуществующий список -> 403" "403"

as_a POST "$COLLAB_URL/invites" "$(jq -nc --arg l "$LIST_ID" --arg u "$ID_B" '{list_id: $l, user_id: $u}')"
expect_status "$USER_A приглашает $USER_B" "201"
INVITE_ID="$(json_id)"
[[ -n "$INVITE_ID" ]] || die "POST /invites не вернул id"

as_a POST "$COLLAB_URL/invites" "$(jq -nc --arg l "$LIST_ID" --arg u "$ID_B" '{list_id: $l, user_id: $u}')"
expect_status "повторное приглашение -> 409" "409"

as_b GET "$COLLAB_URL/invites"
expect_status "$USER_B смотрит свои приглашения" "200"
expect_json "приглашение есть в списке $USER_B" 'any(.id == $id and .status == "pending")' --arg id "$INVITE_ID"

as_a GET "$COLLAB_URL/invites"
expect_json "у $USER_A этого приглашения нет" 'all(.id != $id)' --arg id "$INVITE_ID"

as_a POST "$COLLAB_URL/invites/$INVITE_ID/accept"
expect_status "$USER_A не может принять чужое приглашение -> 404" "404"

as_b POST "$COLLAB_URL/invites/$INVITE_ID/accept"
expect_status "$USER_B принимает приглашение" "200"
expect_json "membership с ролью member" \
	'.list_id == $l and .user_id == $u and .role == "member"' \
	--arg l "$LIST_ID" --arg u "$ID_B"

as_b POST "$COLLAB_URL/invites/$INVITE_ID/accept"
expect_status "повторное принятие -> 404" "404"

# request "" GET "$COLLAB_URL/internal/members/$LIST_ID/$ID_B"
# expect_status "collab: $USER_B теперь участник" "200"

as_a GET "$COLLAB_URL/members?list_id=$LIST_ID"
expect_status "$USER_A смотрит участников" "200"
expect_json "$USER_B в участниках" 'any(.user_id == $u)' --arg u "$ID_B"

# --- доступ участника (task -> collab) ------------------------------------

section "Доступ участника"

as_b GET "$TASK_URL/lists/$LIST_ID"
expect_status "$USER_B теперь видит список" "200"

as_b GET "$TASK_URL/lists/$LIST_ID/tasks"
expect_status "$USER_B видит таски списка" "200"
expect_json "в списке одна таска" 'length == 1'

as_b GET "$TASK_URL/tasks/$TASK_ID"
expect_status "$USER_B видит таску" "200"

as_b POST "$TASK_URL/tasks" "$(jq -nc --arg l "$LIST_ID" '{list_id: $l, title: "From bob"}')"
expect_status "$USER_B создаёт таску в общем списке" "201"

as_a GET "$TASK_URL/lists/$LIST_ID/tasks"
expect_json "$USER_A видит таску от $USER_B" 'length == 2 and any(.title == "From bob")'

# --- отказ от приглашения -------------------------------------------------

section "Отказ"

as_a POST "$TASK_URL/lists" '{"name":"Second list"}'
expect_status "$USER_A создаёт второй список" "201"
LIST2_ID="$(json_id)"

as_a POST "$COLLAB_URL/invites" "$(jq -nc --arg l "$LIST2_ID" --arg u "$ID_B" '{list_id: $l, user_id: $u}')"
expect_status "$USER_A приглашает $USER_B во второй список" "201"
INVITE2_ID="$(json_id)"

as_b POST "$COLLAB_URL/invites/$INVITE2_ID/decline"
expect_status "$USER_B отклоняет" "204"

as_b POST "$COLLAB_URL/invites/$INVITE2_ID/decline"
expect_status "повторный отказ -> 404" "404"

as_b GET "$TASK_URL/lists/$LIST2_ID"
expect_status "$USER_B не получил доступ ко второму списку -> 403" "403"

as_a POST "$COLLAB_URL/invites" "$(jq -nc --arg l "$LIST2_ID" --arg u "$ID_B" '{list_id: $l, user_id: $u}')"
expect_status "после отказа можно пригласить снова" "201"

# --- итог -----------------------------------------------------------------

echo
echo -e "passed: ${GREEN}$PASS${NC}, failed: ${RED}$FAIL${NC}"
[[ "$FAIL" -eq 0 ]]
