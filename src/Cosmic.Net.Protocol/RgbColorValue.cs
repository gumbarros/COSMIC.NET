namespace Cosmic.Net.Protocol;

public readonly record struct RgbColor(byte Red, byte Green, byte Blue);
public sealed record RgbColorValue(RgbColor Color) : ProtocolValue(ValueType.RgbColor);
