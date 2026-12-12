#!/usr/bin/env bash
# Local PostgreSQL for development.
#
# Works with Apple's `container` CLI (default on macOS) or Docker:
#   CONTAINER_RUNTIME=docker deploy/local/dev-db.sh start
#
# Usage: dev-db.sh start | stop | status | psql | logs | reset
set -euo pipefail

RUNTIME="${CONTAINER_RUNTIME:-container}"
NAME="${DEV_DB_NAME:-portfolio-db}"
VOLUME="${DEV_DB_VOLUME:-portfolio-db-data}"
IMAGE="${DEV_DB_IMAGE:-docker.io/library/postgres:18-alpine}"
PORT="${DEV_DB_PORT:-5432}"
DB_USER="${DEV_DB_USER:-portfolio}"
DB_PASSWORD="${DEV_DB_PASSWORD:-portfolio}"
DB_NAME="${DEV_DB_DATABASE:-portfolio}"

if ! command -v "$RUNTIME" >/dev/null 2>&1; then
  echo "error: '$RUNTIME' not found. Install it or set CONTAINER_RUNTIME=docker." >&2
  exit 1
fi

is_running() {
  "$RUNTIME" inspect "$NAME" 2>/dev/null | grep -qiE '"(status|Status)" *: *"running"'
}

exists() {
  # Apple `container inspect` exits 0 and prints [] for unknown names.
  "$RUNTIME" inspect "$NAME" 2>/dev/null | grep -q "${NAME}\""
}

ensure_volume() {
  if ! "$RUNTIME" volume ls 2>/dev/null | grep -qw "$VOLUME"; then
    "$RUNTIME" volume create "$VOLUME" >/dev/null
  fi
}

wait_ready() {
  for _ in $(seq 1 60); do
    if "$RUNTIME" exec "$NAME" pg_isready -U "$DB_USER" -d "$DB_NAME" >/dev/null 2>&1; then
      echo "PostgreSQL is ready on 127.0.0.1:${PORT}"
      echo "DATABASE_URL=postgres://${DB_USER}:${DB_PASSWORD}@127.0.0.1:${PORT}/${DB_NAME}"
      return 0
    fi
    sleep 1
  done
  echo "error: PostgreSQL did not become ready in 60s; see: $0 logs" >&2
  return 1
}

case "${1:-}" in
  start)
    if is_running; then
      echo "$NAME is already running"
    else
      exists && "$RUNTIME" rm "$NAME" >/dev/null
      ensure_volume
      # Postgres 18 images keep data under /var/lib/postgresql/<major>/, so the
      # volume is mounted at the parent directory.
      "$RUNTIME" run -d --name "$NAME" \
        -p "127.0.0.1:${PORT}:5432" \
        -e POSTGRES_USER="$DB_USER" \
        -e POSTGRES_PASSWORD="$DB_PASSWORD" \
        -e POSTGRES_DB="$DB_NAME" \
        -v "${VOLUME}:/var/lib/postgresql" \
        "$IMAGE" >/dev/null
    fi
    wait_ready
    ;;
  stop)
    exists && "$RUNTIME" stop "$NAME" >/dev/null && "$RUNTIME" rm "$NAME" >/dev/null
    echo "stopped $NAME (data kept in volume $VOLUME)"
    ;;
  status)
    if is_running; then echo "running"; else echo "not running"; fi
    ;;
  psql)
    exec "$RUNTIME" exec -it "$NAME" psql -U "$DB_USER" -d "$DB_NAME"
    ;;
  logs)
    exec "$RUNTIME" logs "$NAME"
    ;;
  reset)
    exists && { "$RUNTIME" stop "$NAME" >/dev/null 2>&1 || true; "$RUNTIME" rm "$NAME" >/dev/null; }
    "$RUNTIME" volume rm "$VOLUME" >/dev/null 2>&1 || true
    echo "removed $NAME and volume $VOLUME; run '$0 start' for a fresh database"
    ;;
  *)
    echo "usage: $0 start | stop | status | psql | logs | reset" >&2
    exit 2
    ;;
esac
