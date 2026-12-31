# Layout controls

These controls build native libcosmic widgets at the revisions recorded in the [control manifest](../contracts/control-manifest.json).

| Managed control | Pinned constructor | Managed behavior |
| --- | --- | --- |
| `Space` | `cosmic::widget::space()` | An empty leaf with optional fixed width and height. Each omitted dimension shrinks. |
| `Rule` | `cosmic::widget::divider::horizontal::default()` or `cosmic::widget::divider::vertical::default()` | A themed divider. It defaults to horizontal, one logical unit high and filling the available width. The vertical default fills the available height and is one logical unit wide. Explicit dimensions size the layout box. |
| `Container` | `cosmic::widget::container(content)` | An optional content slot, optional fixed dimensions, and uniform padding. Without explicit dimensions, it takes its sizing behavior from the native widget and its content. |
| `AspectRatio` | `cosmic::widget::aspect_ratio::aspect_ratio_container(content, ratio)` | An optional content slot with ratio-constrained native layout limits. `Ratio` defaults to `1` and represents width divided by height. Fixed dimensions and padding go through the native container. |
| `WrapPanel` | `cosmic::widget::row(children).wrap()` or `cosmic::widget::column(children).wrap()` | An ordered collection that starts a new line when children exceed the available main-axis space. Horizontal orientation is the default. `Spacing` applies on both axes, and `Padding` is uniform. |
| `Grid` | `cosmic::widget::grid::grid()` with `push` and `insert_row` | Ordered children fill a row before advancing to the next row. `Columns` defaults to one. The native grid keeps its default gaps. |
| `FlexRow` | `cosmic::widget::flex_row::flex_row(children)` | Ordered children use the native flex layout and wrap across rows. The native flex row keeps its default gaps. |
| `LayerContainer` | `cosmic::widget::layer_container(content)` | An optional content slot, uniform padding, and optional fixed dimensions. `Layer` selects the COSMIC background, primary, or secondary theme layer for the content. |
| `Responsive` | `cosmic::widget::responsive(move \|size\| ...)` | The compact slot renders below `Breakpoint`, and the wide slot renders at and above it. The breakpoint defaults to 600 logical units. Optional fixed dimensions override native fill sizing. |
| `Autosize` | `cosmic::widget::autosize::autosize(content, id)` | An optional content slot measured with configurable `MaxWidth` and `MaxHeight`, each defaulting to 32768 logical units. The native widget handles Wayland resize requests and uses a stable widget ID. |
| `Cards` | `cosmic::widget::cards(id, elements, ...)` | An expandable stack of ordered child controls. `IsExpanded` is writable, user toggles call `OnExpandedChanged`, and the clear button calls `OnClearRequested`. The application owns its children and decides how to respond to clear. |
| `PaneGrid` | `cosmic::widget::pane_grid(state, view)` | Two named content slots and a native draggable divider. Set `Orientation` for side-by-side or stacked panes and nest grids to build more splits. |
| `RectangleTrackingContainer` | `cosmic::widget::rectangle_tracker::rectangle_tracking_container_with_report(content, id, report)` | An optional content slot that observes its native rendered bounds. Supports fixed dimensions and uniform padding. |

The managed tree owns children in `Content` and `Children`. Replacing content detaches the previous subtree. An empty slot lays out native `Space`. Reordering `WrapPanel.Children` preserves managed node IDs and uses the same native reconciliation path as `StackPanel`.

`Responsive` requires two distinct controls and maintains their order as compact and wide. Both subtrees retain their managed IDs across a breakpoint change. Native layout builds only the active subtree, and its transient focus and scroll state follow native reconciliation when branches switch. The layout closure reads the Rust replica and makes no managed calls.

`Cards` uses `ShowMoreText`, `ShowLessText`, and `ClearAllText` for its native action labels. Empty values select the default English labels. Controls inside a card retain their own events. The native optional positional card-activation hook remains outside the managed surface.

`PaneGrid` requires distinct `First` and `Second` content. Its `Ratio` determines the share for the first pane and defaults to 0.5. The default horizontal ordering places the first pane on the left. Vertical ordering places it above the second. Native divider drags apply `Ratio` before invoking `OnRatioChanged`. Programmatic writes are silent. The control supports divider resizing, while dragging an entire pane to rearrange a split requires a separate managed layout operation.

`RectangleTrackingContainer.Bounds` is the last reported native rectangle in logical units relative to its drawing surface. It is empty before the first rendered report and after detach. The container reports its outer bounds, including its padding. The native bridge coalesces each tracker's latest observation and sends changes from the UI update loop, up to 64 per pass. Subscribe through `OnBoundsChanged`, which runs after `Bounds` is updated. The [pinned libcosmic compatibility patch](../eng/patches/libcosmic-rectangle-tracking-report.patch) lets the bridge observe native draw bounds without using the upstream unbounded sender.

`WrapPanel` covers both wrapping types in the inventory through associated `wrap()` methods.

The layout controls add widget and property IDs to the wire protocol. The native bridge ABI signatures stay at v0.1. `Cards` reuses the existing checked-change and click records for expansion and clear requests.

The pinned `AspectRatio` is built with a [compatibility patch](../eng/patches/libcosmic-aspect-ratio-tree.patch) that forwards the same widget tree used by the native `Container` during layout and preserves its tag, state, and ID. The unpatched layout indexed through the flattened container tree and could panic on content with no child widget states.

## Headless validation

On Pop!_OS 26.04 LTS x86-64 with Rust 1.100.1 and .NET SDK 10.0.404, the following commands passed.

| Command | Result |
| --- | --- |
| `CARGO_NET_OFFLINE=true cargo test --manifest-path native/cosmic-dotnet-native/Cargo.toml --locked --lib runtime::layout_controls` | Six tests exercised native layout, breakpoint selection, content constraints, stateful aspect-ratio content, and the Cards pointer actions. The build reported upstream Rust warnings. |
| `CARGO_NET_OFFLINE=true dotnet build tests/Cosmic.Net.Tests/Cosmic.Net.Tests.csproj --disable-build-servers -m:1 -v:minimal` | Build succeeded with zero warnings and errors. |
| `dotnet tests/Cosmic.Net.Tests/bin/Debug/net10.0/Cosmic.Net.Tests.dll` | Managed tree and dispatcher checks passed, including layout snapshots, slots, and callbacks. |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --lib measured_layout` | Three tests passed for native divider input, atomic rejection, drawing, and bounded rectangle notifications. The build reported upstream Rust warnings. |
| `dotnet build tests/Cosmic.Net.Tests --no-restore --disable-build-servers -m:1 -v:q -p:LangVersion=14` and `dotnet run --no-build --project tests/Cosmic.Net.Tests` | Build succeeded with no warnings or errors. Tests passed for pane ordering and resize reconciliation, and the tracker callback and detach behavior. |
