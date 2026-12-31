using System.Buffers.Binary;
using System.Runtime.InteropServices;
using System.Text;

namespace Cosmic.Net.Protocol;

public enum FrameKind : ushort
{
    Batch = 1,
    Event = 2
}

public enum ValueType : ushort
{
    String = 1,
    Bool = 2,
    Float32 = 3,
    Enum16 = 4,
    Selection = 5,
    Drawing = 6,
    Date = 7,
    GroupedSelection = 8,
    Menu = 9,
    Table = 10,
    Toast = 11,
    RgbColor = 12
}

public enum Orientation : ushort
{
    Vertical = 0,
    Horizontal = 1
}

public sealed class ProtocolException(string message) : FormatException(message);

/// <summary>Strict, allocation-bounded codec for the Cosmic wire protocol v0.5.</summary>
public static partial class ProtocolCodec
{
    public const int HeaderSize = 32;
    public const int MaxFrameSize = 1024 * 1024;
    public const int MaxRecordsPerBatch = 4096;
    public const int MaxStringBytes = 16 * 1024;
    private const int MaxReorderChildren = 10_000;
    private const ushort Major = 0;
    private const ushort Minor = 5;
    private static ReadOnlySpan<byte> Magic => "CSUI"u8;

    private static readonly UTF8Encoding StrictUtf8 = new(false, true);

    public static byte[] Encode(ProtocolFrame frame)
    {
        return frame switch
        {
            BatchFrame batch => EncodeBatch(batch),
            EventFrame message => EncodeEvent(message),
            null => throw new ProtocolException("Frame payload cannot be empty.")
        };
    }

    private static byte[] EncodeBatch(BatchFrame batch)
    {
        if (batch.Operations is null || batch.Operations.Count is < 1 or > MaxRecordsPerBatch)
            throw new ProtocolException("Batch must contain 1..4096 records.");

        var payload = new List<byte>();
        foreach (var operation in batch.Operations)
            AppendRecord(payload, EncodeOperation(operation));
        return EncodeFrame(FrameKind.Batch, batch.Sequence, batch.Revision, payload);
    }

    private static byte[] EncodeEvent(EventFrame message)
    {
        var payload = new List<byte>();
        AppendRecord(payload, EncodeEventRecord(message.Event));
        return EncodeFrame(FrameKind.Event, message.Sequence, message.Revision, payload);
    }

    private static void AppendRecord(List<byte> payload, (ushort Opcode, byte[] Body) record)
    {
        if ((long)HeaderSize + payload.Count + 8 + record.Body.Length > MaxFrameSize)
            throw new ProtocolException("Frame exceeds the 1 MiB limit.");
        U16(payload, record.Opcode);
        U16(payload, 0);
        U32(payload, checked((uint)record.Body.Length));
        payload.AddRange(record.Body);
    }

    private static byte[] EncodeFrame(FrameKind kind, ulong sequence, ulong revision, List<byte> payload)
    {
        if (sequence == 0) throw new ProtocolException("Sequence must be nonzero.");
        var result = new byte[checked(HeaderSize + payload.Count)];
        Magic.CopyTo(result);
        BinaryPrimitives.WriteUInt16LittleEndian(result.AsSpan(4), Major);
        BinaryPrimitives.WriteUInt16LittleEndian(result.AsSpan(6), Minor);
        BinaryPrimitives.WriteUInt16LittleEndian(result.AsSpan(8), (ushort)kind);
        BinaryPrimitives.WriteUInt16LittleEndian(result.AsSpan(10), 0);
        BinaryPrimitives.WriteUInt32LittleEndian(result.AsSpan(12), checked((uint)payload.Count));
        BinaryPrimitives.WriteUInt64LittleEndian(result.AsSpan(16), sequence);
        BinaryPrimitives.WriteUInt64LittleEndian(result.AsSpan(24), revision);
        payload.CopyTo(result, HeaderSize);
        return result;
    }

    public static ProtocolFrame Decode(ReadOnlySpan<byte> bytes)
    {
        if (bytes.Length < HeaderSize || bytes.Length > MaxFrameSize)
            throw new ProtocolException("Frame size is outside the permitted range.");
        if (!bytes[..4].SequenceEqual(Magic)) throw new ProtocolException("Bad frame magic.");
        if (ReadU16(bytes, 4) != Major || ReadU16(bytes, 6) != Minor)
            throw new ProtocolException("Unsupported protocol version.");
        var kind = (FrameKind)ReadU16(bytes, 8);
        if (kind is not (FrameKind.Batch or FrameKind.Event)) throw new ProtocolException("Unknown frame kind.");
        if (ReadU16(bytes, 10) != 0) throw new ProtocolException("Frame flags must be zero.");
        var payloadLength = ReadU32(bytes, 12);
        if (payloadLength != (uint)(bytes.Length - HeaderSize))
            throw new ProtocolException("Payload length does not match frame size.");
        var sequence = ReadU64(bytes, 16);
        var revision = ReadU64(bytes, 24);
        if (sequence == 0) throw new ProtocolException("Sequence must be nonzero.");


        var payload = new Cursor(bytes[HeaderSize..]);
        if (kind == FrameKind.Event)
        {
            var body = payload.RecordBody(out var opcode);
            var message = DecodeEventRecord(opcode, body);
            payload.RequireEnd();
            return new EventFrame(sequence, revision, message);
        }

        var operations = new List<BatchRecord>();
        while (!payload.AtEnd)
        {
            if (operations.Count == MaxRecordsPerBatch) throw new ProtocolException("Too many records.");
            var body = payload.RecordBody(out var opcode);
            operations.Add(DecodeOperation(opcode, body));
        }

        if (operations.Count == 0) throw new ProtocolException("Batch must contain 1..4096 records.");
        return new BatchFrame(sequence, revision, operations);
    }

    private static (ushort Opcode, byte[] Body) EncodeOperation(BatchRecord record)
    {
        var b = new List<byte>();
        ushort opcode;
        switch (record)
        {
            case CreateRecord r:
                opcode = 1;
                if (!ControlIds.IsKnown(r.WidgetKind) || r.Id == 0)
                    throw new ProtocolException("Invalid Create record.");
                U64(b, r.Id);
                U16(b, (ushort)r.WidgetKind);
                break;
            case SetRecord r:
                opcode = 2;
                if (r.Id == 0) throw new ProtocolException("Set ID must be nonzero.");
                ValidatePropertyValue(r.Property, r.Value);
                U64(b, r.Id);
                U16(b, (ushort)r.Property);
                U16(b, (ushort)r.Value.Type);
                EncodeValue(b, r.Value);
                break;
            case InsertRecord r:
                opcode = 3;
                if (r.Parent == 0 || r.Child == 0) throw new ProtocolException("Insert IDs must be nonzero.");
                U64(b, r.Parent);
                U64(b, r.Child);
                U32(b, r.Index);
                break;
            case DeleteSubtreeRecord r:
                opcode = 4;
                NonzeroId(b, r.Id);
                break;
            case SetRootRecord r:
                opcode = 5;
                NonzeroId(b, r.Id);
                break;
            case MoveRecord r:
                opcode = 6;
                NonzeroId(b, r.Child);
                U32(b, r.Index);
                break;
            default: throw new ProtocolException("Unknown batch record.");
        }

        return (opcode, [.. b]);
    }

    private static (ushort Opcode, byte[] Body) EncodeEventRecord(EventRecord record)
    {
        var b = new List<byte>();
        ushort opcode;
        switch (record)
        {
            case ReadyRecord:
                opcode = 0x100;
                break;
            case WakeRecord:
                opcode = 0x104;
                break;
            case CloseRequestedRecord:
                opcode = 0x105;
                break;
            case ClosedRecord:
                opcode = 0x106;
                break;
            case AckRecord r:
                opcode = 0x101;
                if (r.BatchSequence == 0) throw new ProtocolException("ACK batch sequence must be nonzero.");
                U64(b, r.BatchSequence);
                break;
            case RejectRecord r:
                opcode = 0x102;
                if (r.BatchSequence == 0 || r.Status >= 0)
                    throw new ProtocolException("Reject requires a nonzero batch sequence and negative status.");
                U64(b, r.BatchSequence);
                I32(b, r.Status);
                String(b, r.Message);
                break;
            case ClickRecord r:
                opcode = 0x103;
                NonzeroId(b, r.WidgetId);
                break;
            case TextChangedRecord r:
                opcode = 0x108;
                NonzeroId(b, r.WidgetId);
                ValidateSingleLine(r.Text);
                String(b, r.Text);
                break;
            case EditorTextChangedRecord r:
                opcode = 0x10E;
                NonzeroId(b, r.WidgetId);
                String(b, r.Text);
                break;
            case ColorChangedRecord r:
                opcode = 0x110;
                NonzeroId(b, r.WidgetId);
                EncodeColor(b, r.Color);
                break;
            case ToastDismissedRecord r:
                opcode = 0x10F;
                NonzeroId(b, r.WidgetId);
                NonzeroId(b, r.ToastId);
                break;
            case DragStateChangedRecord r:
                opcode = 0x11A;
                NonzeroId(b, r.WidgetId);
                U16(b, ValidateDragPhase(r.Phase));
                break;
            case TextDroppedRecord r:
                opcode = 0x11B;
                NonzeroId(b, r.WidgetId);
                String(b, r.Text);
                break;
            case ReorderRequestedRecord r:
                opcode = 0x11C;
                NonzeroId(b, r.WidgetId);
                EncodeChildOrder(b, r.ChildOrder);
                break;
            case SliderChangedRecord r:
                opcode = 0x10A;
                NonzeroId(b, r.WidgetId);
                ValidatePropertyValue(PropertyId.SliderValue, r.Value);
                U32(b, BitConverter.SingleToUInt32Bits(r.Value));
                break;
            case PaneResizedRecord r:
                opcode = 0x114;
                NonzeroId(b, r.WidgetId);
                ValidatePropertyValue(PropertyId.PaneRatio, r.Ratio);
                U32(b, BitConverter.SingleToUInt32Bits(r.Ratio));
                break;
            case RectangleChangedRecord r:
                opcode = 0x115;
                NonzeroId(b, r.WidgetId);
                ValidateBounds(r);
                U32(b, BitConverter.SingleToUInt32Bits(r.X));
                U32(b, BitConverter.SingleToUInt32Bits(r.Y));
                U32(b, BitConverter.SingleToUInt32Bits(r.Width));
                U32(b, BitConverter.SingleToUInt32Bits(r.Height));
                break;
            case SelectionChangedRecord r:
                opcode = 0x10B;
                NonzeroId(b, r.WidgetId);
                NonzeroId(b, r.ItemId);
                break;
            case MenuInvokedRecord r:
                opcode = 0x10D;
                NonzeroId(b, r.WidgetId);
                NonzeroId(b, r.CommandId);
                break;
            case CalendarDateChangedRecord r:
                opcode = 0x10C;
                NonzeroId(b, r.WidgetId);
                EncodeDate(b, new CalendarDateValue(r.Date));
                break;
            case CheckedChangedRecord r:
                opcode = 0x109;
                NonzeroId(b, r.WidgetId);
                b.Add(r.IsChecked ? (byte)1 : (byte)0);
                break;
            case FatalRecord r:
                opcode = 0x107;
                I32(b, r.Status);
                String(b, r.Message);
                break;
            default: throw new ProtocolException("Unknown event record.");
        }

        return (opcode, [.. b]);
    }

    private static BatchRecord DecodeOperation(ushort opcode, ReadOnlySpan<byte> body)
    {
        var c = new Cursor(body);
        BatchRecord record = opcode switch
        {
            1 => new CreateRecord(c.NonzeroU64(), c.ReadWidgetKind()),
            2 => DecodeSet(ref c),
            3 => new InsertRecord(c.NonzeroU64(), c.NonzeroU64(), c.U32()),
            4 => new DeleteSubtreeRecord(c.NonzeroU64()),
            5 => new SetRootRecord(c.NonzeroU64()),
            6 => new MoveRecord(c.NonzeroU64(), c.U32()),
            _ => throw new ProtocolException("Unknown batch opcode.")
        };
        c.RequireEnd();
        if (record is SetRecord set) ValidatePropertyValue(set.Property, set.Value);
        return record;
    }

    private static EventRecord DecodeEventRecord(ushort opcode, ReadOnlySpan<byte> body)
    {
        var c = new Cursor(body);
        EventRecord record = opcode switch
        {
            0x100 => ReadyRecord.Instance,
            0x101 => new AckRecord(c.NonzeroU64()),
            0x102 => DecodeReject(ref c),
            0x103 => new ClickRecord(c.NonzeroU64()),
            0x104 => WakeRecord.Instance,
            0x105 => CloseRequestedRecord.Instance,
            0x106 => ClosedRecord.Instance,
            0x107 => new FatalRecord(c.I32(), c.String()),
            0x108 => new TextChangedRecord(c.NonzeroU64(), c.SingleLine()),
            0x10A => DecodeSliderChanged(ref c),
            0x114 => DecodePaneResized(ref c),
            0x115 => DecodeRectangleChanged(ref c),
            0x10B => new SelectionChangedRecord(c.NonzeroU64(), c.NonzeroU64()),
            0x10C => new CalendarDateChangedRecord(c.NonzeroU64(), c.CalendarDate().Value),
            0x10D => new MenuInvokedRecord(c.NonzeroU64(), c.NonzeroU64()),
            0x10E => new EditorTextChangedRecord(c.NonzeroU64(), c.String()),
            0x110 => new ColorChangedRecord(c.NonzeroU64(), c.Color()),
            0x10F => new ToastDismissedRecord(c.NonzeroU64(), c.NonzeroU64()),
            0x11A => new DragStateChangedRecord(c.NonzeroU64(), ValidateDragPhase(c.U16())),
            0x11B => new TextDroppedRecord(c.NonzeroU64(), c.String()),
            0x11C => new ReorderRequestedRecord(c.NonzeroU64(), c.ChildOrder()),
            0x109 => new CheckedChangedRecord(c.NonzeroU64(), c.Bool()),
            _ => throw new ProtocolException("Unknown event opcode.")
        };
        c.RequireEnd();
        return record;
    }

    private static ushort ValidateDragPhase(ushort phase)
    {
        if (phase is < 1 or > 3)
            throw new ProtocolException("Unknown drag phase.");
        return phase;
    }

    private static void EncodeChildOrder(List<byte> buffer, IReadOnlyList<ulong> order)
    {
        if (order is null || order.Count is < 2 or > MaxReorderChildren)
            throw new ProtocolException("Invalid reorder count.");
        var unique = new HashSet<ulong>();
        U16(buffer, (ushort)order.Count);
        foreach (var id in order)
        {
            if (!unique.Add(id))
                throw new ProtocolException("Reorder IDs must be unique.");
            NonzeroId(buffer, id);
        }
    }

    private static SetRecord DecodeSet(ref Cursor c)
    {
        var id = c.NonzeroU64();
        var property = c.ReadProperty();
        var type = c.ReadValueType();
        ProtocolValue value = type switch
        {
            ValueType.String => c.String(),
            ValueType.Bool => c.Bool(),
            ValueType.Float32 => c.Float32(),
            ValueType.Enum16 => c.U16(),
            ValueType.Selection => c.Selection(),
            ValueType.Drawing => c.Drawing(),
            ValueType.Date => c.CalendarDate(),
            ValueType.RgbColor => new RgbColorValue(c.Color()),
            ValueType.Toast => new ToastValue(c.U64(), c.String()),
            ValueType.GroupedSelection => c.SelectionGroups(),
            ValueType.Menu => c.Menu(),
            ValueType.Table => c.Table(),
            _ => throw new ProtocolException("Unknown value type.")
        };
        return new SetRecord(id, property, value);
    }

    private static SliderChangedRecord DecodeSliderChanged(ref Cursor c)
    {
        var id = c.NonzeroU64();
        var value = BitConverter.UInt32BitsToSingle(c.U32());
        ValidatePropertyValue(PropertyId.SliderValue, value);
        return new SliderChangedRecord(id, value);
    }

    private static PaneResizedRecord DecodePaneResized(ref Cursor c)
    {
        var id = c.NonzeroU64();
        var ratio = BitConverter.UInt32BitsToSingle(c.U32());
        ValidatePropertyValue(PropertyId.PaneRatio, ratio);
        return new PaneResizedRecord(id, ratio);
    }

    private static RectangleChangedRecord DecodeRectangleChanged(ref Cursor c)
    {
        var record = new RectangleChangedRecord(c.NonzeroU64(),
            BitConverter.UInt32BitsToSingle(c.U32()), BitConverter.UInt32BitsToSingle(c.U32()),
            BitConverter.UInt32BitsToSingle(c.U32()), BitConverter.UInt32BitsToSingle(c.U32()));
        ValidateBounds(record);
        return record;
    }

    private static void ValidateBounds(RectangleChangedRecord record)
    {
        if (!float.IsFinite(record.X) || !float.IsFinite(record.Y) ||
            !float.IsFinite(record.Width) || record.Width < 0 ||
            !float.IsFinite(record.Height) || record.Height < 0)
            throw new ProtocolException("Invalid rectangle bounds.");
    }

    private static RejectRecord DecodeReject(ref Cursor c)
    {
        var sequence = c.NonzeroU64();
        var status = c.I32();
        if (status >= 0)
            throw new ProtocolException("Reject requires a negative status.");
        return new RejectRecord(sequence, status, c.String());
    }

    private static void ValidatePropertyValue(PropertyId property, ProtocolValue value)
    {
        var expected = property switch
        {
            PropertyId.Title or PropertyId.Text or PropertyId.InitialText or PropertyId.Placeholder
                or PropertyId.IconName or PropertyId.ImageSource or PropertyId.ShowMoreText
                or PropertyId.ShowLessText or PropertyId.ClearAllText or PropertyId.EditorText
                or PropertyId.DragText => ValueType.String,
            PropertyId.Width or PropertyId.Height or PropertyId.Spacing or PropertyId.Padding or PropertyId.FontSize
                or PropertyId.Progress or PropertyId.SliderValue or PropertyId.AspectRatio or PropertyId.Breakpoint
                or PropertyId.MaxWidth or PropertyId.MaxHeight or PropertyId.PaneRatio => ValueType.Float32,
            PropertyId.IsEnabled or PropertyId.IsChecked or PropertyId.IsModal => ValueType.Bool,
            PropertyId.Orientation or PropertyId.GridColumns or PropertyId.ThemeLayer or PropertyId.DialogActions =>
                ValueType.Enum16,
            PropertyId.SelectionState => ValueType.Selection,
            PropertyId.Drawing => ValueType.Drawing,
            PropertyId.CalendarDate => ValueType.Date,
            PropertyId.Color => ValueType.RgbColor,
            PropertyId.ToastState => ValueType.Toast,
            PropertyId.SelectionGroups => ValueType.GroupedSelection,
            PropertyId.MenuItems => ValueType.Menu,
            PropertyId.TableState => ValueType.Table,
            _ => throw new ProtocolException("Unknown property.")
        };
        if (value.Type != expected) throw new ProtocolException("Property value type mismatch.");
        switch (value)
        {
            case string text when property is PropertyId.InitialText or PropertyId.Placeholder:
                ValidateSingleLine(text);
                break;
            case string: break;
            case float f:
                if (!float.IsFinite(f)) throw new ProtocolException("Float must be finite.");
                var valid = property switch
                {
                    PropertyId.Width or PropertyId.Height or PropertyId.AspectRatio or PropertyId.Breakpoint
                        or PropertyId.MaxWidth or PropertyId.MaxHeight => f is > 0 and <= 32768,
                    PropertyId.Progress or PropertyId.SliderValue or PropertyId.PaneRatio => f is >= 0 and <= 1,
                    PropertyId.FontSize => f is > 0 and <= 512,
                    _ => f is >= 0 and <= 4096
                };
                if (!valid) throw new ProtocolException("Float is outside the property range.");
                break;
            case ushort e when property == PropertyId.Orientation && e <= 1: break;
            case ushort e when property == PropertyId.GridColumns && e is >= 1 and <= 10000: break;
            case ushort e when property == PropertyId.ThemeLayer && e <= 2: break;
            case ushort e when property == PropertyId.DialogActions && e <= 3: break;
            case bool: break;
            case SelectionValue: break;
            case SelectionGroupsValue: break;
            case MenuValue: break;
            case TableValue: break;
            case DrawingValue: break;
            case CalendarDateValue: break;
            case RgbColorValue:
            case ToastValue: break;
            default: throw new ProtocolException("Invalid property value.");
        }
    }

    private static void EncodeValue(List<byte> b, ProtocolValue value)
    {
        switch (value)
        {
            case string s: String(b, s); break;
            case bool v: b.Add(v ? (byte)1 : (byte)0); break;
            case float v: U32(b, BitConverter.SingleToUInt32Bits(v)); break;
            case ushort v: U16(b, v); break;
            case SelectionValue selection:
                U64(b, selection.SelectedId);
                U32(b, (uint)selection.Items.Count);
                foreach (var item in selection.Items)
                {
                    U64(b, item.Id);
                    String(b, item.Text);
                }

                break;
            case SelectionGroupsValue layout:
                U16(b, (ushort)layout.Groups.Count);
                foreach (var group in layout.Groups)
                {
                    U16(b, group.ItemCount);
                    String(b, group.Title);
                }

                break;
            case DrawingValue drawing: EncodeDrawing(b, drawing); break;
            case TableValue table: EncodeTable(b, table); break;
            case MenuValue menu:
                U16(b, (ushort)menu.Items.Count);
                foreach (var item in menu.Items)
                {
                    U64(b, item.Id);
                    U64(b, item.ParentId);
                    b.Add((byte)item.Kind);
                    b.Add(item.IsEnabled ? (byte)1 : (byte)0);
                    String(b, item.Label);
                }

                break;
            case CalendarDateValue date: EncodeDate(b, date); break;
            case RgbColorValue color:
                EncodeColor(b, color.Color);
                break;
            case ToastValue toast:
                U64(b, toast.Id);
                String(b, toast.Text);
                break;
            default: throw new ProtocolException("Unknown value type.");
        }
    }

    private static void EncodeColor(List<byte> bytes, RgbColor color)
    {
        bytes.Add(color.Red);
        bytes.Add(color.Green);
        bytes.Add(color.Blue);
    }

    private static void EncodeDate(List<byte> bytes, CalendarDateValue date)
    {
        U16(bytes, (ushort)date.Value.Year);
        bytes.Add((byte)date.Value.Month);
        bytes.Add((byte)date.Value.Day);
    }

    private static void ValidateSingleLine(string value)
    {
        if (value.AsSpan().ContainsAny('\r', '\n'))
            throw new ProtocolException("TextBox strings must fit on one line.");
    }

    private static int StringByteCount(string value)
    {
        if (value.Contains('\0')) throw new ProtocolException("Strings cannot contain NUL.");
        int length;
        try
        {
            length = StrictUtf8.GetByteCount(value);
        }
        catch (EncoderFallbackException e)
        {
            throw new ProtocolException($"Invalid Unicode string: {e.Message}");
        }

        if (length > MaxStringBytes) throw new ProtocolException("String exceeds the 16 KiB UTF-8 limit.");
        return length;
    }

    internal static int SelectionLabelByteCount(string value)
    {
        var length = StringByteCount(value);
        if (value.AsSpan().ContainsAny('\r', '\n'))
            throw new ProtocolException("Selection labels must fit on one line.");
        return length;
    }

    private static void String(List<byte> b, string value)
    {
        var count = StringByteCount(value);
        U32(b, checked((uint)count));
        StrictUtf8.GetBytes(value, Append(b, count));
    }

    private static void NonzeroId(List<byte> bytes, ulong id)
    {
        if (id == 0)
            throw new ProtocolException("ID must be nonzero.");
        U64(bytes, id);
    }

    private static Span<byte> Append(List<byte> bytes, int length)
    {
        var start = bytes.Count;
        CollectionsMarshal.SetCount(bytes, checked(start + length));
        return CollectionsMarshal.AsSpan(bytes)[start..];
    }

    private static void U16(List<byte> bytes, ushort value)
    {
        BinaryPrimitives.WriteUInt16LittleEndian(Append(bytes, 2), value);
    }

    private static void U32(List<byte> bytes, uint value)
    {
        BinaryPrimitives.WriteUInt32LittleEndian(Append(bytes, 4), value);
    }

    private static void U64(List<byte> bytes, ulong value)
    {
        BinaryPrimitives.WriteUInt64LittleEndian(Append(bytes, 8), value);
    }

    private static void I32(List<byte> bytes, int value)
    {
        BinaryPrimitives.WriteInt32LittleEndian(Append(bytes, 4), value);
    }

    private static ushort ReadU16(ReadOnlySpan<byte> s, int o)
    {
        return BinaryPrimitives.ReadUInt16LittleEndian(s.Slice(o, 2));
    }

    private static uint ReadU32(ReadOnlySpan<byte> s, int o)
    {
        return BinaryPrimitives.ReadUInt32LittleEndian(s.Slice(o, 4));
    }

    private static ulong ReadU64(ReadOnlySpan<byte> s, int o)
    {
        return BinaryPrimitives.ReadUInt64LittleEndian(s.Slice(o, 8));
    }

    private ref partial struct Cursor(ReadOnlySpan<byte> source)
    {
        private readonly ReadOnlySpan<byte> data = source;
        private int offset;

        public ReadOnlySpan<byte> RecordBody(out ushort opcode)
        {
            opcode = U16();
            if (U16() != 0) throw new ProtocolException("Record flags must be zero.");
            var length = U32();
            if (length > (uint)(data.Length - offset))
                throw new ProtocolException("Truncated record body.");
            return Take((int)length);
        }

        private ReadOnlySpan<byte> Take(int length)
        {
            if (length > data.Length - offset)
                throw new ProtocolException("Truncated record body.");
            var bytes = data.Slice(offset, length);
            offset += length;
            return bytes;
        }

        public ushort U16()
        {
            return BinaryPrimitives.ReadUInt16LittleEndian(Take(2));
        }

        public uint U32()
        {
            return BinaryPrimitives.ReadUInt32LittleEndian(Take(4));
        }

        public ulong U64()
        {
            return BinaryPrimitives.ReadUInt64LittleEndian(Take(8));
        }

        public int I32()
        {
            return BinaryPrimitives.ReadInt32LittleEndian(Take(4));
        }

        public ulong NonzeroU64()
        {
            var value = U64();
            if (value == 0)
                throw new ProtocolException("ID must be nonzero.");
            return value;
        }

        public ulong[] ChildOrder()
        {
            int count = U16();
            if (count is < 2 or > MaxReorderChildren)
                throw new ProtocolException("Invalid reorder count.");
            var childIds = new Cursor(Take(count * sizeof(ulong)));
            var order = new ulong[count];
            var unique = new HashSet<ulong>();
            for (var i = 0; i < order.Length; i++)
            {
                var id = childIds.NonzeroU64();
                if (!unique.Add(id))
                    throw new ProtocolException("Reorder IDs must be unique.");
                order[i] = id;
            }

            return order;
        }

        public WidgetKind ReadWidgetKind()
        {
            var value = (WidgetKind)U16();
            if (!ControlIds.IsKnown(value))
                throw new ProtocolException("Unknown widget kind.");
            return value;
        }

        public PropertyId ReadProperty()
        {
            var value = (PropertyId)U16();
            if (!ControlIds.IsKnown(value))
                throw new ProtocolException("Unknown property.");
            return value;
        }

        public ValueType ReadValueType()
        {
            return (ValueType)U16();
        }

        public RgbColor Color()
        {
            var bytes = Take(3);
            return new RgbColor(bytes[0], bytes[1], bytes[2]);
        }

        public bool Bool()
        {
            return Take(1)[0] switch
            {
                0 => false,
                1 => true,
                _ => throw new ProtocolException("Bool must be 0 or 1.")
            };
        }

        public float Float32()
        {
            return BitConverter.UInt32BitsToSingle(U32());
        }

        public CalendarDateValue CalendarDate()
        {
            int year = U16();
            var monthDay = Take(2);
            try
            {
                return new CalendarDateValue(new DateOnly(year, monthDay[0], monthDay[1]));
            }
            catch (ArgumentOutOfRangeException)
            {
                throw new ProtocolException("Invalid calendar date.");
            }
        }

        public string String()
        {
            var length = U32();
            if (length > MaxStringBytes)
                throw new ProtocolException("String exceeds the 16 KiB UTF-8 limit.");
            var bytes = Take((int)length);
            if (bytes.Contains((byte)0))
                throw new ProtocolException("Strings cannot contain NUL.");
            try
            {
                return StrictUtf8.GetString(bytes);
            }
            catch (DecoderFallbackException)
            {
                throw new ProtocolException("String is not valid UTF-8.");
            }
        }

        public string SingleLine()
        {
            var text = String();
            ValidateSingleLine(text);
            return text;
        }

        public SelectionValue Selection()
        {
            if (data.Length - offset > SelectionValue.MaxPayloadBytes)
                throw new ProtocolException("Selection list exceeds the 64 KiB payload limit.");
            var selectedId = U64();
            var count = U32();
            if (count > SelectionValue.MaxItems || count > (data.Length - offset) / 12)
                throw new ProtocolException("Invalid selection item count.");
            var items = new SelectionItem[count];
            for (var i = 0; i < items.Length; i++)
                items[i] = new SelectionItem(NonzeroU64(), String());
            return new SelectionValue(items.AsEnumerable(), selectedId);
        }

        public SelectionGroupsValue SelectionGroups()
        {
            if (data.Length - offset > SelectionGroupsValue.MaxPayloadBytes)
                throw new ProtocolException("Selection layout exceeds the 16 KiB payload limit.");
            var count = U16();
            if (count > SelectionGroupsValue.MaxGroups || count > (data.Length - offset) / 6)
                throw new ProtocolException("Invalid selection group count.");
            var groups = new SelectionGroupInfo[count];
            for (var i = 0; i < groups.Length; i++)
                groups[i] = new SelectionGroupInfo(U16(), String());
            return new SelectionGroupsValue(groups);
        }

        public bool AtEnd => offset == data.Length;

        public void RequireEnd()
        {
            if (offset != data.Length)
                throw new ProtocolException("Record has trailing bytes.");
        }
    }
}