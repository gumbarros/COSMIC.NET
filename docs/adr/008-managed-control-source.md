# ADR 008 — hand-maintained C# control classes

**Date:** 30/12/2026. **Status:** implemented.

The templates introduced in [ADR 006](006-control-pilot.md) produced the first C# control families. The 13 generated classes now live in individual files under `src/Cosmic.Net/Controls/` so edits and reviews can focus on the class that owns the public API.

We considered continuing to generate the classes into individual files. With the C# classes maintained directly, the templates and their property metadata can be removed. The manifest retains reviewed upstream constructor paths for inventory validation. The widget and property maps still generate the wire declarations for both codecs.

The move preserves class bodies, public API, C ABI v0.1, and wire v0.5. See the [maintenance workflow](../control-generation.md#maintaining-control-classes) for generation and inventory commands.

## Validation

On Pop!_OS 26.04 LTS x86-64 with .NET SDK 10.0.404, Python 3.14.4, and Rust 1.100.1, the checks below passed from the repository root.

| Command | Observed result |
| --- | --- |
| `python3 tools/generate_controls.py` and `python3 tools/generate_controls.py --check` | The generated ID files matched byte for byte, and generation did not recreate the combined class file. |
| `PYTHONDONTWRITEBYTECODE=1 python3 tools/test_control_inventory.py` | The inventory regression test passed. |
| `python3 tools/protocol_vectors.py --check` | All 80 fixtures matched. |
| `CARGO_NET_OFFLINE=true dotnet build Cosmic.Net.slnx --disable-build-servers -m:1 -v:q` | The solution built with upstream Rust warnings and zero errors. |
| `dotnet run --no-build --project tests/Cosmic.Net.Tests` | The managed tree and dispatcher checks passed. |
| `dotnet run --no-build --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json` | All 80 shared fixtures and the boundary and mutation checks passed. |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-protocol/Cargo.toml` | Two unit tests and the shared fixture test passed. |

The inventory command from the maintenance workflow also passed with `catalog_target=/tmp/cosmic-catalog-rustdoc`, using cached rustdoc JSON for the pinned Wayland profile. It reported 66 upstream controls and resolved all 13 reviewed constructor paths. The validation was headless because the change only moves managed source and updates tooling.
