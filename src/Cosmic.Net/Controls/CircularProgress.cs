using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class CircularProgress : Control
{
    internal override WidgetKind Kind => WidgetKind.CircularProgress;

    public float Value
    {
        get => Number(PropertyId.Progress) ?? 0;
        set => SetNumber(PropertyId.Progress, value, 1, true);
    }

    public float? Diameter
    {
        get => Number(PropertyId.Width);
        set => SetNumber(PropertyId.Width, value, 32768, false);
    }
}