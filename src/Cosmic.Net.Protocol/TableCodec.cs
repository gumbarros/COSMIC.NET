namespace Cosmic.Net.Protocol;

public static partial class ProtocolCodec
{
    internal static int TableTitleByteCount(string title)
    {
        int size = StringByteCount(title);
        if (size > TableValue.MaxTitleBytes || title.AsSpan().ContainsAny('\r', '\n'))
            throw new ProtocolException("Table column titles must fit on one line and use at most 128 UTF-8 bytes.");
        return size;
    }

    internal static int TableCellByteCount(string cell) => StringByteCount(cell);

    private static void EncodeTable(List<byte> bytes, TableValue table)
    {
        U64(bytes, table.SelectedId);
        U16(bytes, (ushort)table.Columns.Count);
        U16(bytes, (ushort)table.Rows.Count);
        foreach (var column in table.Columns)
        {
            U64(bytes, column.Id);
            U32(bytes, BitConverter.SingleToUInt32Bits(column.Width));
            String(bytes, column.Title);
        }
        foreach (var row in table.Rows)
        {
            U64(bytes, row.Id);
            foreach (string cell in row.Cells)
                String(bytes, cell);
        }
    }

    private ref partial struct Cursor
    {
        public TableValue Table()
        {
            if (data.Length - offset > TableValue.MaxPayloadBytes)
                throw new ProtocolException("The encoded table exceeds 64 KiB.");
            ulong selectedId = U64();
            int columnCount = U16();
            int rowCount = U16();
            if (columnCount > TableValue.MaxColumns || rowCount > TableValue.MaxRows
                || (columnCount == 0 && rowCount != 0)
                || columnCount * 16 + rowCount * (8 + columnCount * 4) > data.Length - offset)
                throw new ProtocolException("Invalid table dimensions.");

            var columns = new TableColumnData[columnCount];
            for (int i = 0; i < columns.Length; i++)
            {
                ulong id = NonzeroU64();
                float width = Float32();
                columns[i] = new TableColumnData(id, String(), width);
            }

            var rows = new TableRowData[rowCount];
            for (int i = 0; i < rows.Length; i++)
            {
                ulong id = NonzeroU64();
                var cells = new string[columnCount];
                for (int column = 0; column < columnCount; column++)
                    cells[column] = String();
                rows[i] = new TableRowData(id, cells);
            }
            return new TableValue(columns, rows, selectedId);
        }
    }
}
