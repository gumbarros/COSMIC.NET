#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
root=$PWD
manifest="$root/native/cosmic-dotnet-native/Cargo.toml"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/native/cosmic-dotnet-native/target"}
mkdir -p -- "$CARGO_TARGET_DIR"
CARGO_TARGET_DIR=$(cd -- "$CARGO_TARGET_DIR" && pwd)
build="$CARGO_TARGET_DIR/debug"
app="$root/samples/HelloWorld/bin/Debug/net11.0/HelloWorld.dll"

case "${1:---headless}" in
    --headless)
        python3 tools/generate_controls.py --check
        PYTHONDONTWRITEBYTECODE=1 python3 tools/test_control_inventory.py
        python3 tools/protocol_vectors.py --check
        bash eng/prepare-libcosmic.sh
        cargo build --manifest-path "$manifest" --locked --example native_window
        cargo test --manifest-path "$manifest" --locked
        dotnet build Cosmic.Net.slnx --disable-build-servers
        env -u LD_LIBRARY_PATH dotnet "$app" --check-abi
        socket_dir=$(mktemp -d)
        trap 'rmdir -- "$socket_dir"' EXIT
        env -u LD_LIBRARY_PATH -u WAYLAND_SOCKET WAYLAND_DISPLAY="$socket_dir/absent" dotnet "$app" --check-init-failure
        ;;
    --native)
        bash eng/prepare-libcosmic.sh
        cargo build --manifest-path "$manifest" --locked --example native_window
        exec "$build/examples/native_window"
        ;;
    --gui)
        dotnet build Cosmic.Net.slnx --disable-build-servers
        mkdir -p "$root/artifacts"
        logs=$(mktemp -d "$root/artifacts/m0.XXXXXXXX")
        printf 'Logs: %s\n' "$logs"
        for id in Hello Second; do
            args=()
            if [[ $id == Second ]]; then
                args=(--second)
            fi
            printf 'App %s: wait for the timer label, click Update label, then close the window.\n' "$id"
            if ! WAYLAND_DEBUG=client dotnet "$app" "${args[@]}" 2>"$logs/$id.wayland" | tee "$logs/$id.events"; then
                cat "$logs/$id.wayland" >&2
                exit 1
            fi
            grep -Fx 'READY' "$logs/$id.events"
            grep -Fx 'LABEL Atualizado pelo timer em C#' "$logs/$id.events"
            grep -E '^CLICK [1-9][0-9]*$' "$logs/$id.events"
            grep -Fx 'LABEL Atualizado pelo clique em C#' "$logs/$id.events"
            grep -Fx 'CLOSED' "$logs/$id.events"
            grep -F "set_app_id(\"org.example.CosmicNet$id\")" "$logs/$id.wayland"
            grep -F "set_title(\"Cosmic.Net M0 — org.example.CosmicNet$id\")" "$logs/$id.wayland"
        done
        ;;
    *)
        printf 'Usage: %s [--headless | --native | --gui]\n' "$0" >&2
        exit 2
        ;;
esac
