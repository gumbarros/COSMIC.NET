# AGENTS.md — COSMIC.NET

This file guides implementation agents working in the Cosmic.Net repository.

## Project context

COSMIC.NET is an established .NET desktop framework backed by real libcosmic controls. The managed layer owns the public model and application logic; the Rust native layer owns the replica, rendering, and event loop. Treat existing contracts, tests, samples, and reports as the source of truth for current behavior.

Do not describe the project as a proposal, bootstrap, or first spike unless a document is specifically recording historical context. Update documentation when behavior, ABI, protocol, or supported platforms change.

## Required workflow

- Read the README, architecture, interop, protocol, relevant ADRs, and roadmap before changing implementation or public contracts.
- Inspect the existing implementation and tests before making assumptions about a feature.
- Validate APIs against the pinned libcosmic revision. Do not invent iced functions, methods, or feature flags.
- Do not claim that code was implemented or tested without recording the exact command, environment, result, and known failures.
- Treat files under `contracts/` as versioned interfaces. If upstream reality requires a change, update the contract, ADR, fixtures, and tests in the same change.

## Implementation rules

- Target .NET 10 with nullable reference types and relevant warnings enabled.
- Use `LibraryImport` with an explicit C ABI. Keep reflection and dynamic code out of the core.
- Keep Rust safe by default and concentrate `unsafe` at the FFI boundary. Document every FFI precondition.
- Never pass managed objects, Rust `String`, `Vec`, trait objects, or Rust references through the ABI. Use length-delimited UTF-8 buffers with explicit ownership.
- C# owns the public model. Rust owns the replica, widget tree, rendering, and event loop. Never call C# during layout, draw, or view construction.
- The UI thread is single-threaded. Route work from other threads through the dispatcher; callbacks must not await work owned by the UI thread.
- Preserve monotonic IDs, atomic transactions, bounded queues, and explicit backpressure handling.
- Use the real libcosmic renderer. Do not replace it with HTML, a mock renderer, or another graphics stack and call it a libcosmic integration.
- Do not change licensing, publish packages, push remotely, or add dependencies without authorization and justification.

## Quality rules

- Every behavioral change needs a relevant test.
- Keep headless tests separate from GUI smoke tests that require a real or validated nested Wayland compositor.
- Do not remove tests to make a build pass. If the environment lacks Wayland or a required toolchain, report the limitation and reproduction command.
- Keep samples small and independent. Never invent metrics or test results.
- Do not commit secrets, tokens, build output, or generated artifacts.

## Definition of done

A change is complete only when implementation, tests, and documentation agree; commands and results are recorded; ABI and protocol impact is assessed; and remaining risks are explicit. For GUI changes, include both headless coverage and a compositor smoke result when the environment permits it.
