# ADR 009 — Control family expansion

**Date:** 30/12/2026. **Status:** implemented for the families listed in the [coverage report](../control-coverage.md).

The bridge uses wire v0.5 and retains ABI v0.1. Existing wire identifiers retain their numeric values, and both peers require the same wire version. The reviewed manifest remains the source of widget and property IDs. The managed classes are maintained directly as described in ADR 008.

The managed tree owns content slots and ordering. Named native widget containers preserve Iced state across rebuilds where the adapter exposes a stable identity. Responsive, Popover, and Dialog encode slot order explicitly. The pinned AspectRatio widget needs a local compatibility patch so its native Container receives the matching Iced state during layout.

Stable selection IDs travel with the labels and selected ID. This allows repeated labels and makes reorder independent of list index. GroupedDropdown adds counts and labels that partition the ordered options at commit. The replica holds the native models required by libcosmic and publishes accepted input by option ID. Managed snapshots reconcile native changes with pending writes.

Canvas sends bounded declarative geometry and renders through the native Iced Canvas. Calendar sends a bounded Gregorian date and maintains the visible month in Rust. TextEditor uses libcosmic's multiline Content and publishes a bounded document snapshot after a native edit. Its programmatic writes use the ACK reconciliation used by scalar controls. TextBox retains the line and initialization rules in ADR 005.

Window has one main tree and an optional context drawer slot. Rust handles COSMIC drawer state and Wayland tooltip popup ownership on the UI thread. A Toaster owns one toast identified by a managed ID and cancels the native expiry task on replacement. Menu commands, table rows, and drag reorder requests use stable identities. Reorder requests leave the committed order intact until a managed Move batch arrives.

The pinned menu compatibility patch initializes native root state, selects the active root for layout, and accepts the bridge’s measurements for responsive fallback. The responsive menu uses the native in-window overlay.

The composition wrappers build owned native elements from a constrained set of controls. Iced Lazy uses the committed subtree as its cache dependency. Rectangle tracking coalesces updated bounds in native state during draw and publishes them later from the UI loop. ColorPicker keeps its native model out of the wire contract and reconciles the applied RGB value.

[Wire format](../../contracts/protocol.md) · [Coverage and validation](../control-coverage.md)
