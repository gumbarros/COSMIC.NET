# ADR 010 — Discriminated unions in the managed protocol

**Date:** 31/12/2026. **Status:** implemented.

The managed codec models drawing shapes, property values, batch operations, events, and frame kinds as closed sets of cases. All managed projects target `net11.0`. The codec uses the C# 15 `union` declaration and matches payload types directly. The shared C ABI remains v0.1 and the binary protocol remains v0.5. The codec uses the numeric opcodes, type IDs, and drawing tags defined in the [wire contract](../../contracts/protocol.md).

`ProtocolFrame` accepts a `BatchFrame` with a sequence of `BatchRecord` operations or an `EventFrame` with one `EventRecord`. The codec enforces wire bounds and validates incoming bytes. `ProtocolValue` accepts the scalar values `string`, `bool`, `float`, and `ushort` directly. Its equality delegates to the individual payloads so the managed tree diff can continue to omit equivalent property values. `DrawingShape` accepts independent rectangle, circle, and line records.

The compiler stores the selected payload in the union's `Value` member. Scalar value types are boxed. The drawing and property unions implement typed equality so snapshots can compare payload values. The codec rejects default unions, whose payload is empty.

## Validation

Pop!_OS 26.04 x64, .NET SDK 11.0.100, .NET runtime 11.0.0, and Rust 1.100.1. The graphical smoke ran in the local COSMIC Wayland session.

| Command | Result |
| --- | --- |
| `dotnet build Cosmic.Net.slnx --no-restore -m:1` | Passed. The native build emitted upstream Rust warnings. |
| `CARGO_NET_OFFLINE=true bash eng/m1-smoke.sh --headless` | Inventory checks and all 51 native bridge tests passed. The script was stopped when its build with `--disable-build-servers` stalled. The build, ABI checks, managed tests, and Rust protocol tests passed when run individually. |
| `dotnet list Cosmic.Net.slnx package --no-restore --include-transitive` | All nine projects target `net11.0` and have no NuGet dependencies. |
| `python3 tools/protocol_vectors.py --check` | All 120 fixtures matched. |
| `dotnet run --no-build --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json` | All 120 shared fixtures, boundary checks, and mutation checks passed. |
| `dotnet run --no-build --project tests/Cosmic.Net.Tests` | Managed tree and dispatcher checks passed. |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-protocol/Cargo.toml` | Two unit tests and the shared fixture test passed. |
| `env -u LD_LIBRARY_PATH dotnet samples/HelloWorld/bin/Debug/net11.0/HelloWorld.dll --check-abi` | ABI check passed. |
| `env -u LD_LIBRARY_PATH -u WAYLAND_SOCKET WAYLAND_DISPLAY=/tmp/cosmic-net11-absent/wayland dotnet samples/HelloWorld/bin/Debug/net11.0/HelloWorld.dll --check-init-failure` | Expected initialization failure checks passed. |
| `RUST_BACKTRACE=1 WAYLAND_DEBUG=client timeout 20s dotnet run --no-build --project samples/ControlPilot -- --smoke /usr/share/icons/hicolor/128x128/apps/fcitx.png` | Passed. The compositor received the updated title and frame buffers. |

