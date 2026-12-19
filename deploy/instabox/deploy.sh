#!/usr/bin/env bash
# Builds and starts the whole Slatepencil stack on this machine, if origin/main has a commit this
# machine has not deployed. Every machine runs the same stack and reaches Aiven directly.
#
#   deploy.sh [--force]
#
# Run by the systemd timer through launch.sh, or by hand. The images are tagged with the commit, so a
# failed health check puts the previous image back. On the first Docker deploy the old systemd
# services and the old Caddy container stay installed, stopped, as an emergency fallback. Secrets
# are read from /data/slatepencil/env and never printed.
set -euo pipefail

SRC=/data/workspace/slatepencil
ROOT=/data/slatepencil
STATE="$ROOT/deploy"
ENV_FILE="$ROOT/env"
COMPOSE="$SRC/deploy/instabox/compose.yaml"
OLD_WEB=/data/slatepencil-web/run
FORCE=false
[ "${1:-}" = "--force" ] && FORCE=true

mkdir -p "$STATE"
LOG="$STATE/deploy.log"
say() { printf '%s %s\n' "$(date -u +%FT%TZ)" "$*" | tee -a "$LOG"; }

command -v flock >/dev/null || { echo "deploy: flock is not installed" >&2; exit 1; }
exec 9>"$STATE/lock"
flock -n 9 || { echo "another deploy is running"; exit 0; }

[ -s "$ENV_FILE" ] || { echo "deploy: missing $ENV_FILE" >&2; exit 1; }
[ -f "$COMPOSE" ] || { echo "deploy: missing $COMPOSE" >&2; exit 1; }
cd "$SRC"
NEW="$(git rev-parse HEAD)"
LAST="$(cat "$STATE/deployed" 2>/dev/null || true)"
FAILED="$(cat "$STATE/failed" 2>/dev/null || true)"

if [ "$NEW" = "$LAST" ] && [ "$FORCE" = false ]; then exit 0; fi
if [ "$NEW" = "$FAILED" ] && [ "$FORCE" = false ]; then exit 0; fi

TAG="${NEW:0:12}"
PREV_TAG="$(cat "$STATE/tag" 2>/dev/null || true)"
STOPPED=""
say "deploying ${LAST:0:8} -> ${NEW:0:8} (image $TAG)"

fail() {
  say "FAILED (${NEW:0:8}): $1"
  echo "$NEW" >"$STATE/failed"
  # A migration pauses the hourly sweep; do not leave it paused because the deploy failed.
  if systemctl is-enabled --quiet slate-maintenance.timer 2>/dev/null; then
    sudo systemctl start slate-maintenance.timer >>"$LOG" 2>&1 || true
  fi
  exit 1
}

compose() { docker compose --env-file "$ENV_FILE" -f "$COMPOSE" "$@"; }

health() { # url
  for _ in $(seq 1 45); do
    curl -fsS -m 4 -o /dev/null "$1" 2>/dev/null && return 0
    sleep 2
  done
  return 1
}

stop_old_server() {
  local unit
  for unit in slate-auth slate-api slate-worker slate-maintenance; do
    if systemctl is-active --quiet "$unit"; then
      sudo systemctl stop "$unit" || fail "stopping $unit"
      STOPPED="$STOPPED $unit"
    fi
  done
  if [ -f "$OLD_WEB/compose.yaml" ]; then
    (cd "$OLD_WEB" && docker compose down) >>"$LOG" 2>&1 || true
  fi
  docker rm -f slate-caddy >>"$LOG" 2>&1 || true
}

start_old_server() {
  local unit
  for unit in $STOPPED; do
    sudo systemctl start "$unit" >>"$LOG" 2>&1 || say "could not restart $unit"
  done
  if [ -f "$OLD_WEB/compose.yaml" ]; then
    (cd "$OLD_WEB" && docker compose up -d) >>"$LOG" 2>&1 || say "could not restart the old web server"
  fi
}

rollback() {
  say "rolling back"
  if [ -n "$PREV_TAG" ]; then
    export SLATEPENCIL_TAG="$PREV_TAG"
    compose up -d --remove-orphans >>"$LOG" 2>&1 || true
    if health http://127.0.0.1:3000/ && health http://127.0.0.1:4100/ready; then
      say "the previous image is serving"
    else
      say "the previous image did not answer"
    fi
  else
    compose down --remove-orphans >>"$LOG" 2>&1 || true
    start_old_server
  fi
}

available_kb="$(df -Pk /data | awk 'NR==2 {print $4}')"
[ "${available_kb:-0}" -ge 5000000 ] || fail "less than 5 GB free on /data"

export SLATEPENCIL_TAG="$TAG"
say "building images"
compose build api auth web >>"$LOG" 2>&1 || fail "docker build (nothing was restarted)"

RUN_MIGRATIONS=false
if [ -z "$LAST" ] || ! git cat-file -e "$LAST^{commit}" 2>/dev/null; then
  RUN_MIGRATIONS=true
elif git diff --name-only "$LAST" "$NEW" -- apps/api/crates/persistence/migrations 2>/dev/null | grep -q .; then
  RUN_MIGRATIONS=true
fi
if [ "$RUN_MIGRATIONS" = true ]; then
  # A sweep holds two connections for a few seconds. Pause the timer so the migrator's two fit
  # under Aiven's limit; fail() starts it again.
  sudo systemctl stop slate-maintenance.timer slate-maintenance.service >>"$LOG" 2>&1 || true
  say "applying database migrations"
  for attempt in 1 2 3; do
    compose run --rm --no-deps migrate >>"$LOG" 2>&1 && break
    [ "$attempt" = 3 ] && fail "database migration (nothing was restarted)"
    say "the migration did not finish; trying again in 20 seconds"
    sleep 20
  done
fi

say "stopping the old server, if it is still running"
stop_old_server

say "starting the stack"
compose up -d --remove-orphans >>"$LOG" 2>&1 || { rollback; fail "docker compose up"; }

# The sweep is a one-off timer job now. Remove the long-running scheduler an older deploy may have
# left, and give its connections back before the health check.
docker rm -f slate-maintenance >>"$LOG" 2>&1 || true

if ! health http://127.0.0.1:4100/ready \
  || ! health http://127.0.0.1:4100/v1/meta/auth \
  || ! health http://127.0.0.1:3000/ \
  || ! health http://127.0.0.1:3001/; then
  rollback
  fail "health check"
fi

say "publishing the app and site ports"
publish() { # port name
  local out url
  out="$(instabox-port publish "$1" --name "$2" --json 2>>"$LOG")" || return 1
  url="$(printf '%s' "$out" | python3 -c 'import json,sys; print(json.load(sys.stdin)["url"])')" || return 1
  printf '%s' "$url"
}
APP_URL="$(publish 3000 "Slatepencil app")" || { rollback; fail "publishing port 3000"; }
SITE_URL="$(publish 3001 "Slatepencil site")" || { rollback; fail "publishing port 3001"; }
printf 'APP_URL=%s\nSITE_URL=%s\n' "$APP_URL" "$SITE_URL" >"$STATE/public"
say "app $APP_URL site $SITE_URL"

for unit in slate-auth slate-api slate-worker slate-maintenance; do
  if systemctl is-enabled --quiet "$unit" 2>/dev/null; then
    sudo systemctl disable "$unit" >>"$LOG" 2>&1 || true
  fi
done

echo "$NEW" >"$STATE/deployed"
echo "$TAG" >"$STATE/tag"
rm -f "$STATE/failed"

# Twenty gigabytes is not much room for a Rust and a web build. Keep the layers that make the next
# deploy quick, but not enough of them to crowd out the build.
docker builder prune -f --max-used-space 5GB >>"$LOG" 2>&1 || true

install -m 755 "$SRC/deploy/instabox/shared/launch.sh" "$ROOT/launch.sh.new"
mv -f "$ROOT/launch.sh.new" "$ROOT/launch.sh"
install -m 755 "$SRC/deploy/instabox/shared/maintenance.sh" "$ROOT/maintenance.sh.new"
mv -f "$ROOT/maintenance.sh.new" "$ROOT/maintenance.sh"

if systemctl is-enabled --quiet slate-maintenance.timer 2>/dev/null; then
  sudo systemctl start slate-maintenance.timer >>"$LOG" 2>&1 || say "could not start the maintenance timer"
fi
say "deployed ${NEW:0:8}"
