using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Calendar : Control
{
    private Action<DateOnly>? onSelectedDateChanged;

    public Calendar()
    {
        SelectedDate = DateOnly.FromDateTime(DateTime.Today);
    }

    internal override WidgetKind Kind => WidgetKind.Calendar;

    public DateOnly SelectedDate
    {
        get => ((CalendarDateValue)Properties[PropertyId.CalendarDate].Value!).Value;
        set
        {
            if (value.Year > CalendarDateValue.MaxYear)
                throw new ArgumentOutOfRangeException(nameof(value), "Calendar supports years 1 through 9998.");
            Set(PropertyId.CalendarDate, new CalendarDateValue(value));
        }
    }

    public Action<DateOnly>? OnSelectedDateChanged
    {
        get => onSelectedDateChanged;
        set
        {
            VerifyAccess();
            onSelectedDateChanged = value;
        }
    }

    internal void ApplyDateChange(DateOnly date)
    {
        SelectedDate = date;
        onSelectedDateChanged?.Invoke(date);
    }
}