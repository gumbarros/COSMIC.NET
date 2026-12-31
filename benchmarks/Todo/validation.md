# TODO comparison validation — 31 December 2026

Historical exploratory run. Superseded by [the isolated-process and desktop comparison](comparison-v2.md). Versions, configurations and figures below describe the earlier run only.

Environment: Pop!_OS 26.04 x86-64, Linux 7.3.9-76070309-generic, Intel Core 7 150U, .NET SDK 11.0.100/runtime 11.0.0. Repository base: `5b7983e739b5c9164177a7a54ce02f0ceddb5de2`, plus this uncommitted workload. Host session is COSMIC Wayland (`wayland-1`); Avalonia auto-detection used X11/XWayland (`:1`). No AOT measurements. Machine was not reserved or power/thermal controlled.

| Exact command | Result |
| --- | --- |
| `dotnet restore benchmarks/Todo/Benchmarks --disable-parallel -v:q` | Passed with network access. Initial sandboxed restore failed with NU1301, permission denied to api.nuget.org. |
| `dotnet build benchmarks/Todo/Benchmarks -c Release --disable-build-servers -m:1 -v:q -p:NuGetAudit=false --ignore-failed-sources` | Passed, zero warnings/errors. Audit disabled only for this offline build command after sandbox NU1900; dependency security audit is not established by this run. |
| `dotnet build benchmarks/Todo/Checks -c Release --disable-build-servers -m:1 -v:q -p:NuGetAudit=false --ignore-failed-sources` | Passed, zero warnings/errors. |
| `dotnet run --project benchmarks/Todo/Checks -c Release --no-build` | Passed toggle, completed filter, remove, clear completed, add, empty input rejection and final state parity. |
| `CARGO_NET_OFFLINE=true dotnet build benchmarks/Todo/Cosmic --disable-build-servers -m:1 -v:q -p:NuGetAudit=false --ignore-failed-sources` | Passed, 172 existing upstream Rust warnings, zero errors; Debug native bridge. |
| `dotnet build benchmarks/Todo/Avalonia -c Release --disable-build-servers -m:1 -v:q -p:NuGetAudit=false --no-restore` | Passed after replacing obsolete Watermark with PlaceholderText and using Fluent2Theme. |
| `timeout 20s dotnet benchmarks/Todo/Cosmic/bin/Debug/net11.0/Todo.Cosmic.dll --smoke` | Passed outside sandbox; printed READY and TODO smoke passed, exited zero. Sandbox attempt failed with NoCompositor. |
| `timeout 20s dotnet benchmarks/Todo/Avalonia/bin/Release/net11.0/Todo.Avalonia.dll --smoke` | Passed outside sandbox; printed READY and TODO smoke passed, exited zero. Sandbox attempt failed with XOpenDisplay failed. |

GUI smokes validate managed actions and lifecycle with real renderers. They do not prove native input routing, visual correctness, presentation latency or performance parity. Cosmic's smoke used Debug; the headless benchmarks use Release managed assemblies and do not load the native library.

BenchmarkDotNet command:

```sh
NuGetAudit=false dotnet run --no-build -c Release --project benchmarks/Todo/Benchmarks -- \
  --filter '*' --job short --inProcess --noForcedGCs --exporters json csv --artifacts artifacts/todo-bdn-natural-gc
```

The first attempt without `--inProcess` failed in BenchmarkDotNet's .NET 11 SDK validation with `GetRuntimeVersion not implemented for NotRecognized`. The initial in-process run with forced GCs was stopped before completion because full inter-iteration collections dominated wall time. No figures from that partial run are used. The replacement run disables forced collections; natural collections remain enabled. Its final outcome is recorded below. Generated logs and reports live in `artifacts/todo-bdn-natural-gc` (ignored).

ABI/protocol impact: none. Public framework API: unchanged. Remaining risks and excluded costs are described in README.md. No packages were published.

## Completed exploratory result

The replacement BenchmarkDotNet run exited zero: **12 benchmarks completed in 112.12 seconds**. Configuration: ShortRun, InProcessEmitToolchain, Force=False, one launch, three warmups and three measured iterations. Managed Release assemblies, .NET 11.0.0. Figures below are rounded arithmetic means and managed allocations per invocation; allocations are not process memory.

| Operation | Rows | Cosmic mean | Avalonia mean | Cosmic allocation | Avalonia allocation |
| --- | ---: | ---: | ---: | ---: | ---: |
| Construct detached TODO | 10 | 6.194 µs | 37.541 µs | 21.70 KiB | 109.53 KiB |
| Construct detached TODO | 100 | 84.344 µs | 2,153.469 µs | 164.29 KiB | 808.99 KiB |
| Construct detached TODO | 1,000 | 563.184 µs | 11,422.905 µs | 1,577.71 KiB | 7,777.47 KiB |
| Toggle all detached checkboxes | 10 | 0.244 µs | 2.467 µs | 536 B | 2,296 B |
| Toggle all detached checkboxes | 100 | 1.466 µs | 22.532 µs | 3,420 B | 20,300 B |
| Toggle all detached checkboxes | 1,000 | 13.644 µs | 260.328 µs | 32,220 B | 200,303 B |

Construction at 100 rows is particularly noisy: Avalonia standard deviation 810.3023 µs, 99.9% CI half-width 14,782.931 µs; Cosmic standard deviation 15.8002 µs, CI half-width 288.255 µs. Do not treat this row as a reliable speed ratio. At 1,000 rows the construction standard deviations were 312.1371 µs (Avalonia) and 1.9848 µs (Cosmic); toggle standard deviations were 1.97568 µs and 0.39022 µs respectively. Three iterations are insufficient for production conclusions.

The evidence supports lower managed detached-tree construction/update cost for Cosmic in this workload. It excludes Cosmic's Rust model, queueing, transaction validation, layout and renderer, and excludes Avalonia layout and renderer. It does not establish whole-app startup, RSS, native input or frame performance. Graphical smokes were completed before the replacement benchmark; builds/checks were repeated only after it ended.

Raw files (ignored): `artifacts/todo-bdn-natural-gc/results/TodoConstruction-report.csv`, `TodoUpdates-report.csv`, their full compressed JSON reports, and `BenchmarkRun-*.log` in the parent directory.

Final checks with unrestricted access, after benchmarking:

- `dotnet build benchmarks/Todo/Benchmarks -c Release --disable-build-servers -m:1 -v:q`: passed, zero warnings and errors, without the offline audit override.
- `dotnet run --project benchmarks/Todo/Checks -c Release --disable-build-servers`: passed the expanded parity checks including all/active/completed filters, trimmed titles and non-reused IDs.
- `git diff --check`: passed.
