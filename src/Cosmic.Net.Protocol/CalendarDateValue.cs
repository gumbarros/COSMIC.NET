namespace Cosmic.Net.Protocol;

public sealed record CalendarDateValue : ProtocolValue
{
    public const int MaxYear = 9998;

    public CalendarDateValue(DateOnly value) : base(ValueType.Date)
    {
        if (value.Year > MaxYear)
            throw new ProtocolException("Calendar date must be in years 1 through 9998.");
        Value = value;
    }

    public DateOnly Value { get; }
}
