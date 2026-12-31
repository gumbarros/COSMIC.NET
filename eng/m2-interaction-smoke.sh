#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
: "${XDG_RUNTIME_DIR:?Run inside a COSMIC Wayland session}"
: "${WAYLAND_DISPLAY:?Run inside a COSMIC Wayland session}"
: "${DBUS_SESSION_BUS_ADDRESS:?A session D-Bus is required}"
dotnet build samples/TextInput --no-restore --disable-build-servers -m:1 -v:q
python3 tools/interaction_smoke.py "$@"
