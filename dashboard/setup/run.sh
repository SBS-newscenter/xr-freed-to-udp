#!/usr/bin/env bash
# dashboard/setup/run.sh
# Starts the dashboard of the release this script stands in: the program at
# the top of the package, as scripts/package.sh packed it. The one entry point
# for the unit server-manager writes (server.toml) and for a hand start.
# Arguments are passed on to the program (--port, --root).
# Exit 1 where there is no program, as in the repository's tree.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)" # -> the package's top folder
bin="$root/xrfd-dashboard"
if [[ ! -x "$bin" ]]; then
  echo "run.sh: no program at $bin: this is no unpacked release; the repository's tree is started with cargo run (dashboard/README.md)" >&2
  exit 1
fi
# server.toml, data/, log/ and the built page are found from the top folder.
cd "$root"
# exec: the program replaces this shell, so systemd's SIGTERM reaches it itself.
exec "$bin" "$@"
