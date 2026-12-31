# ADR 005 — editable text in the bridge

**Date:** 30/12/2026. **Status:** implemented; scoped Wayland input validation recorded on 31/12/2026.

The libcosmic widget keeps focus, selection, and preedit in native state. A programmatic write can arrive between keyboard input and a composition commit. The widget's verified public API provides the value confirmed by the edit callback. Replacement behavior during composition still needs compositor validation.

Wire v0.2 sends `InitialText` at creation and `Placeholder` as an updatable property. After creation, the native editor controls the text and publishes `TextChanged` when a change is confirmed. C# updates `Text` before calling `OnTextChanged`. The snapshot prevents edits from being resent, including when another batch is pending. A new identity receives the last managed value as its seed. Wire v0.1 is rejected by the header, and the C ABI remains at version 0.1.

Unconditional writes were considered, but could discard an in-progress edit. A conditional write would need to identify the edit revision and handle active composition. The first contract limits writes to before attach. Revisit the decision after compositor validation to define write semantics during editing.

The renderer places each TextBox in a StackPanel inside an anonymous child column. Iced reconciles the named input within each position and preserves identity when siblings move. The headless test exercises both orientations using the production renderer. [Evidence and reproduction](../controls.md#textbox-bridge-behavior)

Validation on 31/12/2026 exercised keyboard editing, focus through managed sibling reorder, plain-text clipboard and Fcitx5 Pinyin composition through an unrelated patch. This does not expand attached text replacement semantics. Focus through output changes and native accessibility remain open. See the [interaction report](../spikes/m2-interactions-report.md).
