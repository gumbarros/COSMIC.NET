# COSMIC control coverage

The pinned Wayland inventory has 66 canonical upstream types. The bridge maps all 66 through 65 managed widget types, including the Window root. StackPanel maps to both Row and Column. WrapPanel maps to both native wrapping types. Window sits outside the upstream widget inventory. Coverage refers to the API subset documented for each control.

| Family | Managed controls |
| --- | --- |
| Layout | StackPanel, Space, Rule, Container, AspectRatio, WrapPanel, Grid, FlexRow, ReorderableFlexRow, LayerContainer, Responsive, Autosize, IdContainer, PaneGrid, RectangleTrackingContainer |
| Content and display | TextBlock, SelectableText, Image, ImageViewer, Svg, Icon, ProgressBar, CircularProgress, Warning, Canvas |
| Text, date, and color input | TextBox, TextEditor, Calendar, ColorPicker |
| Scalar and boolean input | Slider, VerticalSlider, SpinButton, CheckBox, Toggler, NavBarToggle |
| Selection and tables | Dropdown, GroupedDropdown, ComboBox, RadioGroup, SegmentedButton, NavBar, TableView, CompactTableView |
| Settings and scrolling | ListColumn, SettingsSection, Cards, ScrollView |
| Menus | MenuBar, ContextMenu, ResponsiveMenuBar, MenuColumn |
| Actions and overlays | Button, MouseArea, Tooltip, WaylandTooltip, Popover, Dialog, HeaderBar, ContextDrawer, Toaster |
| Drag and drop | DndSource, DndDestination |
| Native composition | Lazy, RcElementWrapper |
| Root | Window |

## Public behavior

Dialog is native dialog content with ordered child controls and optional primary and secondary actions. A Popover hosts it using separate anchor and popup children. Opening and closing from C# is silent. Nonmodal popovers report native dismissal through OnOpenChanged. Modal popovers intercept pointer interaction while open and can close through an action in the dialog. HeaderBar exposes the title and trailing content of a native header inside the managed tree.

MouseArea reports the native press interaction over its content when enabled. NavBarToggle shares the boolean event semantics of CheckBox. ListColumn and SettingsSection render native settings lists, with the optional section title set by managed code. MenuColumn is an ordered vertical content container using COSMIC's native menu layout.

TextEditor supports multiline text, live programmatic replacement, and native edit notifications through OnTextChanged. Programmatic replacement resets the native editor buffer and cursor. Navigation and selection belong to the native editor. Invalid edits that exceed the wire limit are discarded. The separate TextBox behavior is documented in [ADR 005](adr/005-textbox-editing.md).

Window accepts a ContextDrawer in its application slot. WaylandTooltip opens a noninteractive compositor popup for its content. Toaster overlays one toast on its content, with native expiry and dismissal. A managed replacement clears the earlier toast's pending timer.

[Layout](controls-layout.md) · [Display](controls-display.md) · [Selection](controls-selection.md) · [Tables](controls-tables.md) · [Menus](controls-menus.md) · [Drag and drop](controls-drag.md) · [Composition and color](controls-composition.md) · [Wire contract](../contracts/protocol.md)

## Validation

The final build and tests ran on 31 December 2026 on Pop!_OS 26.04 LTS x86-64 with .NET SDK 11.0.100 targeting .NET 10, Rust 1.100.1, and Python 3.14.4. The inventory used Rust nightly 2026-10-28. The graphical runs used the host COSMIC Wayland session.

| Command | Observed result |
| --- | --- |
| `CARGO_NET_OFFLINE=true dotnet build Cosmic.Net.slnx --disable-build-servers -m:1 -v:q` | Solution built with existing upstream Rust warnings and zero errors. |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --all-targets` | 48 native unit tests, 3 widget integration tests, and 6 TextBox example tests passed. |
| `dotnet run --no-build --project tests/Cosmic.Net.Tests` | Managed tree, control, and dispatcher checks passed. |
| `dotnet run --no-build --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json` | All 120 shared fixtures passed, along with the boundary and mutation checks. |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-protocol/Cargo.toml` | Both unit tests and the shared fixture test passed. |
| `env -u LD_LIBRARY_PATH dotnet samples/HelloWorld/bin/Debug/net10.0/HelloWorld.dll --check-abi` | ABI verification passed. |
| `PYTHONDONTWRITEBYTECODE=1 python3 tools/test_control_inventory.py` | Inventory regression passed. |
| [Pinned inventory workflow](control-generation.md#reproduce-the-upstream-inventory) with `catalog_target=/tmp/cosmic-resume-rustdoc` and `CARGO_BUILD_JOBS=2` for rustdoc | Fresh extraction reported 66 canonical controls and 66 managed mappings. All reviewed paths resolved. |
| `python3 tools/generate_controls.py --check` and `python3 tools/protocol_vectors.py --check` | Generated wire declarations and all 120 fixtures matched. |
| `cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check` and `cargo fmt --manifest-path native/cosmic-protocol/Cargo.toml --check` | Both formatting checks passed. |
| `RUST_BACKTRACE=1 WAYLAND_DEBUG=client timeout 20s dotnet run --no-build --project samples/ControlPilot -- --smoke /usr/share/icons/hicolor/128x128/apps/fcitx.png` | Passed. The compositor received the updated title and frame buffers. The sample confirmed positive rectangle bounds, native toast expiry, the live property patch, and shutdown. |
| `WAYLAND_DEBUG=client timeout 20s dotnet run --no-build --project samples/Counter -- --smoke` | Passed. The compositor received the updated title and the sample confirmed the managed counter update and shutdown. |

The first compositor run exposed an early size query before the pinned Lazy widget had native state. The adapter now places Lazy inside a native Container that can answer the query. The corrected ControlPilot passed two runs on the host. The sandboxed run failed to connect to the compositor.

Drag and drop between applications, tooltip hover, keyboard traversal, IME, theme and scale changes, and accessibility still need interactive compositor coverage for these families. The headless suite exercises representative native input and state handling. ABI remains v0.1. The expanded catalog uses wire v0.5 and requires a matching managed/native pair.
