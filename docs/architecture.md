# Architecture

**Status:** established architecture, implemented by the current bridge and extended by the active control roadmap.

## Component diagram

```mermaid
flowchart TD
  APP["C# application / ViewModels"] --> UI["Cosmic.Net: Core, Controls, Dispatcher"]
  UI --> PROTO["Protocol: IDs, batches, codecs"]
  PROTO --> ABI["Interop: LibraryImport, C ABI"]
  ABI <-->|"submit / callback"| NATIVE["cosmic-dotnet-native (Rust cdylib)"]
  NATIVE --> MODEL["Transactional tree replica"]
  MODEL --> RENDER["View Builder + Widget State"]
  RENDER --> COSMIC["libcosmic / Iced"]
  COSMIC --> WAYLAND["Wayland / compositor"]
  COSMIC -->|Message| NATIVE
  NATIVE -->|versioned events| ABI
```

## Responsibilities

| Module | Responsibility | Must not do |
| --- | --- | --- |
| Cosmic.Net | public API, ownership rules, runtime, managed tree | render widgets |
| Cosmic.Net.Protocol | deterministic codec, batching, IDs, internal typing | depend on Rust or UI |
| Cosmic.Net.Interop | library loading, status, callbacks, lifecycle | contain layout logic |
| native/bridge | FFI validation, queue, wakeup, ownership, events | run business logic |
| native/model | transactions, tree, revisions, validation | touch C# objects |
| native/render | map the model to Elements and Messages, local state, theme | call managed code during view/draw |
| libcosmic/Iced | event loop, layout, input, rendering | know the public C# API |

Dependencies flow downward; events travel upward through the contract. The Rust renderer never depends on .NET types.

## Trees and identity

Each control receives a nonzero monotonic `u64` per session and IDs are never reused after detach/delete. Properties change locally before attach; attach allocates nodes and sends a batch. Nodes have one parent and cycles are forbidden. The managed model is authoritative for declarative properties. Rust owns focus, scroll, hover, text composition, and transient visual state.

Window is the only root. Ordered panels, content containers, and fixed-slot controls enforce their child structure in both trees. The wire contract defines each constraint. After TextBox creation, Rust controls editing and C# receives the last confirmed value. TextEditor also accepts live document replacement from C# and uses ACK reconciliation for concurrent native edits. The [coverage report](control-coverage.md) lists the implemented control families.

## Flow

1. .NET creates a session, registers a static callback with context, and creates the root and initial batch.
2. Rust copies and validates the buffer, then runs on the main thread.
3. Rust consumes the batch, increments the revision, builds the view, sends ACK, and emits Ready after native initialization.
4. Input creates a message by widget ID; Rust handles it in `update` and invokes the callback outside locks and outside view/draw.
5. C# handles short synchronous events, updates the local model, and groups a patch. Submit queues and signals without re-entering `update`.
6. The next update processes the batch, preserves compatible state, rebuilds the view, and acknowledges the revision.
7. Shutdown cancels work, stops queueing, ends the loop, and releases callbacks and replicas.

## Concurrency

The thread calling `Run` is the UI thread. Managed and native attached models are mutable only there. Ingress queues use short locks and bounded capacity; they never block the UI. Events are ordered and non-concurrent. Worker threads use the dispatcher. The UI thread never synchronously waits for ACK. Callbacks run only from the event loop.

## Repository layout

```text
src/Cosmic.Net/             # Controls + Runtime
src/Cosmic.Net.Interop/
src/Cosmic.Net.Protocol/
native/cosmic-dotnet-native/
tests/Cosmic.Net.Tests/
tests/Cosmic.Net.Protocol.Tests/
tests/Cosmic.Net.Interop.Tests/
samples/HelloWorld/
samples/Counter/
samples/Gallery/
docs/spikes/
eng/                         # build/test/package scripts
```

Binding, XAML, native RID packaging, accessibility, IME, clipboard, portals, and multiple windows evolve through their own roadmap gates.

## Open validation

Generic application identity depends on upstream `APP_ID` behavior and distribution strategy. Safe wakeup and callback access depend on the pinned commit; see [interop](interop.md) and [ADR 003](adr/003-app-id.md).
