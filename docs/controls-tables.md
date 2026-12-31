# Table controls

TableView renders the pinned COSMIC table with headings and rows. CompactTableView renders the pinned compact table with the first cell as the row label and additional captions using the native layout. Both controls accept text cells and single-row selection.

```csharp
var orders = new TableView { Width = 360 };
orders.SetData(
    [new TableColumn(1, "Order", 160), new TableColumn(2, "Status", 160)],
    [new TableRow(100, ["Import", "Ready"]), new TableRow(200, ["Export", "Running"])]);
orders.SelectedId = 100;
orders.OnSelectionChanged = rowId => status.Text = $"Selected order {rowId}";
```

Keep column and row IDs stable if their positions change. Replace columns and rows together with SetData. Each row supplies one cell per column in display order. The managed control takes a snapshot of its input lists. A change keeps the selected row when its ID is still present. Managed writes are silent, and native row selection updates SelectedId before invoking OnSelectionChanged. Input for a removed row is discarded.

Click a row to select it. Column measurement and compact captions follow the pinned native renderer. Use SetData with a new row order to sort from C#. Both widgets can be hosted within a ScrollView.

The [wire contract](../contracts/protocol.md) defines the table size limits and ACK reconciliation.

On Pop!_OS 26.04 LTS x86-64, `CARGO_NET_OFFLINE=true cargo test --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --lib runtime::table_controls` passed with Rust 1.100.1 and upstream warnings. The test drove pointer selection through both native widgets after the rows were reordered. The managed table snapshots and selection checks also passed in the [managed test run](controls-layout.md#headless-validation).
