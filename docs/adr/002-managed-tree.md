# ADR 002 — persistent declarative tree + binary wire

Status: proposed.

Context: mutable C# API; Iced rebuilds the view from state.

Decision: node IDs, an authoritative managed model, and a typed Rust replica; versioned binary transactions with ACKs. Do not transmit Rust structs or object pointers. M0 allows an isolated shortcut; M1 implements the contract.

Alternatives: JSON (excellent diagnostics, with encoding/parsing cost; useful for opt-in traces without sensitive data); one C ABI function per property (many calls and a large ABI); full-tree regeneration (simple MVP, higher cost for large trees).

Consequences: the codec, consistency, and reconciliation require tests. A binary protocol does not guarantee performance; measure it. Fatal rejection in v0 prevents silent desynchronization.
