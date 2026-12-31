# Drag, drop, and reordering

`DndSource` and `DndDestination` wrap one optional content control in the pinned COSMIC Wayland drag widgets. The source offers a copy of its `Text` as UTF-8. `OnDragStarted`, `OnDragCancelled`, and `OnDragFinished` report the source gesture on the UI thread. `OnTextDropped` receives a complete text offer from the target after the Wayland drop finishes.

The text MIME types are `text/plain;charset=utf-8`, `text/plain`, and `UTF8_STRING`. The bridge accepts strict UTF-8 up to 16 KiB without NUL and permits line breaks. The pinned clipboard transport buffers incoming bytes before the bridge checks those limits. Source payload changes apply to later gestures. A detached control's callbacks are discarded.

`ReorderableFlexRow` is the pinned wrapping flex row with pointer reordering. Children are keyed by their monotonic widget IDs so accepted moves preserve native child identity. `OnReorderRequested` receives the proposed order as a read-only list of existing controls. Apply it with `Children.Move` to accept the request. Programmatic moves are silent, and a pending managed edit to the row order discards a stale request.

```csharp
var row = new ReorderableFlexRow
{
    Width = 260,
    Spacing = 12,
    Children = { new TextBlock("First"), new TextBlock("Second"), new TextBlock("Third") },
};
row.OnReorderRequested = order =>
{
    for (int index = 0; index < order.Count; index++)
    {
        int previous = row.Children.IndexOf(order[index]);
        if (previous != index)
            row.Children.Move(previous, index);
    }
};
```

The [ControlPilot sample](../samples/ControlPilot/DragPilot.cs) includes drag source, destination, and reorder controls. Drag **Drag text** onto **Drop text here** and check that the sample reports the copied text. Drag the first item to the end of the wrapping row and check that the reorder handler changes the order. See the [wire contract](../contracts/protocol.md) for the event bodies and identity rules.

## Validation

The targeted checks on Pop!_OS 26.04 LTS x86-64 used Rust 1.100.1 and .NET SDK 10.0.404.

| Command | Observed result |
| --- | --- |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml drag --quiet` | Four tests passed, covering the native drag source and destination event sequence, bounded UTF-8 copy offers, pointer-driven row reorder requests, and replica validation. The build emitted upstream warnings. |
| `dotnet build tests/Cosmic.Net.Tests --disable-build-servers --no-restore -m:1` and `dotnet run --no-build --project tests/Cosmic.Net.Tests` | Build and tests passed. Managed tests cover the text property, callbacks, stale orders, and acceptance through a stable-ID Move record. |

The headless drag tests inject input into the native widgets. Cross-application Wayland transfer is an interactive validation item.
