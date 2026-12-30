# Cosmic wire protocol — v0.4 draft

Normative pre-alpha draft. Version 0.4 adds ProgressBar, Icon, Image and Slider. Frames from earlier versions are rejected at the version check. Little endian, no ABI-dependent alignment/padding, no native pointers. C# uses Span/BinaryPrimitives and Rust checked slices. Codec implementations must be independent and match fixtures.

## Frame header (32 bytes)

| Offset | Type | Field | Value |
|---:|---|---|---|
| 0 | byte[4] | magic | ASCII CSUI |
| 4 | u16 | major | 0 |
| 6 | u16 | minor | 4 |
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
- no nullable types in v0.4; absent property means default, null is rejected.

## Batch record definitions (kind=1)

| Opcode | Name | Body, in order |
|---:|---|---|
| 1 | Create | id:u64, widget_kind:u16 |
| 2 | Set | id:u64, property:u16, value_type:u16, value:variable |
| 3 | Insert | parent:u64, child:u64, index:u32 |
| 4 | DeleteSubtree | id:u64 |
| 5 | SetRoot | id:u64 |
| 6 | Move | child:u64, index:u32 |

Move reorders within the same parent; index after removing child. Cross-parent move not in v0; DeleteSubtree then create fresh IDs. SetRoot exactly once initially, root Window only. Root delete forbidden (close via lifecycle). Create must reference fresh ID, Set only existing nodes, Insert only unparented child with valid index (0..count), no cycles. Every existing node must be reachable from root when commit completes; intermediate detached nodes allowed. Container constraints at commit; Window exactly one child, ScrollView zero or one, StackPanel any, leaves zero. Delete recursively removes nodes; later events with stale widget IDs discarded by managed runtime.

## Widget kinds
1 Window, 2 StackPanel, 3 TextBlock, 4 Button, 5 TextBox, 6 CheckBox, 7 Toggler, 8 ScrollView, 9 ProgressBar, 10 Icon, 11 Image, 12 Slider.

## Value types
1 String; 2 Bool; 3 Float32; 4 Enum16.

| Property | ID | Type | Allowed widgets | Default / constraint |
|---|---:|---|---|---|
| Title | 1 | String | Window | empty |
| Width | 2 | Float32 | Window, ProgressBar, Icon, Image, Slider | absent = native default; >0 and <=32768 |
| Height | 3 | Float32 | Window, ScrollView, ProgressBar, Icon, Image | absent = native default, with ScrollView filling the available viewport; >0 and <=32768 |
| Text | 4 | String | Button, TextBlock, CheckBox, Toggler | empty |
| IsEnabled | 5 | Bool | Button | true |
| Spacing | 6 | Float32 | StackPanel | 0; >=0 and <=4096 |
| Padding | 7 | Float32 | StackPanel | 0; >=0 and <=4096 |
| Orientation | 8 | Enum16 | StackPanel | 0 Vertical, 1 Horizontal |
| FontSize | 9 | Float32 | TextBlock | absent = theme default; >0 and <=512 |
| InitialText | 10 | String | TextBox | empty; single line; Set allowed only in the batch that creates this ID |
| Placeholder | 11 | String | TextBox | empty; single line |
| IsChecked | 12 | Bool | CheckBox, Toggler | false |
| Progress | 13 | Float32 | ProgressBar | 0; 0..1 inclusive |
| IconName | 14 | String | Icon | empty hides the icon; XDG theme icon name |
| ImageSource | 15 | String | Image | empty hides the image; local raster path |
| SliderValue | 16 | Float32 | Slider | 0; 0..1 inclusive |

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

Ack header revision = new committed revision. Reject header revision = unchanged revision; status negative. Ready after initial Ack and successful native initialization. Closed is last callback, may be absent if run fails before loop starts; run return is authoritative termination fence. Click only for an existing enabled Button at current committed revision. CloseRequested informational (not vetoable). Fatal indicates shutdown; Closed follows if loop can close normally. If callback itself fails, do not recursively issue Fatal to failing callback; return status from run. No semantic frame presentation acknowledgement in v0.4.

`TextChanged` reports the full new text after native typing, clipboard edits or an IME commit when the value changes. Its ID names an existing TextBox at the current tree revision. Native edits update the text without incrementing the tree revision. Preedit, initialization and placeholder updates emit no `TextChanged`. TextBox strings exclude CR and LF in addition to the shared UTF-8 rules. An edit outside the allowed string range is discarded and the last accepted value is retained. To set new text from managed code, create a new node with its own initial value.

`CheckedChanged` names a live CheckBox or Toggler and reports the new value after native input. The replica applies the input at its current tree revision. Initialization and programmatic `Set(IsChecked)` are silent. The managed snapshot incorporates native input without resending it unless a pending Set will overwrite it. In that case the next delta reconciles to the current managed value after ACK. Scroll position belongs to the native widget and is outside the wire protocol.

`SliderChanged` reports the changed native value of a live Slider at the current tree revision. The value is finite and in 0..1 inclusive. The runtime applies native edits before sending the event. Initialization, repeated input with the same value, and programmatic writes are silent. The managed snapshot uses the same in-flight write reconciliation as `CheckedChanged`. Slider drag state belongs to the native widget. Display leaves emit no input events.

## Transactions and causal ordering
Receiver accepts bounded ingress synchronously; malformed frame header, capacity or invalid lifecycle can be rejected synchronously without consuming sequence. After acceptance, semantic validation happens on UI thread. Stage operations against current revision and invariants, apply all or none. Increment revision once per successful batch even if equivalent values. Events serialized on UI thread. Ack follows commit, not necessarily GPU presentation. Managed sends at most one unacknowledged batch, tracks desired vs acknowledged model; flush accumulated changes after Ack. Native Reject causes session fault in v0; resync protocol deferred. Never continue on inconsistent trees.

Rejected submission due to queue-full did not advance sequence. Managed can retry the same sequence with bounded policy, cancellation and nonblocking backoff. All other synchronous protocol/lifecycle errors fail session except explicitly recoverable validation prior to start. Reject stale revision and gaps/duplicates in accepted sequences; session fault for invariant breaches. For security, reject before allocating excessive memory. Native cannot verify arbitrary invalid FFI pointers; caller safety precondition.

## Fixtures
`vectors.json` contains deterministic hex frames generated by `../tools/protocol_vectors.py`. Both codecs must accept and re-encode each valid frame byte for byte and reject each invalid frame. The 50 fixtures cover all batch and event opcodes, plus malformed headers, TLVs, UTF-8, and property values. Tree constraints and sequence/revision checks across frames belong to the model and session layers.

Run the shared codec checks from the repository root:

```sh
python3 tools/protocol_vectors.py --check
dotnet run --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json
cargo test --manifest-path native/cosmic-protocol/Cargo.toml --locked
```
