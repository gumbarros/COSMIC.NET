using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Icon : Control
{
    internal override WidgetKind Kind => WidgetKind.Icon;

    public string Name
    {
        get => String(PropertyId.IconName);
        set => SetString(PropertyId.IconName, value);
    }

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