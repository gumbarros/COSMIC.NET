# ADR 006 — value controls and vertical scrolling

**Date:** 30/12/2026. **Status:** implemented, with Wayland validation pending.

The control pilot tests migration by family against the pinned libcosmic build. CheckBox and Toggler share a boolean property and native input event. ScrollView exercises a content slot and state owned by the native widget. A reviewed manifest records the upstream constructors and stable IDs. An explicit repository generator emits the repetitive managed control shapes and both languages' wire declarations.

Wire v0.3 adds the three widget kinds, `IsChecked` and `CheckedChanged`. It reuses `Text` for toggle labels and `Height` for the scroll viewport. ScrollView accepts zero or one child. Its stable-ID libcosmic widget owns the vertical offset. The bridge C ABI stays at v0.1.

The replica applies a native toggle immediately and emits the resulting value. C# updates the confirmed snapshot and exposes the value to the handler. If an in-flight batch contains a write to that value, the ACK still represents what that batch applies. The following delta reconciles any newer managed value. This supports silent programmatic assignments and native input without making the event itself a new tree revision or waiting for an ACK between clicks.

[Validation and smoke procedures](../controls.md#checkbox-toggler-and-vertical-scrollview)

The native bridge wraps the original controls to register Tab focus, draw a focus outline and handle Space and Enter. CheckBox exposes the AccessKit CheckBox role and Toggler exposes Switch, with names from the visible text. Accessible clicks and keyboard edits use the same native replica messages as pointer edits. The patched Iced event loop publishes widget nodes to AccessKit on redraw. See the [interaction report](../spikes/m2-interactions-report.md).
