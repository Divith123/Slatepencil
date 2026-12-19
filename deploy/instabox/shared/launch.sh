#!/usr/bin/env bash
# The part of the deployment that stays outside the checkout. The timer runs this copy, not the
# deploy script itself, because the checkout moves when a new commit is deployed. This brings the
# checkout to the newest commit first, then runs the deploy script that came with it.
#
#   launch.sh [--force]
set -euo pipefail

BRANCH="${SLATE_BRANCH:-main}"
SRC=/data/workspace/slatepencil
REMOTE="git@github-slate:Divith123/Slatepencil.git"

[ -d "$SRC/.git" ] || git clone -q --branch "$BRANCH" "$REMOTE" "$SRC"
cd "$SRC"
git fetch -q origin "$BRANCH"
git checkout -q -f "$BRANCH"
git reset -q --hard "origin/$BRANCH"
exec bash "$SRC/deploy/instabox/deploy.sh" "$@"
