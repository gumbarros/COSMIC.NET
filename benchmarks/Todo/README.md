# Cosmic.Net vs Avalonia: stateful TODO

The two code-only desktop apps share `Shared/TodoState.cs` and the same unvirtualized control hierarchy: add, complete, filter, remove and clear tasks. Both use a 720×640 window and a 360-unit scroll viewport. Row controls persist during toggles; filtering rebuilds the visible rows. Adding keeps the input text in both implementations because Cosmic's attached TextBox does not yet support programmatic clearing.

The current comparison pins **Avalonia 12.2.2** and **BenchmarkDotNet 0.16.0-preview.2**. The preview is isolated to the benchmark project and supports .NET 11 process isolation; the previous 0.15.8 in-process ShortRun is historical, not the current comparison. No benchmark dependency is added to the framework.

## Run the apps

```sh
dotnet run -c Release --project benchmarks/Todo/Cosmic
dotnet run -c Release --project benchmarks/Todo/Avalonia
```

Both support `-- --smoke` and `-- --count 100`. Cosmic uses the documented compiled sample app ID. Avalonia explicitly selects native Wayland; there is no XWayland fallback. Native themes, fonts and widget internals differ; this is equivalent application behavior, not pixel-identical drawing.

## Reproduce the comparison

Run each phase alone, without building, using the desktop or running the other phase at the same time. Keep windows visible and unobscured, the monitor configuration fixed and power conditions stable. The recorded machine was a shared interactive workstation, not a dedicated lab.

```sh
# Build before measuring. Cosmic includes a native cargo --release build.
dotnet build benchmarks/Todo/Cosmic -c Release --disable-build-servers -m:1
dotnet build benchmarks/Todo/Avalonia -c Release --disable-build-servers -m:1
dotnet build benchmarks/Todo/Benchmarks -c Release --disable-build-servers -m:1

# 18 cases, three isolated processes per case, five warmups and ten measurements.
dotnet run --no-build -c Release --project benchmarks/Todo/Benchmarks -- \
  --filter '*' --launchCount 3 --warmupCount 5 --iterationCount 10 \
  --iterationTime 150 --noForcedGCs --outliers DontRemove --exporters json csv \
  --artifacts artifacts/todo-comparison-20261231/bdn

# Run after BenchmarkDotNet ends. Use a fresh output directory on every run.
python3 benchmarks/Todo/desktop_benchmark.py \
  --output artifacts/todo-comparison-20261231/desktop --count 100 \
  --startup-pairs 20 --desktop-pairs 5 --idle-seconds 30 \
  --burst-seconds 10 --rate 30
```

The script uses a read-only Wayland observer (no window activation or input injection), removes `DISPLAY` and protocol tracing from each child, rejects failed startup/nonzero exit, checks command sequence and task state, records binary/source hashes and saves every process/sample to JSON. The two apps run sequentially. Pair order is randomized with a recorded seed (`--seed`, default 20261231). The recorded run used independent sequential batches; see the report for their exact seeds and paths. One startup warmup per framework per invocation is recorded separately and excluded; the desktop process receives 30 warmup toggles and two settling seconds before idle measurement. No OS cache flush or cold-start claim is made.

## What each measurement means

| Measurement | Included | Excluded / interpretation |
| --- | --- | --- |
| BenchmarkDotNet construction | Shared state, detached controls, properties and handlers at 10/100/1,000 rows | Application initialization, native replication, layout, themes and drawing |
| BenchmarkDotNet updates | Toggle every task/checkbox and update the summary on a persistent detached tree | Native submit/ACK and renderer; successive calls always flip values |
| BenchmarkDotNet filtering | Alternate All/Active with half the tasks completed, rebuilding visible controls | Average of full and half-list reconstruction; detached controls |
| Compositor-listed startup | External process start to the matching title plus done event in `ext_foreign_toplevel_list_v1`, observed on the same COSMIC compositor | Same endpoint for both; not a pixel/presentation timestamp. Observer connection/subscription occurs before the timer starts |
| Toolkit-ready startup | External `Process.Start` to the framework's Opened/Ready notification over stdout | Different toolkit lifecycle endpoints; **not first frame or first interactive pixel** |
| Idle RSS / PSS | Median of `/proc` samples every 250 ms for 30 seconds, then median over five fresh processes | Process memory only; GPU memory and compositor/XWayland costs are not included |
| Idle CPU | Process user+kernel CPU delta / elapsed time, expressed as percent of one core | Clock-tick resolution applies; zero means below observed resolution, not guaranteed zero work |
| Update CPU | Whole-process CPU while offering 300 full-list toggles over ten seconds, plus 500 ms settling | Includes native/runtime/render-thread CPU; **does not prove 300 distinct presented frames** |
| Command roundtrip | Pipe I/O, dispatch, managed state/property updates and JSON confirmation | Confirmation precedes Cosmic native ACK and Avalonia render completion; not input-to-pixel latency |

RSS and PSS include native process allocations, unlike MemoryDiagnoser, which reports managed bytes allocated per operation. PSS apportions shared pages; neither is GPU memory. Update CPU is a fixed offered-workload comparison, not a maximum FPS test. A blocked or slow consumer can fall behind; raw roundtrip and scheduling lateness arrays are retained rather than dropping offered commands.

**Renderer distinction:** the shipped Cosmic bridge uses libcosmic/iced tiny-skia software rendering; Avalonia uses its default Skia/EGL Wayland path on this host. Protocol smoke logs confirmed shared-memory buffers for Cosmic and EGL/dmabuf buffers for Avalonia. This measures those configurations and must not be represented as an identical-renderer comparison or general graphics superiority.

The current transactional bridge rejects the initial 1,000-row TODO because it exceeds 4,096 wire records. The graphical comparison therefore uses 100 rows. The 1,000-row managed microbenchmark is valid only as detached-tree work; it is not a supported 1,000-row graphical result. This sample does not virtualize either framework's list.

BenchmarkDotNet uses natural GC (`--noForcedGCs`), `DontRemove` outlier policy, and independent process launches; all measurement iterations are retained; no samples are manually selected. Keep its error, standard deviation and raw measurements when interpreting ratios. Large confidence intervals are evidence of uncertainty, not a reason to pick another run. Full default-job runs on reserved hardware are still advisable before setting regression gates.

## Tests and evidence

```sh
dotnet run -c Release --project benchmarks/Todo/Checks
python3 -m unittest discover -s benchmarks/Todo -p 'test_*.py' -v
env -u DISPLAY dotnet benchmarks/Todo/Cosmic/bin/Release/net11.0/Todo.Cosmic.dll --smoke
env -u DISPLAY dotnet benchmarks/Todo/Avalonia/bin/Release/net11.0/Todo.Avalonia.dll --smoke
```

`--smoke` opens the real window, exercises managed actions and closes. It does not automate mouse/keyboard input or assert presentation. `--probe` is an opt-in JSON command protocol used by the desktop harness; normal apps do not run that worker.

See [the current report](comparison-v2.md) for results, exact commands and limitations. [The earlier exploratory run](validation.md) remains as historical evidence. Raw BenchmarkDotNet and desktop files belong under ignored `artifacts/`; generated harnesses under `.bdn/` are also ignored. No ABI, protocol or public framework API changes are made.
