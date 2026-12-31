# Performance and benchmarking

## Measurement policy

Rendering and visual events remain in Rust. P/Invoke, GC, and .NET startup have costs, and libcosmic does not eliminate view reconstruction. Do not claim Rust-equivalent performance or superiority over Avalonia without measured comparison.

## Structural practices

- Use an in-process C ABI, binary batches, reusable buffers where safe, and one C#→Rust copy.
- Coalesce repeated properties within a turn without dropping structural operations or events; do not poll continuously.
- Process bounded batches so the UI is not monopolized; validate efficiently and measure before optimizing large-tree cloning.
- Render through the real libcosmic backend. Keep theme, hover, scroll, and animation state native.
- Treat virtualization as a later collection-control requirement and measure it with real data.
- Validate AOT with a real publish and source generators; keep runtime code generation out of the core. AOT does not remove GC.

## Proposed budgets

| Metric | Proposed target |
| --- | --- |
| Idle | no polling; CPU near the Rust baseline |
| 100 Text changes | p95 submit+apply < 1 ms on defined reference hardware |
| 60 Hz frame budget | p95 within 16.67 ms for Counter/scroll when the baseline also meets it |
| Click→commit latency | p95 <= 16.67 ms for an empty handler; measure presentation separately |
| Steady RSS overhead | record absolute and relative delta; set budget after baseline |
| Startup | measure cold/warm JIT and AOT; exploratory target <500 ms, not a universal gate |

No target above is claimed as achieved in this repository. GPU, compositor, driver, display, and Rust/.NET versions affect results.

## Experiments and artifacts

Compare pure Rust and Cosmic.Net JIT/AOT apps with the same tree, libcosmic commit, machine, compositor, scale, backend, and Release configuration. Record hashes, SDKs, flags, hardware, session, monitor, and load conditions. Report median, p95, p99, and dispersion without arbitrary outlier removal.

Measure startup to Ready and first frame separately; 30 seconds of idle CPU/RSS/GC; 1/100/1000 updates through encode, callback, FFI, queue, validation, commit, and render; click→C#→ACK with monotonic timestamps; trees of 100/1000/10000 nodes; repeated shutdown in fresh processes; and, from M2 onward, typing, IME, scrolling, and equivalent virtualized lists.

Candidate tools are BenchmarkDotNet, Criterion, `perf`, .NET tracing, compositor metrics, and frame profilers. Store raw JSON/CSV, commands, and README files under `benchmarks/results/<id>/`. Publish only reproducible results with hardware and limitations. A shared-runner regression should alert rather than create an unstable gate.

## TODO comparison with Avalonia

The [TODO workload](../benchmarks/Todo/README.md) provides equivalent stateful desktop apps, isolated BenchmarkDotNet construction/update/filter benchmarks, and a paired fresh-process harness for compositor-listed startup, toolkit readiness, idle RSS/PSS/CPU and whole-process CPU under a fixed update load. See the [current report](../benchmarks/Todo/comparison-v2.md) for commands, configuration and measured results. Detached microbenchmarks exclude native submission and rendering; desktop CPU includes native work but does not prove presentation of every intermediate state. The software tiny-skia and Skia/EGL renderer distinction is explicit. Results support only the measured workload/configurations, not general framework superiority.
