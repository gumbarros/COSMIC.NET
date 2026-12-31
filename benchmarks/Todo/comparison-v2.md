# TODO comparison — 31 December 2026

This report supersedes the earlier in-process ShortRun. It compares equivalent state and unvirtualized control hierarchies, with the same 100-task workload for desktop tests. This benchmark change does not modify framework implementation. No ABI/protocol changes, public API changes, licensing changes or package publication.

## Environment and design

- Pop!_OS 26.04 LTS, Linux 7.3.9-76070309-generic, x86-64; Intel Core 7 150U; 12 logical CPUs; CPU scaling governor observed as `performance`.
- .NET SDK 11.0.100, runtime 11.0.0, `net11.0`; managed Release/JIT in both apps. Rust 1.100.1 and native Cargo Release for Cosmic.
- Avalonia 12.2.2 (`Avalonia`, `Avalonia.Desktop`, `Avalonia.Wayland`, `Avalonia.Themes.Fluent2`); BenchmarkDotNet 0.16.0-preview.2 for isolated .NET 11 jobs.
- COSMIC Wayland (`wayland-1`) for both apps. `DISPLAY` removed from all measured children. No protocol logging during measurement.
- Cosmic renders through the pinned libcosmic `a5384bcb2d12bd392304f62f4f6c71934451aec8` plus the repository's reviewed patches, using the configured iced tiny-skia software renderer. Avalonia uses default Skia/EGL (Mesa/dmabuf observed in a separate traced smoke). Intel device `8086:a7ac` and NVIDIA device `10de:25aa` are present; GPU selection and GPU memory are not controlled/measured. Loaded graphics libraries are retained in desktop JSON.
- Reference commit `5b7983e739b5c9164177a7a54ce02f0ceddb5de2` plus the uncommitted benchmark files. C# framework/benchmark and Python harness source hashes, entry assemblies, native `.so` and dependency-manifest hashes are recorded by the desktop harness. Native Rust sources are identified by the reference tree and native binary hash, not a per-file source manifest.
- Shared interactive workstation, not thermally isolated or reserved. No AOT, cold-cache, GPU-memory, energy, frame-rate or input-to-pixel claims.

The compositor observer binds `ext_foreign_toplevel_list_v1` version 1 before the process timer starts. Its event layout and mapping semantics were checked against `/usr/share/wayland-protocols/staging/ext-foreign-toplevel-list/ext-foreign-toplevel-list-v1.xml`. It matches the benchmark window's title and records the following `done` event. This is a common compositor-listed/mapped-window endpoint, distinct from the two toolkit lifecycle notifications and from actual pixel presentation. The observer never activates windows, injects input or captures other applications.

## Exact commands

Builds, checks and graphical validation completed before the definitive collection:

```sh
dotnet build benchmarks/Todo/Benchmarks -c Release --disable-build-servers -m:1 -v:q
dotnet build benchmarks/Todo/Avalonia -c Release --disable-build-servers -m:1 -v:q
CARGO_NET_OFFLINE=true dotnet build benchmarks/Todo/Cosmic -c Release --disable-build-servers -m:1 -v:q
dotnet run -c Release --project benchmarks/Todo/Checks --disable-build-servers
python3 -m unittest discover -s benchmarks/Todo -p 'test_*.py' -v

env -u DISPLAY WAYLAND_DEBUG=client timeout 20s dotnet benchmarks/Todo/Cosmic/bin/Release/net11.0/Todo.Cosmic.dll --smoke
env -u DISPLAY WAYLAND_DEBUG=client timeout 20s dotnet benchmarks/Todo/Avalonia/bin/Release/net11.0/Todo.Avalonia.dll --smoke
```

Both managed benchmark/Avalonia builds passed with zero warnings/errors. Cosmic Release passed with 172 existing upstream Rust warnings and zero errors. C# parity checks passed toggle, all/active/completed filters, remove, clear, add, blank input rejection, trimmed titles and monotonic IDs. Four Python checks passed percentile interpolation, sample retention/dispersion, Linux process counters and Wayland string encoding. Both Release graphical smokes printed READY and TODO smoke passed, exited zero, and sent non-null buffers/commits to the compositor. Smokes exercise managed actions and lifecycle, not automated native pointer/keyboard input or visual correctness.

Definitive collection, executed **sequentially**. The desktop phase was started separately after verifying completion of all BenchmarkDotNet child processes and reports:

```sh
dotnet run --no-build -c Release --project benchmarks/Todo/Benchmarks -- \
  --filter '*' --launchCount 3 --warmupCount 5 --iterationCount 10 \
  --iterationTime 150 --noForcedGCs --outliers DontRemove --exporters json csv \
  --artifacts artifacts/todo-comparison-20261231/bdn

python3 benchmarks/Todo/desktop_benchmark.py \
  --output artifacts/todo-comparison-20261231/desktop-startup --count 100 \
  --startup-pairs 20 --desktop-pairs 0

# Repeat i = 0, 1, 2, 3, 4, waiting for each command to finish.
# The five recorded seeds are 20261231 through 20261235.
python3 benchmarks/Todo/desktop_benchmark.py \
  --output artifacts/todo-comparison-20261231/desktop-pair-0 --count 100 \
  --startup-pairs 0 --desktop-pairs 1 --idle-seconds 30 \
  --burst-seconds 10 --rate 30 --seed 20261231
```

BenchmarkDotNet uses three isolated launches, five warmup iterations and ten measured iterations per launch, targeting 150 ms per iteration. All measured iterations, including outliers, are retained. Natural GC is included, forced between-iteration collections disabled. Ratios use Avalonia as baseline. Times cover one full-list operation, not one task. Managed allocation excludes native memory and is not RSS.

Desktop pair order is randomized with the recorded per-batch seed. Each batch performs one separate startup warmup per framework; all such warmups are excluded and retained in raw data. Batching bounds collector duration and preserves each completed pair independently. Twenty subsequent fresh processes per framework measure warm-cache startup. Five further fresh processes per framework receive 30 untimed toggles and two settling seconds, then 30 seconds of idle sampling at 250 ms intervals, then 300 full-list toggles offered at 30 Hz over ten seconds plus 500 ms settling. Every reply's sequence and completed-task count is checked; late commands are retained, never skipped. Structural filter changes are checked outside the timed burst. Every process must stop with exit code zero.

RSS/PSS tables aggregate the median sample within each process, then the median across processes. Process CPU includes .NET, native bridge and render threads, but excludes the compositor and GPU. A CPU reading of zero is constrained by Linux clock-tick resolution. Command roundtrip confirms managed mutation and precedes native ACK/render completion; it is not presented-frame latency. Scheduling lateness and all command latencies remain in JSON. The script refuses to overwrite an existing raw dataset.

## Results

### Detached managed-tree benchmarks

Mean ± standard deviation over 30 iterations from three isolated processes per case. All outliers retained. Units are microseconds per full-list operation; allocations are managed bytes per operation. These exclude native replication, layout and rendering.

| Operation | Tasks | Cosmic µs (mean ± σ) | Avalonia µs (mean ± σ) | Cosmic bytes | Avalonia bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Construct | 10 | 7.986 ± 2.230 | 59.264 ± 13.978 | 22,218 | 112,161 |
| Construct | 100 | 51.709 ± 4.876 | 351.636 ± 7.954 | 168,229 | 828,288 |
| Construct | 1,000 | 605.385 ± 22.292 | 6,023.279 ± 226.764 | 1,615,566 | 7,964,082 |
| Toggle all | 10 | 0.244 ± 0.009 | 2.498 ± 0.101 | 536 | 2,296 |
| Toggle all | 100 | 1.566 ± 0.142 | 25.038 ± 5.303 | 3,420 | 20,300 |
| Toggle all | 1,000 | 15.603 ± 1.878 | 290.129 ± 52.648 | 32,220 | 200,300 |
| Filter/rebuild | 10 | 3.867 ± 0.743 | 25.347 ± 5.843 | 11,692 | 61,748 |
| Filter/rebuild | 100 | 33.289 ± 1.709 | 259.819 ± 5.473 | 114,832 | 609,760 |
| Filter/rebuild | 1,000 | 454.359 ± 68.360 | 4,705.450 ± 220.652 | 1,146,240 | 6,090,470 |

All 18 cases and 540 measurement iterations completed in 257.99 seconds. Every one of the 54 isolated child processes logged exit zero. The outer command status is discussed below. Detailed confidence intervals, all raw values and per-launch measurements are in the full JSON exports.

### Desktop processes: 100 tasks

Forty fresh-process startups (20 per framework) and ten further desktop processes (five per framework) completed. All graphical processes exited zero. Each desktop process accepted all 300 offered full-list toggles and passed task-state/sequence checks. No measured process was discarded. The tables retain all batches, including slow ones.

Values are medians across processes; ranges show minimum–maximum across those same processes. For memory, each process contributes its median over 30 seconds; for command roundtrip it contributes its p95. Startup uses warm OS caches, not cold boot.

| Metric | n per framework | Cosmic median | Avalonia median | Cosmic range | Avalonia range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Compositor-listed startup | 20 | 104.491 ms | 964.589 ms | 94.606–156.203 | 914.454–1885.538 |
| Toolkit-ready startup | 20 | 92.321 ms | 818.753 ms | 81.589–133.292 | 772.082–1664.074 |
| Idle RSS | 5 | 79.559 MiB | 249.750 MiB | 79.461–81.781 | 248.703–251.270 |
| Idle PSS | 5 | 56.738 MiB | 143.395 MiB | 50.281–59.016 | 136.011–145.114 |
| Idle CPU (% of one core) | 5 | 0.100 % | 0.399 % | 0.033–0.133 | 0.166–1.330 |
| CPU for 300 offered toggles | 5 | 2.120 CPU s | 2.360 CPU s | 2.110–2.220 | 1.810–2.910 |
| Burst elapsed, including settle | 5 | 10.500 s | 10.500 s | 10.500–10.500 | 10.500–10.500 |
| Per-process command roundtrip p95 | 5 | 0.778 ms | 3.119 ms | 0.747–0.783 | 2.971–8.102 |

Startup p95: Cosmic 147.897 ms, Avalonia 1869.232 ms at the common compositor-listed endpoint. Startup standard deviation: 17.899 ms vs 303.825 ms. The median ratio is 9.23×; idle RSS is 68.1% lower for Cosmic in these configurations.

| Desktop pair | First app | Cosmic idle RSS (MiB) | Avalonia idle RSS (MiB) | Cosmic burst CPU s | Avalonia burst CPU s |
| --- | --- | ---: | ---: | ---: | ---: |
| 0 | Cosmic | 79.484 | 249.750 | 2.110 | 1.810 |
| 1 | Cosmic | 79.559 | 251.270 | 2.120 | 2.910 |
| 2 | Avalonia | 81.781 | 249.508 | 2.220 | 2.360 |
| 3 | Cosmic | 80.098 | 249.957 | 2.220 | 2.320 |
| 4 | Cosmic | 79.461 | 248.703 | 2.120 | 2.580 |

Update CPU ranges overlap; five runs on shared hardware do not support a broad CPU-efficiency or frame-rate victory claim. Renderer differences and unmeasured GPU/compositor work matter. At a 30-second idle interval, one Linux CPU clock tick corresponds to about 0.033 percentage points of one core on this host.

Window occlusion, desktop activity, monitor placement/scale and thermal state were not programmatically controlled. This is reproducible application-level evidence on the recorded workstation, not a universal or reserved-lab result.

All startup, memory, CPU, command latency, scheduling lateness, warmups, seeds and artifact hashes are retained in `artifacts/todo-comparison-20261231/desktop-startup/desktop.json` and `desktop-pair-{0..4}/desktop.json`. `desktop-combined.json` is the lossless combined view used for these tables. The single-invocation command in README.md implements the same design; use the report's batch commands/seeds to reproduce the recorded ordering.

### Artifact identity

| Artifact | SHA-256 |
| --- | --- |
| Todo.Cosmic.dll | `e237b77804a64274955e0c6c8306c8c8cc8381d97cf3f7ea713e61f842ace18c` |
| Todo.Avalonia.dll | `1766ad3240e7bb9f5866b2ceb277b7fe2a25a756c69fd241604252b7da89a107` |
| Native Release .so | `13333711b934a70247f47903d510bd7fc02146a6f963c8b80992ae7747bfc692` |
| Sorted source-hash manifest | `0bc21967a180bbca448da877eb4161c10b8f946dbc18c551713ff9674eae0722` |

Binary/dependency/source hashes agree across all six collection batches. Exact individual source hashes and dependency-manifest hashes are in each raw JSON.


## Known limits and retained failures

- The outer BenchmarkDotNet command returned signal status 143 after all reports and the final cleanup message were written. The exact cause was not established. All 54 benchmark child processes logged exit zero; all 18 JSON cases contain exactly 30 measured iterations (540 total), with no missing cases. These completed measurements are retained with that host-exit limitation rather than described as an entirely clean command exit. The desktop phase was not automatically launched by the stopped shell; it was subsequently run in separate sequential batches.
- BenchmarkDotNet could not raise process priority (permission denied); tests used normal OS priority. Full filesystem/network access does not grant scheduler privileges.

- A separate `timeout 20s dotnet benchmarks/Todo/Cosmic/bin/Release/net11.0/Todo.Cosmic.dll --smoke --count 1000` failed before opening with `ProtocolException: Batch must contain 1..4096 records`. The unvirtualized initial tree exceeds the existing transaction limit. No such run is presented as a graphical success or silently reduced in size. Desktop results use 100 tasks; detached benchmarks include 1,000.
- The two renderers and native default styling differ. Results describe these applications/configurations, not an identical drawing engine or all Avalonia applications. The Avalonia app deliberately uses code-only explicit handlers, rather than adding binding/reflection overhead absent from the Cosmic sample.
- Readiness notifications are toolkit-specific. Prefer the common compositor-listed metric for startup comparison. Neither metric is a presentation timestamp.
- Fixed-rate burst CPU does not prove every intermediate state was presented. Coalescing and native/render scheduling remain framework behavior; no FPS claim is made.
- Preliminary dry jobs, observer/protocol checks and an interrupted default-outlier-policy run were used to validate the harness. Their figures are excluded entirely. The definitive dataset uses `DontRemove` and is not run concurrently with those validation jobs.
- Concurrent unrelated edits to native code, input samples, interaction tools and their documentation were left untouched. Measured entry assemblies, native library and dependency manifests were verified identical across all six collection batches; results refer to those captured artifacts, not to subsequent working-tree edits.

Raw logs/JSON/CSV and generated harnesses remain ignored build artifacts. Curated results and the reproduction commands are maintained here and in the root README. Future regression gates need repeated runs on reserved hardware and a defined rendering/presentation endpoint.

## Final verification

After all performance collection ended, `dotnet run -c Release --project benchmarks/Todo/Checks --disable-build-servers` passed, `python3 -m unittest discover -s benchmarks/Todo -p 'test_*.py' -v` passed all four checks, and `git diff --check` passed. The aggregation check verified 40 startup records, ten desktop records, all 3,000 desktop command replies, 300 replies per process, and identical measured binaries/dependency manifests/source manifests across the six raw batches. No benchmark was repeated to select a faster result.
