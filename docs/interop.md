# Interop and lifecycle

## ABI

The current ABI is documented in [cosmic_bridge.h](../contracts/cosmic_bridge.h). It uses the C calling convention, `int32` status codes, `uint64` handles and IDs, and `size_t` buffer lengths. C# uses `LibraryImport` with `UnmanagedCallConv`; callbacks are static `UnmanagedCallersOnly(CallConvCdecl)` methods. Do not marshal C# `bool` or `string`, or Rust enums/structs without an explicit layout, across the boundary. Native AOT is supported only where publish validation covers it.

ABI v0.1 is `0x00000001` (major 0, minor 1). ABI, wire-protocol, and package versions are independent. The managed runtime requires an exact ABI match before creating a session. The `cosmic_m0_*` symbols remain available for historical HelloWorld compatibility.

The control bridge uses wire v0.3 with ABI v0.1 signatures. The host and native library must use the same wire version; submit rejects a mismatched header before queueing.

## Lifecycle

| State | Allowed operations |
| --- | --- |
| Created | one initial submit, destroy, run |
| Running | submit, wake, request_stop |
| Stopping | idempotent request_stop; reject submit/wake |
| Stopped / Faulted | destroy |
| Destroyed | none |

`create` registers the callback, validates UTF-8, and returns a nonzero handle. The current runtime supports one active handle and one run per process. `run` blocks until termination and must start on the main thread. `destroy` is allowed before `run` or after it returns, never from a callback. If creation or the initial submit fails, release all resources. `CloseRequested` is informational and is not vetoable.

## Buffer ownership

- `create`: `app_id` is borrowed for the call. The callback and context remain valid until destroy; C# keeps its `GCHandle` until successful destroy and run return.
- `submit`: the buffer is borrowed only for the call. Rust copies it before returning. `OK` means queued, not applied; ACK confirms commit.
- `callback`: Rust owns the buffer. C# validates, decodes, and copies it during the call and never retains the pointer. Exceptions never escape; a fatal callback error triggers controlled shutdown.
- Negative status is synchronous and transfers no ownership. Detailed diagnostics are asynchronous events. Logs omit text and PII by default.
- Null is allowed only where the contract explicitly permits a zero-length buffer. Validate parameters before creating slices; arbitrary pointers cannot be validated by the callee.

## Callbacks and dispatcher

Rust emits callbacks only on the UI thread, outside queue locks and outside view/layout/draw. Callbacks must not call `run` or `destroy`. `submit`, `wake`, and `request_stop` are queue-only and must not re-enter the event loop. Rust never waits for managed work.

`Dispatcher.Post(Action)` uses a bounded managed MPSC queue and a native wake event. Enqueue before signaling, drain within item/time limits, and reschedule when work remains. Accepted actions are FIFO. Shutdown cancels or explicitly faults pending work. The UI thread never blocks for backpressure. `InvokeAsync` uses `RunContinuationsAsynchronously`; `SynchronizationContext.Post` uses the dispatcher and worker `Send` is initially unsupported.

## Transactions and failures

A batch mutates the replica atomically. Managed code keeps at most one unacknowledged batch and accumulates later changes from revision zero onward. IDs and revisions are never recycled. Structural rejection or revision divergence faults the session. The ABI queue returns `QueueFull` without accepting the batch. Each tree delta must fit within 4,096 operations and 1 MiB.

Application identity currently selects the documented compiled IDs. Generic runtime-defined identity and distribution criteria remain tracked in [ADR 003](adr/003-app-id.md).
