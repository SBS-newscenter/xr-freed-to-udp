#!/usr/bin/env bash
# dashboard/setup/firewall.sh
# Root's one step on a host: the inbound rules the dashboard needs, added once.
#
#   sudo bash dashboard/setup/firewall.sh
#
# It acts only where ufw is installed and active; elsewhere inbound is already
# open and it changes nothing. A second run adds nothing.
#   UDP 50999 = diag broadcast (device -> this host)
#   TCP 10000 = the page, from a browser on the LAN
# Exit 1 when it is not root's: ufw tells no other account whether it is
# active, and an active firewall would be taken for none.
set -euo pipefail

if [[ "$(id -u)" != 0 ]]; then
  echo "firewall.sh: run it as root: sudo bash dashboard/setup/firewall.sh" >&2
  exit 1
fi
if ! command -v ufw >/dev/null 2>&1; then
  echo "ufw not installed — skipping (inbound likely already open)."
  exit 0
fi
status="$(ufw status)"
if [[ "$status" != *"Status: active"* ]]; then
  echo "ufw inactive — skipping (inbound already open)."
  exit 0
fi
ufw allow 50999/udp comment 'XRFD diag'
ufw allow 10000/tcp comment 'XRFD dashboard'
echo "Firewall rules ensured (ufw)."
