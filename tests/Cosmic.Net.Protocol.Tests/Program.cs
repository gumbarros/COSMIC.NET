using System.Text.Json;
using Cosmic.Net.Protocol;

const int HeaderSizeForTest = 32;

if (args.Length != 1)
{
    Console.Error.WriteLine("Usage: Cosmic.Net.Protocol.Tests <vectors.json>");
    return 2;
}

var passed = 0;
using var suite = JsonDocument.Parse(await File.ReadAllTextAsync(args[0]));
var fixtures = suite.RootElement.GetProperty("fixtures");
foreach (var fixture in fixtures.EnumerateArray())
{
    var name = fixture.GetProperty("name").GetString()!;
    var expectedValid = fixture.GetProperty("valid").GetBoolean();
    var bytes = Convert.FromHexString(fixture.GetProperty("hex").GetString()!);
    if (expectedValid)
    {
        var frame = ProtocolCodec.Decode(bytes);
        Equal(bytes, ProtocolCodec.Encode(frame), $"fixture roundtrip {name}");
    }
    else
    {
        Throws(() => ProtocolCodec.Decode(bytes), $"negative fixture {name}");
    }
    for (int offset = 0; offset < bytes.Length; offset++)
    {
        bytes[offset] ^= 0x80;
        CheckMutation(bytes, name);
        bytes[offset] ^= 0x80;
    }
    passed++;
}

var nonzero = new ProtocolFrame(FrameKind.Batch, 1, 0, [new SetRootRecord(1)]);
var encoded = ProtocolCodec.Encode(nonzero);
Equal(encoded, ProtocolCodec.Encode(ProtocolCodec.Decode(encoded)), "encode/decode stable");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 0, 0, [new SetRootRecord(1)])), "zero sequence");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Event, 1, 0, [new WakeRecord(), new ReadyRecord()])), "multiple event records");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [])), "empty batch");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [new SetRecord(1, PropertyId.Width, new Float32Value(0))])), "width lower bound");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [new SetRecord(1, PropertyId.Width, new BoolValue(true))])), "property type mismatch");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [new SetRecord(1, PropertyId.Orientation, new Enum16Value(2))])), "reserved enum");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [new SetRecord(1, PropertyId.Text, new StringValue(new string('x', ProtocolCodec.MaxStringBytes + 1)))])), "oversized string");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [new SetRecord(1, PropertyId.Text, new StringValue("nul\0value"))])), "NUL string");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Event, 1, 0, [new RejectRecord(1, 0, "bad")])), "nonnegative reject status");
Throws(() => ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Event, 1, 0, [new AckRecord(0)])), "zero ACK batch sequence");

var badBool = ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [new SetRecord(1, PropertyId.IsEnabled, new BoolValue(true))]));
badBool[^1] = 2;
Throws(() => ProtocolCodec.Decode(badBool), "invalid bool byte");
var wrongPayloadLength = (byte[])encoded.Clone();
wrongPayloadLength[12]++;
Throws(() => ProtocolCodec.Decode(wrongPayloadLength), "payload length mismatch");
var unknownWidget = ProtocolCodec.Encode(new ProtocolFrame(FrameKind.Batch, 1, 0, [new CreateRecord(1, WidgetKind.Window)]));
unknownWidget[HeaderSizeForTest + 8 + 8] = 0xff;
Throws(() => ProtocolCodec.Decode(unknownWidget), "unknown widget kind");

Console.WriteLine($"Protocol codec checks passed ({passed} shared fixtures plus boundary and mutation checks).");
return 0;

static void CheckMutation(byte[] bytes, string name)
{
    ProtocolFrame frame;
    try
    {
        frame = ProtocolCodec.Decode(bytes);
    }
    catch (ProtocolException)
    {
        return;
    }
    Equal(bytes, ProtocolCodec.Encode(frame), $"mutation roundtrip {name}");
}

static void Throws(Action action, string name)
{
    try { action(); }
    catch (ProtocolException) { return; }
    throw new InvalidOperationException($"Expected protocol rejection: {name}");
}

static void Equal(byte[] expected, byte[] actual, string name)
{
    if (!expected.AsSpan().SequenceEqual(actual))
        throw new InvalidOperationException($"Byte mismatch: {name}");
}

