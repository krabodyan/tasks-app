#!/usr/bin/env bash

set -uo pipefail

BASE_URL="${BASE_URL:-http://localhost:${TASKFLOW_HTTP_PORT:-5001}}"

PASS=0
FAIL=0
BODY=""
STATUS=""

GREEN='\033[0;32m'
RED='\033[0;31m'
GRAY='\033[0;90m'
NC='\033[0m'

uuid() {
	cat /proc/sys/kernel/random/uuid
}

request() {
	local method="$1" path="$2" data="${3:-}"
	local tmp
	tmp="$(mktemp)"

	local args=(-s -o "$tmp" -w '%{http_code}' -X "$method")
	[[ -n "$data" ]] && args+=(-H 'Content-Type: application/json' -d "$data")

	STATUS="$(curl "${args[@]}" "$BASE_URL$path")"
	BODY="$(cat "$tmp")"
	rm -f "$tmp"
}

pass() {
	echo -e "${GREEN}PASS${NC} $1"
	PASS=$((PASS + 1))
}

fail() {
	echo -e "${RED}FAIL${NC} $1 ${GRAY}$2${NC}"
	[[ -n "$BODY" ]] && echo -e "${GRAY}     body: $(echo "$BODY" | jq -c . 2> /dev/null || echo "$BODY")${NC}"
	FAIL=$((FAIL + 1))
}

expect_status() {
	if [[ "$STATUS" =~ ^($2)$ ]]; then
		pass "$1 ${GRAY}[$STATUS]${NC}"
	else
		fail "$1" "[got $STATUS, expected $2]"
	fi
}

expect_json() {
	local name="$1" filter="$2"
	shift 2
	if echo "$BODY" | jq -e "$@" "$filter" > /dev/null 2>&1; then
		pass "$name"
	else
		fail "$name" "[jq: $filter]"
	fi
}

echo "BASE_URL=$BASE_URL"
echo

OWNER_ID="$(uuid)"

# --- списки ---------------------------------------------------------------

request POST /lists "$(jq -nc --arg owner "$OWNER_ID" '{owner: $owner, name: "Test list"}')"
expect_status "POST /lists создаёт список" "200|201"
expect_json "POST /lists возвращает id" '.id | type == "string"'

LIST_ID="$(echo "$BODY" | jq -r '.id // empty' 2> /dev/null)"
if [[ -z "$LIST_ID" ]]; then
	echo -e "${RED}нет id списка, дальше тестировать нечего${NC}"
	exit 1
fi

request GET "/lists/$LIST_ID"
expect_status "GET /lists/{id}" "200"
expect_json "GET /lists/{id} поля совпадают" \
	'.id == $id and .owner == $owner and .name == "Test list"' \
	--arg id "$LIST_ID" --arg owner "$OWNER_ID"

request GET "/lists/$(uuid)"
expect_status "GET /lists/{random} -> 404" "404"

request GET "/lists/not-a-uuid"
expect_status "GET /lists/{невалидный id} -> 400" "400"

# --- таски ----------------------------------------------------------------

request GET "/lists/$LIST_ID/tasks"
expect_status "GET /lists/{id}/tasks у нового списка" "200"
expect_json "новый список пустой" 'length == 0'

request POST /tasks/ "$(jq -nc --arg list "$LIST_ID" '{
	list_id: $list,
	title: "First task",
	description: "hello",
	due_date: "2026-12-31T12:00:00Z"
}')"
expect_status "POST /tasks/ создаёт таску" "200|201"

request POST /tasks/ "$(jq -nc --arg list "$LIST_ID" '{list_id: $list, title: "Second task"}')"
expect_status "POST /tasks/ без необязательных полей" "200|201"

request GET "/lists/$LIST_ID/tasks"
expect_status "GET /lists/{id}/tasks после создания" "200"
expect_json "в списке 2 таски" 'length == 2'
expect_json "все таски из этого списка" 'all(.list_id == $list)' --arg list "$LIST_ID"
expect_json "все таски в статусе todo" 'all(.status == "todo")'
expect_json "никто не назначен" 'all(.assignee == null and .assignment_state == "none")'
expect_json "поля первой таски сохранились" \
	'any(.title == "First task" and .description == "hello" and (.due_date | startswith("2026-12-31")))'
expect_json "необязательные поля = null" \
	'any(.title == "Second task" and .description == null and .due_date == null)'

# --- невалидные запросы ---------------------------------------------------

request POST /tasks/ '{"title":"no list id"}'
expect_status "POST /tasks/ без list_id -> 4xx" "4[0-9][0-9]"

request POST /tasks/ 'not json'
expect_status "POST /tasks/ с битым JSON -> 4xx" "4[0-9][0-9]"

request POST /lists '{"name":"no owner"}'
expect_status "POST /lists без owner -> 4xx" "4[0-9][0-9]"

request POST /tasks/ "$(jq -nc --arg list "$(uuid)" '{list_id: $list, title: "orphan"}')"
expect_status "POST /tasks/ с несуществующим list_id -> 404" "404"

echo
echo -e "passed: ${GREEN}$PASS${NC}, failed: ${RED}$FAIL${NC}"
[[ "$FAIL" -eq 0 ]]
