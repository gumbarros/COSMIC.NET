using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Space : Control
{
    internal override WidgetKind Kind => WidgetKind.Space;

    public float? Width
    {
        get => Number(PropertyId.Width);
        set => SetNumber(PropertyId.Width, value, 32768, false);
    }

    public float? Height
    {
        get => Number(PropertyId.Height);
        set => SetNumber(PropertyId.Height, value, 32768, false);
    }
}