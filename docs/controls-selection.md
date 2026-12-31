# Single-selection controls

`Dropdown`, `RadioGroup`, `ComboBox`, `SegmentedButton` and `NavBar` share a managed list of `SelectionOption` values and a nullable `SelectedId`. Use nonzero IDs that stay with the same logical options across updates. Labels may repeat. The list accepts up to 256 options with single-line labels and a combined encoded payload of up to 64 KiB.

Call `SetItems` to replace or reorder the options. A selected ID stays selected when it appears in the new list. Removing that ID clears the selection. Assigning `SelectedId` or replacing the list is silent. The native user-selection callback runs on the UI thread after the new ID has been applied, and input for an item already removed from the managed list is ignored.

```csharp
var choice = new Dropdown { Placeholder = "Choose a drink", Width = 200 };
var status = new TextBlock();
choice.SetItems([new(10, "Water"), new(20, "Coffee")]);
choice.SelectedId = 20;
choice.OnSelectionChanged = id => status.Text = $"Selected option {id}";
```

`Dropdown` uses `cosmic::widget::dropdown`. The bridge translates the native index through the IDs captured when it constructed that view. `RadioGroup` renders a vertical column of `cosmic::widget::radio` controls, using the option ID directly. `ComboBox` uses `cosmic::widget::combo_box` with a native search state per attached node. Replacing or reordering the ComboBox options resets the search. Choosing an option also resets the search through the native widget. Search text is owned by the native widget. Selection remains keyed by ID in all three controls.

`SegmentedButton` uses `cosmic::widget::segmented_button::horizontal` or `vertical`. It defaults to horizontal orientation. `NavBar` uses `cosmic::widget::nav_bar` for a vertical, scrollable navigation sidebar. The replica keeps a native single-select model per control and preserves the libcosmic entity of each retained option when the list changes. The model updates only after a batch commits or a native selection is accepted.

The wire transports the options and selected ID in a single `SelectionState` write. The replica applies a user's choice before sending `SelectionChanged`. When a write to the same selector is pending, the managed side uses the acknowledged list to interpret the input and reconciles the desired selection after ACK. Item removal in either peer prevents that item from becoming selected. See the [wire protocol](../contracts/protocol.md).

`GroupedDropdown` uses the pinned `cosmic::widget::dropdown::multi::dropdown` for groups of options with one selection across the entire control. `SetGroups` accepts up to 64 nonempty groups containing up to 256 options in total. Pass an empty title for a group without a heading. The group counts and options change in the same tree transaction, so moving an option between groups preserves its selected ID when the ID remains in the list.
