namespace Cosmic.Net.Protocol;

public sealed record ToastValue : ProtocolValue
{
    public ToastValue(ulong id, string text) : base(ValueType.Toast)
    {
        ArgumentNullException.ThrowIfNull(text);
        if ((id == 0) != (text.Length == 0))
            throw new ProtocolException("A toast requires a nonzero ID and nonempty text, or zero and empty text to clear it.");
        Id = id;
        Text = text;
    }

    public ulong Id { get; }
    public string Text { get; }
}
