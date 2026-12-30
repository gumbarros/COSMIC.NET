# Quality, security, and production criteria

## Test pyramid

| Layer | Scenarios |
| --- | --- |
| Unit .NET | properties, parenting, invalidation, dispatcher, coalescing, lifecycle, exceptions |
| Unit Rust | tree validation, rollback, limits, routing, state, queue |
| Protocol cross-language | same golden vectors, independent encoders/decoders, rejects |
| FFI integration | version, destroy, valid pointer/length, callback lifetime, threading, queue full |
| Fuzz | pure Rust decoder; never invoke FFI with random pointers |
| GUI smoke | real HelloWorld, click changes text, background wake, resize, close, theme |
| Advanced GUI | focus/keyboard, IME, scale, accessibility, drag/drop within scope |
| Package | clean consumer, RID, library loading, dependencies, AOT publish |

GUI tests require a real or validated nested Wayland compositor; headless tests do not prove rendering. CI marks skipped tests with an explicit reason. Use a new process for each GUI execution because the loop may not restart.

## Robustness
- Validate length, version, ranges, UTF-8, type, parent, cycles, counts, depth, and overflow; preserve atomicity and stable IDs.
- Allow no cross-ABI exceptions; avoid locks during callbacks; handle cancellation and backpressure.
- Keep FFI buffers valid with documented ownership and reviewed minimal unsafe code. Prove callbacks cannot occur after destroy and protect `GCHandle` and sessions after release.
- Use structured logging with status, revision, and IDs. Do not log TextBlock/TextBox content, clipboard data, or business data without opt-in.
- Keep queues bounded and coalescing explicit; never silently drop transactions. Test enqueue/wake/stop races and deadlocks.
- Isolate failures by session; in-process does not isolate native crashes. Never promise recovery from UB, panic abort, or OOM.
- Pin and audit dependencies, validate binary origins and NuGet packages, and keep runtime network access disabled except for application-requested system integrations.
- Accept no shell commands from UI/protocol and perform no dynamic evaluation. The model is not a generic untrusted-content format.

## Release criteria
All foundation gates plus a clean install on the reference distribution, headless and GUI results, real-platform documentation, a local package and reproducible CI, explicit accessibility limits, unsafe/ABI review, dependency licenses, SBOM and binary checksums, and no untreated known critical vulnerabilities. Use versioning and a changelog. Mark prereleases clearly; do not call the product production-ready before evidence and maintainer approval.

For 1.0: resolve generic app identity, define a stable ABI compatibility policy, test upgrades, publish benchmarks, provide support documentation, cover accessibility/IME in supported components, and establish security and maintenance processes. Do not promise unlimited support.
