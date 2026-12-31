# libcosmic control catalog

The Cosmic.Net catalog follows the libcosmic commit pinned by [prepare-libcosmic.sh](../eng/prepare-libcosmic.sh). A control is included only after the real widget is located, the mapping is exercised, and its limitations are documented.

See the [inventory and batch migration workflow](control-generation.md) for extraction commands, manifest review, and maintenance of the C# classes.

See the [coverage report](control-coverage.md) for the wire v0.5 control families and their API limits.

## Per-control record

| Field | Record |
| --- | --- |
| Upstream | widget or constructor, module, and libcosmic commit |
| .NET API | name, properties, defaults, types, ranges, and events |
| Composition | accepted children, cardinality, and content slots |
| State | owner of value, focus, selection, position, and text composition |
| Protocol | stable IDs, values, events, and batch compatibility |
| Evidence | property/reconciliation tests, sample, and Wayland smoke |
| Limits | observed layout, theme, accessibility, or input gaps |

The [wire protocol](../contracts/protocol.md) defines the supported widgets, properties, events and value types. Before adding an opcode or changing a field, update the contract, relevant ADR, fixtures, and both codecs. Rust adapters remain responsible for the real libcosmic API and ephemeral widget state.

See the [menu controls](controls-menus.md) for bar, responsive bar, and context menu composition and command events.

See [drag, drop, and reordering](controls-drag.md) for text transfers and stable child order.

## Active control work

1. TextBox keyboard editing, focus after sibling reorder, UTF-8 clipboard and Fcitx5 Pinyin composition across an unrelated managed patch have real Wayland evidence. See the [M2 interaction report](spikes/m2-interactions-report.md) for exact scope and reproduction.
2. Live theme switching and 100%/125% rendering passed. CheckBox, Toggler and horizontal Slider support Tab focus, keyboard input and AccessKit actions. The interaction report records the scope of live AT-SPI and output-change validation. Screen-reader acceptance covers a separate gate.

## TextBox on the pinned commit

In libcosmic `a5384bcb2d12bd392304f62f4f6c71934451aec8`, `src/widget/text_input/input.rs` exposes `widget::text_input(placeholder, value)`, `on_input`, `on_submit`, `focus`, and `select_all`. The widget keeps IME preedit in native state and publishes the resulting text through `on_input` or `on_paste` when registered.

The [retained GPUI.NET input](https://github.com/akeit0/gpui-dotnet/blob/main/docs/CONTROLS.md#retained-input) is a useful comparison: asynchronous writes may require the originating edit revision and may be discarded when the field changed or is composing. Cosmic.Net keeps that question separate from tree revision and documents the current ownership rule in [ADR 005](adr/005-textbox-editing.md).

The pinned Iced `keyed_column` test panicked with `Downcast on stateless state` while rebuilding named fields. Placing each named input in an anonymous child column allowed `UserInterface` to reconcile state by name within each position. Tiny Skia tests confirmed that preedit remains in the focused field and that an IME commit replaces its selection after rebuild, reorder, or replacement of the other field. The same strategy passed the headless StackPanel reorder test in both orientations.

## Recorded validation

On 30/12/2026, Pop!_OS 26.04 x64, Rust 1.100.1, and .NET SDK 10.0.404 ran:

```sh
bash eng/prepare-libcosmic.sh
CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --all-targets
cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check
```

The Rust test passed seven cases at that point. Later headless validation passed the solution build, 36 protocol fixtures, managed tree/dispatcher/ABI checks, and 14 native bridge tests, including TextBox and M2 widget tests. The build emits upstream warnings.

## Wayland smoke

```sh
cargo run --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --example text_box_spike
dotnet run --project samples/TextInput
```

Type, move the cursor, select, copy, paste, and confirm Enter updates the correct field. Start IME composition in Field 1, use F6/F7 to reorder or replace fields, and use F8 to clear Field 1 programmatically during an edit. Check focus, selection, reported ID, theme, scale, and keyboard navigation.

The initial example run could not connect to `wayland-1` from the sandbox (`NoCompositor`/`EPERM`). On 31/12/2026 the host executor exercised the managed TextInput sample with real keyboard, clipboard and IME input. See the [interaction report](spikes/m2-interactions-report.md); the example's F6/F7/F8 cases are not all certified by that run.

## TextBox bridge behavior

`TextBox.Text` may be set before attach and then reflects the last value confirmed by the native editor. `Placeholder` is updateable while attached. `OnTextChanged` receives the complete value on the UI thread. A reattached instance receives the confirmed value as its seed. To clear or replace an attached field in the current version, replace the instance.

## CheckBox, Toggler and vertical ScrollView

The pilot uses the pinned libcosmic `checkbox`, `toggler` and vertical `scrollable` constructors. Both toggles start unchecked and accept a text label. The UI-thread handler observes the native value after it has reached `IsChecked`. Changing `IsChecked` from C# emits no input event. The scroll view accepts zero or one content control and retains its native offset across compatible rebuilds. Set a viewport height to bound scrolling in a panel.

```sh
dotnet run --project samples/ControlPilot
```

CheckBox and Toggler are Tab targets. Space or Enter toggles the focused control. Their visible labels and checked states are exposed to assistive technology. Click both toggles, then use **Invert both from C#** and check that the status remains **Programmatic update**. Scroll into the list and use **Move last row to the top** to check offset retention. Verify keyboard interaction, theme, scale and available accessibility behavior on COSMIC/Wayland.

### Pilot validation

On 30/12/2026 the sandbox used Pop!_OS 26.04 LTS x86-64, .NET SDK 10.0.404, Rust 1.100.1 and Python 3.14.4.

| Command | Observed result |
| --- | --- |
| `python3 tools/generate_controls.py --check` | Generated C# and Rust source matched the manifest. |
| `python3 tools/protocol_vectors.py --check` | 41 fixtures matched. |
| `CARGO_NET_OFFLINE=true dotnet build Cosmic.Net.slnx --disable-build-servers -m:1 -v:q` | Passed with upstream Rust warnings. |
| `dotnet run --no-build --project tests/Cosmic.Net.Tests` | Passed managed tree, pilot snapshot and dispatcher checks. |
| `dotnet run --no-build --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json` | Passed all 41 fixtures and boundary and mutation checks. |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-protocol/Cargo.toml` | Passed both unit tests and the shared fixture test. |
| `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --all-targets` | Passed 16 tests, including pilot cardinality, click routing and scroll retention through the bridge renderer. |
| `cargo fmt --manifest-path native/cosmic-protocol/Cargo.toml --check` | Passed. |
| `cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check` | Passed. |
| `env -u LD_LIBRARY_PATH dotnet samples/HelloWorld/bin/Debug/net10.0/HelloWorld.dll --check-abi` | Passed. |
| `env -u LD_LIBRARY_PATH -u WAYLAND_SOCKET WAYLAND_DISPLAY=/tmp/cosmic-pilot-absent/wayland dotnet samples/HelloWorld/bin/Debug/net10.0/HelloWorld.dll --check-init-failure` | Passed the expected initialization failure checks. |
| `CARGO_NET_OFFLINE=true bash eng/m1-smoke.sh --headless` | The native stages passed. The script stopped at the parallel .NET build, which reported failure with zero errors. The serial build and remaining checks passed using the commands above. |
| `WAYLAND_DEBUG=client timeout 15s dotnet run --no-build --project samples/ControlPilot` | Blocked by `NoCompositor`. A direct connection attempt to the session's Wayland socket returned `EPERM`. Interactive validation remains pending. |

## Display controls and Slider

ProgressBar displays a determinate fraction. Icon resolves a name from the active XDG theme. Image renders a local raster path and preserves the native content-fit behavior. Empty names and paths display blank content. The renderer owns resource loading and caching. Assign a different path to change the image.

Slider updates its managed Value before calling OnValueChanged. Drag state survives a move among siblings. Assigning Value from C# is silent. Tab focuses the horizontal Slider. The arrow keys adjust its value by 0.01 when focused or hovered, within the 0–1 range. AT-SPI exposes the range, step and writable current value. The managed Slider API currently has no accessible-name property.

### Validation

Run the sample with any readable local PNG to exercise the three display controls and Slider together.

```sh
dotnet run --project samples/ControlPilot -- /path/to/image.png
```

On 30/12/2026 the validation ran on Pop!_OS 26.04 LTS x86-64 with .NET SDK 10.0.404, Rust 1.100.1, Python 3.14.4 and the active COSMIC Wayland session.

| Command | Observed result |
| --- | --- |
| `CARGO_NET_OFFLINE=true bash eng/m1-smoke.sh --headless` | Passed inventory regression, generated source, 50 fixtures, 11 bridge tests, solution build, ABI and initialization checks, both codecs, and managed tree and dispatcher checks. The build reported existing upstream Rust warnings. The missing-compositor error in the deliberate initialization-failure case was expected. |
| `cargo fmt --manifest-path native/cosmic-protocol/Cargo.toml --check` and `cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check` | Both passed. |
| `WAYLAND_DEBUG=client timeout 20s strace -f -e trace=openat -o /tmp/cosmic-expanded-gui.files dotnet run --no-build --project samples/ControlPilot -- --smoke /usr/share/icons/hicolor/128x128/apps/fcitx.png` | Passed. The compositor received the patched window title and frame buffers. The native process opened the supplied PNG and both themed SVGs. The smoke confirmed that the managed Slider assignment remained silent. |

The headless renderer test verifies native Slider input and continued drag after a sibling move. The managed test verifies snapshot reconciliation across pending writes. The lifecycle smoke covers resource loading, update and shutdown. The [interaction report](spikes/m2-interactions-report.md) adds live theme/scale and TextBox input evidence and records the pilot keyboard and AT-SPI checks.
