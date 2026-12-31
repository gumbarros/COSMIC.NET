# Native composition and color

Use `Lazy` for owned content that changes independently of the surrounding view. The pinned Iced Lazy widget rebuilds when the supported subtree's property values, node IDs, or child order change. Rust builds that subtree from the committed replica.

`RcElementWrapper` owns a native element using libcosmic's reference-counted wrapper. Its child still has one parent in the managed tree. Both wrappers accept a single optional subtree made of `StackPanel`, `TextBlock`, `Button`, and `Space`. These controls can be built as owned native elements. The managed tree validates later insertions and the replica checks the constraint at commit.

```csharp
var message = new TextBlock("Ready");
var cached = new Lazy
{
    Content = new StackPanel
    {
        Children = { message, new Button("Clear") { OnClick = () => message.Text = "" } }
    }
};
```

`ColorPicker` opens the native RGB picker from a swatch. Its `Color` is an opaque `RgbColor` with three byte components. The native model owns preview edits, recent colors, and its open state. Applying a change or resetting the picker updates the public value before calling `OnColorChanged`. Assigning a different `Color` from C# is silent and closes the current picker.
