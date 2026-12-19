#!/usr/bin/env bash
# Runs every maintenance task once, then exits. The hourly timer on the machine with
# /data/slatepencil/maintenance runs this copy, so a sweep never holds Aiven connections between
# runs. The image and env are the ones the last deploy left behind.
set -euo pipefail

ROOT=/data/slatepencil
SRC=/data/workspace/slatepencil
TAG="$(cat "$ROOT/deploy/tag")"

cd "$SRC"
exec env SLATEPENCIL_TAG="$TAG" docker compose --env-file "$ROOT/env" \
  -f deploy/instabox/compose.yaml run --rm --no-deps \
  -e SLATEPENCIL_MAINTENANCE_ONCE=true maintenance
