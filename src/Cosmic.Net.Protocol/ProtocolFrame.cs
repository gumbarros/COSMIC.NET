namespace Cosmic.Net.Protocol;

public union ProtocolFrame(BatchFrame, EventFrame);

public sealed record BatchFrame(ulong Sequence, ulong Revision, IReadOnlyList<BatchRecord> Operations);

public sealed record EventFrame(ulong Sequence, ulong Revision, EventRecord Event);

public union
    BatchRecord(CreateRecord, SetRecord, InsertRecord, DeleteSubtreeRecord, SetRootRecord,
        MoveRecord) : IEquatable<BatchRecord>
{
    public bool Equals(BatchRecord other)
    {
        return Equals(Value, other.Value);
    }

    public override bool Equals(object? obj)
    {
        return obj is BatchRecord other && Equals(other);
    }

    public override int GetHashCode()
    {
        return Value != null ? Value.GetHashCode() : 0;
    }
}

public sealed record CreateRecord(ulong Id, WidgetKind WidgetKind);

public sealed record SetRecord(ulong Id, PropertyId Property, ProtocolValue Value);

public sealed record InsertRecord(ulong Parent, ulong Child, uint Index);

public sealed record DeleteSubtreeRecord(ulong Id);

public sealed record SetRootRecord(ulong Id);

public sealed record MoveRecord(ulong Child, uint Index);

public union EventRecord(
    ReadyRecord,
    AckRecord,
    RejectRecord,
    ClickRecord,
    WakeRecord,
    CloseRequestedRecord,
    ClosedRecord,
    TextChangedRecord,
    EditorTextChangedRecord,
    ColorChangedRecord,
    ToastDismissedRecord,
    DragStateChangedRecord,
    TextDroppedRecord,
    ReorderRequestedRecord,
    SliderChangedRecord,
    PaneResizedRecord,
    RectangleChangedRecord,
    SelectionChangedRecord,
    CalendarDateChangedRecord,
    MenuInvokedRecord,
    CheckedChangedRecord,
    FatalRecord);

public sealed record AckRecord(ulong BatchSequence);

public sealed record RejectRecord(ulong BatchSequence, int Status, string Message);

public sealed record ClickRecord(ulong WidgetId);

public sealed record TextChangedRecord(ulong WidgetId, string Text);

public sealed record EditorTextChangedRecord(ulong WidgetId, string Text);

public sealed record ColorChangedRecord(ulong WidgetId, RgbColor Color);

public sealed record ToastDismissedRecord(ulong WidgetId, ulong ToastId);

public sealed record DragStateChangedRecord(ulong WidgetId, ushort Phase);

public sealed record TextDroppedRecord(ulong WidgetId, string Text);

public sealed record ReorderRequestedRecord(ulong WidgetId, IReadOnlyList<ulong> ChildOrder);

public sealed record SliderChangedRecord(ulong WidgetId, float Value);

public sealed record PaneResizedRecord(ulong WidgetId, float Ratio);

public sealed record RectangleChangedRecord(ulong WidgetId, float X, float Y, float Width, float Height);

public sealed record SelectionChangedRecord(ulong WidgetId, ulong ItemId);

public sealed record CalendarDateChangedRecord(ulong WidgetId, DateOnly Date);

public sealed record MenuInvokedRecord(ulong WidgetId, ulong CommandId);

public sealed record CheckedChangedRecord(ulong WidgetId, bool IsChecked);

public sealed record FatalRecord(int Status, string Message);

public sealed record ReadyRecord
{
    public static ReadyRecord Instance { get; } = new();
}

public sealed record WakeRecord
{
    public static WakeRecord Instance { get; } = new();
}

public sealed record CloseRequestedRecord
{
    public static CloseRequestedRecord Instance { get; } = new();
}

public sealed record ClosedRecord
{
    public static ClosedRecord Instance { get; } = new();
}