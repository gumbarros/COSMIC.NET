# Display controls and drawing

| Control | Pinned libcosmic constructor | Managed behavior |
| --- | --- | --- |
| `Svg` | `cosmic::widget::svg` | Renders a vector asset from a local path. `Width` and `Height` are optional logical dimensions. |
| `CircularProgress` | `cosmic::widget::progress_bar::determinate_circular` | `Value` ranges from 0 to 1 and defaults to 0. The optional `Diameter` applies to both axes and defaults to the native 48 logical pixels. |
| `ImageViewer` | `cosmic::widget::image::viewer` | Renders a local raster asset with the native wheel zoom and drag pan. `Width` and `Height` are optional logical dimensions. A changed `Source` starts a new native view state. |
| `SelectableText` | `cosmic::widget::selectable_text` | Supports native text selection. `Width`, `Height`, and `FontSize` are optional. Copy and context menus follow native behavior. |
| `Tooltip` | `cosmic::widget::tooltip` | Shows `Text` above `Content` on hover. `Content` is a single optional child. An empty `Text` leaves the child visible by itself. |
| `Warning` | `cosmic::widget::warning` | The native close button invokes the required `OnDismiss` handler. The handler changes the managed tree if it wants to remove the warning. |
| `Canvas` | `cosmic::widget::canvas` | Draws an ordered, immutable snapshot of rectangles, circles, and lines through an Iced geometry frame. `Width` and `Height` default to 100 logical pixels. |
| `Calendar` | `cosmic::widget::calendar::calendar` | Renders a native Monday-first Gregorian calendar. Browse months independently of the selected date. |
| `SpinButton` | `cosmic::widget::spin_button::{spin_button, vertical}` | Adjusts `Value` from 0 to 1 in steps of 0.01. The horizontal variant is the default. |

`Svg` and `ImageViewer` display blank space at their configured dimensions while `Source` is empty. Asset loading and format support follow the pinned native renderer. `Tooltip` uses the in-window overlay. The catalog's separate `cosmic::widget::wayland::tooltip::widget::Tooltip` requires popup-surface dispatch and lifetime management.

Assign a new `Shapes` list to replace a canvas drawing. Coordinates are local logical pixels from the top-left corner. Drawing order matches list order, and the native frame clips to its bounds. Each drawing accepts up to 256 shapes. The color channels are RGBA bytes. Coordinates must be finite in the range −32768 to 32768. Extents, radii, and stroke widths must be finite and greater than 0, up to 32768.

```csharp
using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

var canvas = new Canvas
{
    Width = 160,
    Height = 100,
    Shapes =
    [
        new DrawingRectangle(new(10, 10), 110, 60, new(27, 72, 104)),
        new DrawingCircle(new(100, 40), 20, new(254, 171, 83, 200)),
        new DrawingLine(new(20, 80), new(140, 80), 2, new(244, 221, 172))
    ]
};
```

Each payload record converts implicitly to `DrawingShape`. Use the `DrawingRectangle`, `DrawingCircle`, and `DrawingLine` type patterns to extract geometry from a shape. For example, `shape is DrawingCircle circle` binds a `DrawingCircle`.

`Calendar.SelectedDate` defaults to the current local date and supports years 1 through 9998. The upper bound leaves room for the trailing cells in the native six-week grid. The native previous and next buttons stop at the bounds and only change the visible month. Changing `SelectedDate` selects its month without invoking `OnSelectedDateChanged`. Selecting another day in the visible month updates the managed value before the callback runs. Clicking the already selected day leaves the value untouched.

`SpinButton.Value` defaults to 0, and the label shows two decimal places. Programmatic assignments are silent. Native increment and decrement actions clamp at the endpoints and update `Value` before invoking `OnValueChanged`.
