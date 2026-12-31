using System.Buffers.Binary;
using System.Text.Json;
using Cosmic.Net.Protocol;

const int headerSizeForTest = 32;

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

    for (var offset = 0; offset < bytes.Length; offset++)
    {
        bytes[offset] ^= 0x80;
        CheckMutation(bytes, name);
        bytes[offset] ^= 0x80;
    }

    passed++;
}

var nonzero = new BatchFrame(1, 0, [new SetRootRecord(1)]);
var encoded = ProtocolCodec.Encode(nonzero);
Equal(encoded, ProtocolCodec.Encode(ProtocolCodec.Decode(encoded)), "encode/decode stable");
if (ProtocolCodec.Decode(encoded) is not BatchFrame
    {
        Operations: [SetRootRecord { Id: 1 }]
    })
    throw new InvalidOperationException("Expected a typed SetRoot batch.");
Throws(() => ProtocolCodec.Encode(new BatchFrame(0, 0, [new SetRootRecord(1)])), "zero sequence");
var wake = ProtocolCodec.Encode(new EventFrame(1, 0, WakeRecord.Instance));
var twoEvents = wake.Concat(wake.Skip(headerSizeForTest)).ToArray();
BinaryPrimitives.WriteUInt32LittleEndian(twoEvents.AsSpan(12), (uint)(twoEvents.Length - headerSizeForTest));
Throws(() => ProtocolCodec.Decode(twoEvents), "multiple event records");
if (ProtocolCodec.Decode(wake) is not EventFrame { Sequence: 1, Event: WakeRecord })
    throw new InvalidOperationException("Expected a typed Wake event frame.");
Throws(() => ProtocolCodec.Encode(new BatchFrame(1, 0, [])), "empty batch");
Throws(() => ProtocolCodec.Encode(default), "empty protocol frame");
Throws(() => ProtocolCodec.Encode(new BatchFrame(1, 0, [default])), "empty operation");
Throws(() => ProtocolCodec.Encode(new EventFrame(1, 0, default)), "empty event");
Throws(() => ProtocolCodec.Encode(new BatchFrame(1, 0,
    [new SetRecord(1, PropertyId.Drawing, default)])), "empty property value");
Throws(() => { }, "empty geometry");
Throws(() => ProtocolCodec.Encode(new BatchFrame(1, 0, [new SetRecord(1, PropertyId.Width, 0f)])), "width lower bound");
Throws(() => ProtocolCodec.Encode(new BatchFrame(1, 0, [new SetRecord(1, PropertyId.Width, true)])),
    "property type mismatch");
Throws(() => ProtocolCodec.Encode(new BatchFrame(1, 0, [new SetRecord(1, PropertyId.Orientation, (ushort)2)])),
    "reserved enum");
Throws(
    () => ProtocolCodec.Encode(new BatchFrame(1, 0,
        [new SetRecord(1, PropertyId.Text, new string('x', ProtocolCodec.MaxStringBytes + 1))])), "oversized string");
Throws(() => ProtocolCodec.Encode(new BatchFrame(1, 0, [new SetRecord(1, PropertyId.Text, "nul\0value")])),
    "NUL string");
Throws(() => ProtocolCodec.Encode(new EventFrame(1, 0, new RejectRecord(1, 0, "bad"))), "nonnegative reject status");
Throws(() => ProtocolCodec.Encode(new EventFrame(1, 0, new AckRecord(0))), "zero ACK batch sequence");

var badBool = ProtocolCodec.Encode(new BatchFrame(1, 0, [new SetRecord(1, PropertyId.IsEnabled, true)]));
badBool[^1] = 2;
Throws(() => ProtocolCodec.Decode(badBool), "invalid bool byte");
var wrongPayloadLength = (byte[])encoded.Clone();
wrongPayloadLength[12]++;
Throws(() => ProtocolCodec.Decode(wrongPayloadLength), "payload length mismatch");
var unknownWidget = ProtocolCodec.Encode(new BatchFrame(1, 0, [new CreateRecord(1, WidgetKind.Window)]));
unknownWidget[headerSizeForTest + 8 + 8] = 0xff;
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
    try
    {
        action();
    }
    catch (ProtocolException)
    {
        return;
    }

    throw new InvalidOperationException($"Expected protocol rejection: {name}");
}

static void Equal(byte[] expected, byte[] actual, string name)
{
    if (!expected.AsSpan().SequenceEqual(actual))
        throw new InvalidOperationException($"Byte mismatch: {name}");
}