namespace Cosmic.Net.Protocol;

public readonly record struct TableColumnData(ulong Id, string Title, float Width);
public readonly record struct TableRowData(ulong Id, IReadOnlyList<string> Cells);

public sealed record TableValue : ProtocolValue
{
    public const int MaxColumns = 16;
    public const int MaxRows = 256;
    public const int MaxTitleBytes = 128;
    public const int MaxPayloadBytes = 64 * 1024;

    public static TableValue Empty { get; } = new([], []);

    public TableValue(IEnumerable<TableColumnData> columns, IEnumerable<TableRowData> rows, ulong selectedId = 0)
        : base(ValueType.Table)
    {
        ArgumentNullException.ThrowIfNull(columns);
        ArgumentNullException.ThrowIfNull(rows);

        int size = 12;
        var columnIds = new HashSet<ulong>();
        var columnCopy = new List<TableColumnData>();
        foreach (var column in columns)
        {
            if (columnCopy.Count == MaxColumns)
                throw new ProtocolException("Tables support at most 16 columns.");
            if (column.Id == 0 || !columnIds.Add(column.Id))
                throw new ProtocolException("Column IDs must be unique and nonzero.");
            if (!float.IsFinite(column.Width) || column.Width is < 0 or > 32768)
                throw new ProtocolException("Column width is outside the supported range.");
            int titleBytes = ProtocolCodec.TableTitleByteCount(column.Title);
            size += 16 + titleBytes;
            columnCopy.Add(column);
        }

        var rowIds = new HashSet<ulong>();
        var rowCopy = new List<TableRowData>();
        foreach (var row in rows)
        {
            if (rowCopy.Count == MaxRows)
                throw new ProtocolException("Tables support at most 256 rows.");
            if (row.Id == 0 || !rowIds.Add(row.Id))
                throw new ProtocolException("Row IDs must be unique and nonzero.");
            if (columnCopy.Count == 0 || row.Cells is null || row.Cells.Count != columnCopy.Count)
                throw new ProtocolException("Each row must provide one cell per column.");

            size += 8;
            var cells = new string[columnCopy.Count];
            for (int i = 0; i < cells.Length; i++)
            {
                cells[i] = row.Cells[i];
                size += 4 + ProtocolCodec.TableCellByteCount(cells[i]);
                if (size > MaxPayloadBytes)
                    throw new ProtocolException("The encoded table exceeds 64 KiB.");
            }
            rowCopy.Add(new TableRowData(row.Id, Array.AsReadOnly(cells)));
        }
        if (selectedId != 0 && !rowIds.Contains(selectedId))
            throw new ProtocolException("The selected ID must name a table row.");

        Columns = columnCopy.AsReadOnly();
        Rows = rowCopy.AsReadOnly();
        SelectedId = selectedId;
    }

    private TableValue(TableValue source, ulong selectedId) : base(ValueType.Table)
    {
        Columns = source.Columns;
        Rows = source.Rows;
        SelectedId = selectedId;
    }

    public IReadOnlyList<TableColumnData> Columns { get; }
    public IReadOnlyList<TableRowData> Rows { get; }
    public ulong SelectedId { get; }

    public bool ContainsRow(ulong id) => Rows.Any(row => row.Id == id);

    public TableValue WithSelectedId(ulong selectedId)
    {
        if (selectedId == SelectedId)
            return this;
        if (selectedId != 0 && !ContainsRow(selectedId))
            throw new ProtocolException("The selected ID must name a table row.");
        return new TableValue(this, selectedId);
    }

    public bool Equals(TableValue? other)
    {
        if (ReferenceEquals(this, other))
            return true;
        if (other is null || SelectedId != other.SelectedId || Rows.Count != other.Rows.Count)
            return false;
        if (!ReferenceEquals(Columns, other.Columns) && !Columns.SequenceEqual(other.Columns))
            return false;
        if (ReferenceEquals(Rows, other.Rows))
            return true;
        for (int i = 0; i < Rows.Count; i++)
        {
            if (Rows[i].Id != other.Rows[i].Id || !Rows[i].Cells.SequenceEqual(other.Rows[i].Cells))
                return false;
        }
        return true;
    }

    public override int GetHashCode()
    {
        var hash = new HashCode();
        hash.Add(SelectedId);
        foreach (var column in Columns)
            hash.Add(column);
        foreach (var row in Rows)
        {
            hash.Add(row.Id);
            foreach (string cell in row.Cells)
                hash.Add(cell);
        }
        return hash.ToHashCode();
    }
}
