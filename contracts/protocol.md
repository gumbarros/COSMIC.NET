# Cosmic wire protocol — v0.5 draft

Normative pre-alpha draft. Version 0.5 extends the control catalog with layout, display, drawing, selection, and overlay controls. Frames from earlier versions are rejected at the version check. Little endian, no ABI-dependent alignment/padding, no native pointers. C# uses Span/BinaryPrimitives and Rust checked slices. Codec implementations must be independent and match fixtures.

## Frame header (32 bytes)

| Offset | Type | Field | Value |
|---:|---|---|---|
| 0 | byte[4] | magic | ASCII CSUI |
| 4 | u16 | major | 0 |
| 6 | u16 | minor | 5 |
| 8 | u16 | kind | 1 Batch / 2 Event |
| 10 | u16 | flags | 0 |
| 12 | u32 | payload_len | bytes following header |
| 16 | u64 | sequence | monotonically increasing, nonzero, direction-specific |
| 24 | u64 | revision | Batch base revision / Event current revision |

No trailing bytes. Exactly one frame per submit/callback. Sequences start at 1 for each direction (accepted managed frames and emitted native events). Reject unknown kind/version/flags/types/opcodes; pre-alpha exact version matching. A queue rejection does not consume sequence. Struct overlay unsafe; read fields explicitly.

Payload comprises TLV records: u16 opcode, u16 flags (0), u32 size of body, then exactly body bytes. Batch 1..4096 records. Event has exactly one record. No padding. All counts and lengths must be checked before allocation; arithmetic checked for overflow. Maximum total frame size 1 MiB, nodes 10,000, tree depth 128, string UTF-8 16 KiB, ingress capacity 8 MiB / 64 batches (MVP managed policy one in flight). Limits are conservative proposed defaults, revisable by version/ADR. Do not silently truncate.

## Primitives

- id/revision/sequence: u64; node IDs nonzero and monotonically allocated, no reuse.
- enum: u16 with reserved values rejected.
- bool: u8 0/1 only.
- f32: IEEE-754 bit pattern little endian, finite; ranges per property.
- string: u32 byte length followed by strict UTF-8 (no NUL terminator; NUL in string rejected MVP).
- status: i32 little endian.
- no nullable types in v0.5; absent property means default, null is rejected.

## Batch record definitions (kind=1)

| Opcode | Name | Body, in order |
|---:|---|---|
| 1 | Create | id:u64, widget_kind:u16 |
| 2 | Set | id:u64, property:u16, value_type:u16, value:variable |
| 3 | Insert | parent:u64, child:u64, index:u32 |
| 4 | DeleteSubtree | id:u64 |
| 5 | SetRoot | id:u64 |
| 6 | Move | child:u64, index:u32 |

Move reorders within the same parent; index after removing child. Cross-parent move not in v0; DeleteSubtree then create fresh IDs. SetRoot exactly once initially, root Window only. Root delete forbidden (close via lifecycle). Create must reference fresh ID, Set only existing nodes, Insert only unparented child with valid index (0..count), no cycles. Every existing node must be reachable from root when commit completes; intermediate detached nodes allowed. Container constraints apply at commit. Window has one main child and an optional ContextDrawer in slot 1. Its main child cannot be a ContextDrawer. ContextDrawer belongs exclusively to slot 1 of Window. Popover, Responsive and PaneGrid each have two ordered children. Popover uses anchor then popup. Responsive uses compact then wide. ScrollView, Container, AspectRatio, Tooltip, WaylandTooltip, ContextMenu, ContextDrawer, Toaster, IdContainer, LayerContainer, Autosize, MouseArea, Lazy, RcElementWrapper, RectangleTrackingContainer, DndSource, and DndDestination accept zero or one child. Lazy and RcElementWrapper accept subtrees formed from StackPanel, TextBlock, Button and Space. StackPanel, WrapPanel, ListColumn, SettingsSection, Grid, FlexRow, ReorderableFlexRow, Cards, HeaderBar, and MenuColumn accept an ordered collection. Dialog has an ordered collection of body controls followed by its optional secondary and primary action children. The DialogActions flags specify how many final children are actions. Leaves accept zero children. Delete recursively removes nodes; later events with stale widget IDs discarded by managed runtime.

## Widget kinds
1 Window, 2 StackPanel, 3 TextBlock, 4 Button, 5 TextBox, 6 CheckBox, 7 Toggler, 8 ScrollView, 9 ProgressBar, 10 Icon, 11 Image, 12 Slider.

13 Space, 14 Rule, 15 Container, 16 AspectRatio, 17 WrapPanel, 18 VerticalSlider, 19 Svg, 20 CircularProgress, 21 ImageViewer, 22 SelectableText, 23 Tooltip, 25 Dropdown, 26 ListColumn, 27 SettingsSection, 28 IdContainer, 29 Grid, 30 FlexRow, 31 Warning, 32 Canvas, 33 RadioGroup, 34 ComboBox, 35 LayerContainer, 36 Responsive, 37 Autosize, 39 Popover, 40 MouseArea, 41 NavBarToggle, 42 Calendar, 43 SegmentedButton, 44 NavBar, 45 Cards, 48 Dialog, 49 HeaderBar, 50 SpinButton, 51 GroupedDropdown, 52 MenuBar, 53 ContextMenu, 54 ResponsiveMenuBar, 55 MenuColumn, 56 TextEditor, 57 TableView, 58 CompactTableView, 59 WaylandTooltip, 60 ContextDrawer, 61 Toaster, 62 ColorPicker, 63 Lazy, 64 PaneGrid, 65 RectangleTrackingContainer, 66 DndSource, 67 DndDestination, 68 ReorderableFlexRow, 69 RcElementWrapper.

## Value types
| ID | Type | Body |
|---:|---|---|
| 1 | String | Length-delimited UTF-8 string |
| 2 | Bool | u8 |
| 3 | Float32 | f32 |
| 4 | Enum16 | u16 |
| 5 | Selection | selected_id:u64, count:u32, then count pairs of id:u64 and label:string |
| 6 | Drawing | count:u16, then count drawing primitives |
| 7 | Date | year:u16, month:u8, day:u8 |
| 8 | GroupedSelection | count:u16, then count pairs of item_count:u16 and title:string |
| 9 | Menu | count:u16, then menu entries |
| 10 | Table | selected_id:u64, column_count:u16, row_count:u16, then columns followed by rows |
| 11 | Toast | toast_id:u64, text:string |
| 12 | RgbColor | red:u8, green:u8, blue:u8 |

Selection allows up to 256 items and 65,536 bytes including its header. Item IDs are nonzero and unique within the list. Labels are single-line strict UTF-8 and may repeat. A nonzero selected ID must name an item in the same list. Zero represents no selection.

Each drawing primitive starts with a u8 tag followed by four u8 color components in RGBA order. Tag 1 is a rectangle with x, y, width, height as f32. Tag 2 is a circle with center x, center y, radius as f32. Tag 3 is a line with start x, start y, end x, end y, stroke width as f32. At most 256 primitives are allowed. Coordinates are finite and within −32768 to 32768 inclusive. Width, height, radius, and stroke width are positive finite values up to 32768. Shapes are drawn in the encoded order.

A Date must be a valid Gregorian calendar date in years 1 through 9998. GroupedSelection supports up to 64 groups and 16 KiB including its header. Each group contains at least one item, and the total must be at most 256. Titles are single-line UTF-8. An empty title requests a group without a heading. In a committed GroupedDropdown, group counts must exactly partition the ordered options in SelectionState.

A Menu entry contains id:u64, parent_id:u64, kind:u8, enabled:bool, and label:string. Entries are in depth-first preorder. There are at most 128 items and eight levels. IDs are nonzero and unique. A parent ID of zero marks a root. Kind 1 is a command with a nonempty label. Kind 2 is an enabled folder with a nonempty label and at least one immediate child. Kind 3 is a disabled separator with an empty label. Only folders can have children. Labels are single-line UTF-8, at most 256 bytes. MenuBar and ResponsiveMenuBar require all root entries to be folders.

A Toast uses ID zero with empty text to clear the slot. A visible toast has a nonzero ID and nonempty text. Each new toast uses a strictly increasing ID for the lifetime of its node. A replay of the currently active toast is valid if its ID and text match.

An RgbColor stores an opaque sRGB triplet. Every component accepts the full byte range.

A Table column contains column_id:u64, width:f32 and title:string in that order. Width zero requests native measurement. Fixed widths are finite and greater than zero, up to 32768. Column titles use at most 128 bytes of single-line UTF-8. A row contains row_id:u64 followed by exactly one string cell per column. Column IDs and row IDs are nonzero and unique in their respective lists. Tables support at most 16 columns and 256 rows within a 64 KiB payload including its header. A table without columns must have zero rows. The selected ID is zero for an empty selection, or it names a row.

| Property | ID | Type | Allowed widgets | Default / constraint |
|---|---:|---|---|---|
| Title | 1 | String | Window, SettingsSection, Dialog, HeaderBar, ContextDrawer | empty |
| Width | 2 | Float32 | Window, ProgressBar, Icon, Image, Slider, Space, Rule, Container, AspectRatio, WrapPanel, VerticalSlider, Svg, CircularProgress, ImageViewer, SelectableText, Dropdown, Grid, FlexRow, Canvas, RadioGroup, ComboBox, LayerContainer, Responsive, GroupedDropdown, SegmentedButton, NavBar, Cards, Dialog, MenuColumn, TextEditor, TableView, PaneGrid, RectangleTrackingContainer, ReorderableFlexRow | absent = native default; >0 and <=32768 |
| Height | 3 | Float32 | Window, ScrollView, ProgressBar, Icon, Image, Space, Rule, Container, AspectRatio, WrapPanel, VerticalSlider, Svg, ImageViewer, SelectableText, Grid, Canvas, LayerContainer, Responsive, Dialog, MenuColumn, TextEditor, TableView, PaneGrid, RectangleTrackingContainer, ReorderableFlexRow | absent = native default, with ScrollView filling the available viewport; >0 and <=32768 |
| Text | 4 | String | Button, TextBlock, CheckBox, Toggler, SelectableText, Tooltip, WaylandTooltip, Warning, Dialog | empty |
| IsEnabled | 5 | Bool | Button, MouseArea | true |
| Spacing | 6 | Float32 | StackPanel, WrapPanel, RadioGroup, MenuColumn, ReorderableFlexRow | 0; >=0 and <=4096 |
| Padding | 7 | Float32 | StackPanel, Container, AspectRatio, WrapPanel, Grid, FlexRow, LayerContainer, MenuColumn, RectangleTrackingContainer, ReorderableFlexRow | 0; >=0 and <=4096 |
| Orientation | 8 | Enum16 | StackPanel, WrapPanel, Rule, SegmentedButton, SpinButton, PaneGrid | 0 Vertical, 1 Horizontal. Absent defaults to Vertical on StackPanel and Horizontal elsewhere |
| FontSize | 9 | Float32 | TextBlock, SelectableText, TextEditor | absent = theme default; >0 and <=512 |
| InitialText | 10 | String | TextBox | empty; single line; Set allowed only in the batch that creates this ID |
| Placeholder | 11 | String | TextBox, Dropdown, ComboBox, TextEditor | empty; single line |
| IsChecked | 12 | Bool | CheckBox, Toggler, NavBarToggle, Popover, ContextDrawer, Cards | false. Represents IsOpen for Popover and ContextDrawer, and IsExpanded for Cards |
| Progress | 13 | Float32 | ProgressBar, CircularProgress | 0; 0..1 inclusive |
| IconName | 14 | String | Icon | empty hides the icon; XDG theme icon name |
| ImageSource | 15 | String | Image, ImageViewer, Svg | empty hides the image. Local raster or SVG path, as appropriate |
| SliderValue | 16 | Float32 | Slider, VerticalSlider, SpinButton | 0; 0..1 inclusive |
| AspectRatio | 17 | Float32 | AspectRatio | 1; >0 and <=32768 |
| SelectionState | 18 | Selection | Dropdown, RadioGroup, ComboBox, SegmentedButton, NavBar, GroupedDropdown | Empty options and selected ID 0 |
| GridColumns | 19 | Enum16 | Grid | 1; >=1 and <=10000 |
| Drawing | 20 | Drawing | Canvas | Empty shape list |
| ThemeLayer | 21 | Enum16 | LayerContainer | 0 Background, 1 Primary, 2 Secondary. Defaults to Background |
| Breakpoint | 22 | Float32 | Responsive | 600; >0 and <=32768 |
| MaxWidth | 23 | Float32 | Autosize | 32768; >0 and <=32768 |
| MaxHeight | 24 | Float32 | Autosize | 32768; >0 and <=32768 |
| CalendarDate | 25 | Date | Calendar | Native initial date if omitted. The managed Calendar sends its local date by default |
| ShowMoreText | 26 | String | Cards | Empty uses the default Show more label |
| ShowLessText | 27 | String | Cards | Empty uses the default Show less label |
| ClearAllText | 28 | String | Cards | Empty uses the default Clear all label |
| IsModal | 29 | Bool | Popover | false |
| DialogActions | 30 | Enum16 | Dialog | 0. Bit 0 selects a primary slot and bit 1 selects a secondary slot |
| SelectionGroups | 31 | GroupedSelection | GroupedDropdown | Empty group list |
| MenuItems | 32 | Menu | MenuBar, ContextMenu, ResponsiveMenuBar | Empty menu |
| EditorText | 33 | String | TextEditor | Empty, multiline UTF-8 within the usual string limit |
| TableState | 34 | Table | TableView, CompactTableView | Empty columns and rows, selected ID 0 |
| ToastState | 35 | Toast | Toaster | No active toast |
| Color | 36 | RgbColor | ColorPicker | Opaque black |
| PaneRatio | 38 | Float32 | PaneGrid | 0.5. First pane's share of available space, 0..1 inclusive |
| DragText | 46 | String | DndSource | Empty. Uses the standard UTF-8 string limit and may contain newlines |

No reset opcode initially; explicitly set supported defaults. Reverting absent (theme-derived) property is API limitation pending later revision. Mapping invalid values rejects whole batch. FontSize/spacing/padding in logical units.

## Events (kind=2, one TLV each)

| Opcode | Name | Body |
|---:|---|---|
| 0x100 | Ready | empty |
| 0x101 | Ack | batch_sequence:u64 |
| 0x102 | Reject | batch_sequence:u64, status:i32, message:string |
| 0x103 | Click | widget_id:u64 |
| 0x104 | Wake | empty |
| 0x105 | CloseRequested | empty |
| 0x106 | Closed | empty |
| 0x107 | Fatal | status:i32, message:string |
| 0x108 | TextChanged | widget_id:u64, text:string |
| 0x109 | CheckedChanged | widget_id:u64, is_checked:bool |
| 0x10A | SliderChanged | widget_id:u64, value:f32 |
| 0x10B | SelectionChanged | widget_id:u64, item_id:u64 |
| 0x10C | CalendarDateChanged | widget_id:u64, date:Date |
| 0x10D | MenuInvoked | widget_id:u64, command_id:u64 |
| 0x10E | EditorTextChanged | widget_id:u64, text:string |
| 0x10F | ToastDismissed | widget_id:u64, toast_id:u64 |
| 0x110 | ColorChanged | widget_id:u64, color:RgbColor |
| 0x114 | PaneResized | widget_id:u64, ratio:f32 |
| 0x115 | RectangleChanged | widget_id:u64, x:f32, y:f32, width:f32, height:f32 |
| 0x11A | DragStateChanged | widget_id:u64, phase:u16 |
| 0x11B | TextDropped | widget_id:u64, text:string |
| 0x11C | ReorderRequested | widget_id:u64, count:u16, then count child IDs:u64 |

Ack header revision = new committed revision. Reject header revision = unchanged revision; status negative. Ready after initial Ack and successful native initialization. Closed is last callback, may be absent if run fails before loop starts; run return is authoritative termination fence. Click names a live enabled Button or MouseArea, a live Warning reporting dismissal intent, or a live expanded Cards reporting clear intent, at the current committed revision. CloseRequested informational (not vetoable). Fatal indicates shutdown; Closed follows if loop can close normally. If callback itself fails, do not recursively issue Fatal to failing callback; return status from run. No semantic frame presentation acknowledgement in v0.5.

`TextChanged` reports the full new text after native typing, clipboard edits or an IME commit when the value changes. Its ID names an existing TextBox at the current tree revision. Native edits update the text without incrementing the tree revision. Preedit, initialization and placeholder updates emit no `TextChanged`. TextBox strings exclude CR and LF in addition to the shared UTF-8 rules. An edit outside the allowed string range is discarded and the last accepted value is retained. To set new text from managed code, create a new node with its own initial value.

`CheckedChanged` names a live CheckBox, Toggler, NavBarToggle, Popover, ContextDrawer or Cards and reports the new value after native input. The replica applies the input at its current tree revision. Initialization and programmatic `Set(IsChecked)` are silent. The managed snapshot incorporates native input without resending it unless a pending Set will overwrite it. In that case the next delta reconciles to the current managed value after ACK. Scroll position belongs to the native widget and is outside the wire protocol.

`SliderChanged` reports the changed native value of a live Slider, VerticalSlider or SpinButton at the current tree revision. The value is finite and in 0..1 inclusive. The runtime applies native edits before sending the event. Initialization, repeated input with the same value, and programmatic writes are silent. The managed snapshot uses the same in-flight write reconciliation as `CheckedChanged`. Slider drag state belongs to the native widget.

`SelectionChanged` reports a user-selected nonzero item or row ID on a live selector or table. The replica updates its selected ID at the current revision before emitting the event. Initialization, programmatic replacement, and reselecting the current item are silent. Managed snapshots apply the event to the acknowledged option or row list. If an explicit write is pending, that write applies at ACK and a subsequent delta reconciles the current managed selection. A removed item or row can update the acknowledged snapshot while its public callback is suppressed.

`CalendarDateChanged` reports a day chosen in the native calendar. Month navigation alone is silent. `EditorTextChanged` carries the entire current document. Navigation, selection, and programmatic document replacement are silent. The native editor processes edits on the UI thread and discards documents exceeding the string limit or containing NUL. Both events use the in-flight reconciliation rules of `CheckedChanged`.

`MenuInvoked` reports an enabled command at the current revision. Both IDs are nonzero. The managed callback is suppressed when the command has since been removed or disabled.

`ToastDismissed` reports the current toast after native dismissal or expiry. Both IDs are nonzero. The replica clears the toast before emitting the event. Managed replacement and clearing are silent. A stale dismissal never clears a replacement toast.

`ColorChanged` reports a changed applied RGB value at the current tree revision. Preview changes and programmatic writes are silent. The event uses the in-flight reconciliation rules of `CheckedChanged`.

`PaneResized` reports a new ratio after native input. The replica updates the value at the current revision. Programmatic changes are silent. The event uses the in-flight reconciliation rules of `CheckedChanged`.

`RectangleChanged` reports the last drawn bounds in logical surface coordinates. All values are finite and dimensions are nonnegative. Multiple measurements may coalesce to the latest value. The runtime sends changed bounds after draw on the UI thread.

`DragStateChanged` reports phase 1 (started), 2 (cancelled), or 3 (finished) on a live DndSource. `TextDropped` reports a completed native copy on a live DndDestination for `text/plain;charset=utf-8`, `text/plain`, or `UTF8_STRING`. The value follows the wire string limits. The events do not change the tree revision.

`ReorderRequested` proposes a permutation of the committed row's entire child list. Count is 2..10000 and IDs are nonzero and unique. A newer managed order suppresses a stale request. Native input does not reorder the replica. The managed handler can accept by submitting a later batch with Move records.

## Transactions and causal ordering
Receiver accepts bounded ingress synchronously; malformed frame header, capacity or invalid lifecycle can be rejected synchronously without consuming sequence. After acceptance, semantic validation happens on UI thread. Stage operations against current revision and invariants, apply all or none. Increment revision once per successful batch even if equivalent values. Events serialized on UI thread. Ack follows commit, not necessarily GPU presentation. Managed sends at most one unacknowledged batch, tracks desired vs acknowledged model; flush accumulated changes after Ack. Native Reject causes session fault in v0; resync protocol deferred. Never continue on inconsistent trees.

Rejected submission due to queue-full did not advance sequence. Managed can retry the same sequence with bounded policy, cancellation and nonblocking backoff. All other synchronous protocol/lifecycle errors fail session except explicitly recoverable validation prior to start. Reject stale revision and gaps/duplicates in accepted sequences; session fault for invariant breaches. For security, reject before allocating excessive memory. Native cannot verify arbitrary invalid FFI pointers; caller safety precondition.

## Fixtures
`vectors.json` contains deterministic hex frames generated by `../tools/protocol_vectors.py`. Both codecs must accept and re-encode each valid frame byte for byte and reject each invalid frame. The fixtures cover all batch and event opcodes, plus malformed headers, TLVs, UTF-8, and property values. Tree constraints and sequence/revision checks across frames belong to the model and session layers.

Run the shared codec checks from the repository root:

```sh
python3 tools/protocol_vectors.py --check
dotnet run --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json
cargo test --manifest-path native/cosmic-protocol/Cargo.toml --locked
```
