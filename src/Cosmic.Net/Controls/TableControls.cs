using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

/// <summary>A named table column. A width of zero uses the native measurement.</summary>
public readonly record struct TableColumn(ulong Id, string Title, float Width = 0);

/// <summary>A row with one cell per column in display order.</summary>
public readonly record struct TableRow(ulong Id, IReadOnlyList<string> Cells);

public abstract class TableControl : Control
{
    private IReadOnlyList<TableColumn> columns = [];
    private IReadOnlyList<TableRow> rows = [];
    private Action<ulong>? onSelectionChanged;

    internal TableControl()
    {
    }

    private TableValue State => Properties.TryGetValue(PropertyId.TableState, out var value)
                                && value is TableValue state
        ? state
        : TableValue.Empty;

    public IReadOnlyList<TableColumn> Columns => columns;
    public IReadOnlyList<TableRow> Rows => rows;

    /// <summary>Replaces the columns and rows together. Selection follows a retained row ID.</summary>
    public void SetData(IEnumerable<TableColumn> columns, IEnumerable<TableRow> rows)
    {
        VerifyAccess();
        ArgumentNullException.ThrowIfNull(columns);
        ArgumentNullException.ThrowIfNull(rows);
        TableValue next;
        try
        {
            next = new TableValue(
                columns.Select(column => new TableColumnData(column.Id, column.Title, column.Width)),
                rows.Select(row => new TableRowData(row.Id, row.Cells)));
        }
        catch (ProtocolException error)
        {
            throw new ArgumentException(error.Message, error);
        }

        ulong previousId = State.SelectedId;
        if (next.ContainsRow(previousId))
            next = next.WithSelectedId(previousId);
        Set(PropertyId.TableState, next);
        this.columns = Array.AsReadOnly([
            .. next.Columns.Select(column =>
                new TableColumn(column.Id, column.Title, column.Width))
        ]);
        this.rows = Array.AsReadOnly([.. next.Rows.Select(row => new TableRow(row.Id, row.Cells))]);
    }

    public ulong? SelectedId
    {
        get => State.SelectedId is 0 ? null : State.SelectedId;
        set
        {
            VerifyAccess();
            if (value is { } id && !State.ContainsRow(id))
                throw new ArgumentOutOfRangeException(nameof(value), "The ID must name a row in the table.");
            Set(PropertyId.TableState, State.WithSelectedId(value ?? 0));
        }
    }

    public Action<ulong>? OnSelectionChanged
    {
        get => onSelectionChanged;
        set
        {
            VerifyAccess();
            onSelectionChanged = value;
        }
    }

    internal void ApplySelectionChange(ulong id)
    {
        var current = State;
        if (!current.ContainsRow(id))
            return;
        Set(PropertyId.TableState, current.WithSelectedId(id));
        onSelectionChanged?.Invoke(id);
    }
}

/// <summary>A native table with a column header and ordered rows.</summary>
public sealed class TableView : TableControl
{
    internal override WidgetKind Kind => WidgetKind.TableView;

    public float? Width
    {
        get => Number(PropertyId.Width);
        set => SetNumber(PropertyId.Width, value, 32768, false);
    }

    public float? Height
    {
        get => Number(PropertyId.Height);
        set => SetNumber(PropertyId.Height, value, 32768, false);
    }
}

/// <summary>A native compact table with stacked captions for each row.</summary>
public sealed class CompactTableView : TableControl
{
    internal override WidgetKind Kind => WidgetKind.CompactTableView;
}