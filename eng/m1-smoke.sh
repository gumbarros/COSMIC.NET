#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
case "${1:---headless}" in
    --headless)
        bash eng/m0-smoke.sh --headless
        cargo test --locked --manifest-path native/cosmic-protocol/Cargo.toml
        dotnet run --no-build --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json
        dotnet run --no-build --project tests/Cosmic.Net.Tests
        ;;
    --gui)
        dotnet build samples/Counter/Counter.csproj --disable-build-servers
        mkdir -p artifacts
        logs=$(mktemp -d artifacts/m1.XXXXXXXX)
        printf 'Logs: %s\n' "$logs"
        WAYLAND_DEBUG=client timeout 20s dotnet run --no-build --project samples/Counter -- --smoke \
            2>"$logs/wayland.log" | tee "$logs/events.log"
        grep -F 'Counter smoke passed.' "$logs/events.log"
        grep -F 'set_title("Cosmic.Net Counter — background patch")' "$logs/wayland.log"
        ;;
    *)
        printf 'Usage: %s [--headless | --gui]\n' "$0" >&2
        exit 2
        ;;
esac
