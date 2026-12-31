namespace Cosmic.Net.Protocol;

public union ProtocolValue(
    string,
    bool,
    float,
    ushort,
    SelectionValue,
    DrawingValue,
    CalendarDateValue,
    RgbColorValue,
    ToastValue,
    SelectionGroupsValue,
    MenuValue,
    TableValue)
    : IEquatable<ProtocolValue>
{
    public bool Equals(ProtocolValue other)
    {
        return Equals(Value, other.Value);
    }

    public override bool Equals(object? obj)
    {
        return obj is ProtocolValue other && Equals(other);
    }

    public override int GetHashCode()
    {
        return Value?.GetHashCode() ?? 0;
    }

    internal ValueType Type => this switch
    {
        string => ValueType.String,
        bool => ValueType.Bool,
        float => ValueType.Float32,
        ushort => ValueType.Enum16,
        SelectionValue => ValueType.Selection,
        DrawingValue => ValueType.Drawing,
        CalendarDateValue => ValueType.Date,
        RgbColorValue => ValueType.RgbColor,
        ToastValue => ValueType.Toast,
        SelectionGroupsValue => ValueType.GroupedSelection,
        MenuValue => ValueType.Menu,
        TableValue => ValueType.Table,
        null => throw new ProtocolException("Property value cannot be empty.")
    };
}