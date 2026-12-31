# Public API design

```csharp
using Cosmic.Net;
using Cosmic.Net.Controls;

var value = new TextBlock("0");
var count = 0;
CosmicApp.Run(new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Counter",
    Width = 500,
    Height = 350,
    Content = new StackPanel
    {
        Spacing = 12,
        Padding = 24,
        Children =
        {
            value,
            new Button("Increment")
            {
                OnClick = () => value.Text = (++count).ToString()
            }
        }
    }
});
```

The API is used by [Counter](../samples/Counter/Program.cs) and [TextInput](../samples/TextInput/Program.cs). `Window.Id` selects application identity according to [ADR 003](adr/003-app-id.md). The runtime assigns node IDs separately. Missing dimensions use the host default.

## Initial types

- `CosmicApp.Run(Window window)`: blocks and raises a managed error on failure; one run per process.
- `CosmicApp.Current.Dispatcher`: `CheckAccess()`, `VerifyAccess()`, `Post(Action)`, and `InvokeAsync(Action, CancellationToken)`.
- `Cosmic.Net.Controls.Abstractions.Control` is the base type and provides internal identity, `IsAttached`, property state, thread affinity, and invalidation.
- `Window`: `Id`, `Title`, `Width`/`Height`, one `Content` control, an optional `ContextDrawer` slot, and `Opened`, `CloseRequested`, and `Closed` events. `RequestStop()` asks the loop to stop.
- `StackPanel`: ordered `Children`, `Orientation`, `Spacing`, and uniform `Padding`.
- `TextBlock`: `Text` and `FontSize`.
- `Button`: `Text`, `IsEnabled`, and nullable `OnClick`.
- `TextBox`: single-line `Text` and `Placeholder`, with nullable `OnTextChanged`. Set `Text` before attach; during editing it reflects the last value confirmed by the native widget.

- `CheckBox` and `Toggler` expose `Text`, `IsChecked` (default `false`), and nullable `OnCheckedChanged`. Native input updates `IsChecked` before invoking the handler on the UI thread. Assignments from C# are silent.
- `ScrollView` accepts a nullable `Content` control and an optional positive viewport `Height` in logical units. The default fills the space available for scrolling. Its vertical offset is maintained by libcosmic.
- `ProgressBar.Value` is a determinate fraction from 0 to 1. It defaults to 0.
- `Icon.Name` selects an XDG theme icon. `Image.Source` is a local raster path. Empty strings clear the respective content. Relative image paths are resolved against the process working directory.
- `Slider.Value` is a fraction from 0 to 1. Native input uses a step of 0.01. `OnValueChanged` observes the updated value on the UI thread. Assignments from C# are silent. Keyboard arrows act while the pointer is over the control, following the pinned native widget.
- These display controls accept optional `Width` and `Height` in logical units. `Slider` accepts optional `Width`. An omitted dimension uses the native widget's sizing.

## Properties and events

Setters validate value and type immediately; equal values do not invalidate. Detached controls do not send patches. Attached controls require UI-thread access. After detach, the old identity is tombstoned for the session and a future attach receives a new ID. Collection mutation requires one parent and forbids cycles. Old-ID events are ignored with diagnostics. Text rejects null; UTF-8, byte limits, finiteness, and ranges are validated before encoding.

`OnClick` is short and synchronous. ACK means the Rust model has the corresponding revision, not that a frame has been presented. Click events carry the tree revision that produced them. Handlers modify .NET and grouped flush occurs afterward. Exceptions are reported before leaving the ABI.

## MVVM roadmap

Planned integration includes `INotifyPropertyChanged`, `ICommand`, `ObservableCollection`, `BindingMode`, deterministic subscription disposal, and optional `INotifyDataErrorInfo`. Start with strongly typed one-way binding; add two-way binding after controlled inputs are stable. CommunityToolkit.Mvvm remains compatible but optional. Avoid `Expression.Compile` on the AOT path; prefer delegates or source generators. DataContext and XAML follow stable binding semantics.

## XAML

Use build-time compilation to generate C#, with no runtime parser by default. Define namespaces and diagnostics after the API and binding layers are stable. Do not declare WPF/Avalonia compatibility.
