#!/usr/bin/env bash
# Installs the deploy timer on this machine, and the hourly maintenance sweep on the one machine
# with /data/slatepencil/maintenance. Safe to run again.
#
#   bash deploy/instabox/shared/install-timers.sh
#
# The old keep-alive timer is stopped: the front door wakes the machine it needs, and a machine that
# is left alone pauses itself after 30 idle minutes, which is what keeps its runtime under the
# free plan's limit.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT=/data/slatepencil

install -d -m 755 "$ROOT"
install -m 755 "$HERE/launch.sh" "$ROOT/launch.sh"
install -m 755 "$HERE/maintenance.sh" "$ROOT/maintenance.sh"

install_unit() { # file
  sed -e "s#@USER@#$USER#g" -e "s#@ROOT@#$ROOT#g" "$1" \
    | sudo tee "/etc/systemd/system/$(basename "$1")" >/dev/null
}

remove_unit() { # file
  sudo systemctl disable --now "$(basename "$1")" >>/dev/null 2>&1 || true
  sudo rm -f "/etc/systemd/system/$(basename "$1")"
}

install_unit "$HERE/slate-deploy.service"
install_unit "$HERE/slate-deploy.timer"

if [ -f "$ROOT/maintenance" ]; then
  install_unit "$HERE/slate-maintenance.service"
  install_unit "$HERE/slate-maintenance.timer"
  SWEEP="the hourly maintenance sweep"
else
  remove_unit "$HERE/slate-maintenance.timer"
  remove_unit "$HERE/slate-maintenance.service"
  SWEEP="no maintenance sweep on this machine"
fi

for unit in slate-keepalive.timer slate-keepalive.service slate-health.service; do
  sudo systemctl disable --now "$unit" >>/dev/null 2>&1 || true
done

sudo systemctl daemon-reload
sudo systemctl enable --now slate-deploy.timer >/dev/null
if [ -f "$ROOT/maintenance" ]; then
  sudo systemctl enable --now slate-maintenance.timer >/dev/null
fi
echo "installed: slate-deploy.timer; stopped the old keep-alive units; $SWEEP"
