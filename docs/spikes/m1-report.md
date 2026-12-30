# M1 — core bridge

**Historical result on 29/12/2026:** the M1 gate passed on Pop!_OS 26.04 x64 with .NET SDK 10.0.404, Rust 1.100.1, and COSMIC/Wayland (`wayland-1`). This report is retained as evidence, not as the current project status.

## Bridge and model

- [Counter](../../samples/Counter/Program.cs) uses the managed control API and C ABI v0.1. IDs are monotonic. C# compares the desired tree with the last confirmed snapshot and keeps one pending batch. Rust validates sequence, revision, properties, topology, and limits against a tree copy and publishes only valid batches.
- `Dispatcher` accepts external-thread work in a bounded queue and wakes the loop through an Iced subscription. Rust delivers callbacks on the UI thread from `update`, after establishing the corresponding state. Shutdown cancels queued work.
- Wire v0.1 and its opcodes match the original draft. The library exports the ABI in [cosmic_bridge.h](../../contracts/cosmic_bridge.h); historical HelloWorld still exercises `cosmic_m0_*` symbols.
- The bridge adds no third-party libraries and references the repository's own protocol crate.

## Wayland shutdown

Repeated retesting with unpatched libcosmic found an intermittent `SIGSEGV` after presentation, including without `WAYLAND_DEBUG`. The journal recorded an invalid access in `libwayland-client.so.0.26.0`, consistent with SCTK using proxies from a disconnected display. See [libcosmic issue #1490](https://github.com/pop-os/libcosmic/issues/1490).

The build uses the pinned libcosmic and Iced commits with [iced-sctk-shutdown.patch](../../eng/patches/iced-sctk-shutdown.patch). The patch keeps display ownership until the SCTK thread processes the exit signal and is joined. [prepare-libcosmic.sh](../../eng/prepare-libcosmic.sh) restores the checkout, reuses compatible cache, and applies the patch in private `native/.upstream`. Remove it only after adopting and revalidating an upstream fix.

## Validation

| Command | Result |
| --- | --- |
| `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/cosmic-net-target bash eng/m1-smoke.sh --headless` | Exit 0; C#/Rust codec tests with 28 vectors and mutations, queue, buffer copies, rollback, lifecycle, dispatcher, and M0 regression passed. |
| `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/cosmic-net-target bash eng/m1-smoke.sh --gui` | Exit 0 with the shutdown patch; Counter ended at 4 after one worker increment and three C# clicks. Wayland logs confirmed wake and title update. |
| Eight `WAYLAND_DEBUG=client timeout 10s dotnet ... --smoke` runs | Eight exits 0 on the corrected build; all recorded wake and shutdown. |
| `cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check` | Exit 0. |

## Known boundaries

- Identity is limited to the two compiled bridge IDs; generic distribution remains open in [ADR 003](../adr/003-app-id.md).
- One window and one run per process. A delta is limited to 4,096 records and 1 MiB.
- The managed snapshot and Rust staging traverse or copy the tree. The smoke proves behavior, not latency, resource, or frame-presentation baselines; see [Performance](../performance.md).
- The [control catalog](../controls.md) defines the next control sequence and evidence for input, reconciliation, and accessibility.
