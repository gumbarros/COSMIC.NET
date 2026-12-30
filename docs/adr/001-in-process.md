# ADR 001 — bridge in-process

Status: proposed; confirm in M0.

Context: libcosmic uses Rust/MVU and has an unstable Rust ABI. We prefer a .NET app without a dedicated subprocess.

Decision: explicit C ABI cdylib, P/Invoke, and the Rust event loop on the main thread. Callback and submit use byte buffers with clear lifecycle rules.

Alternatives: IPC (better crash isolation, but with protocol/process and deployment costs); .NET hosted by a Rust executable (could solve lifecycle/identity, but changes the dotnet run experience); per-widget wrappers with pointers (tight coupling and complex borrowing/lifetimes).

Consequences: potentially low latency and coherent deployment, but a native failure can bring down the .NET process. Event-loop compatibility must be proven. If in-process fails, do not switch silently: create a new ADR.
