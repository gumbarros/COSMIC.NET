using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class SelectableText : Control
{
    internal override WidgetKind Kind => WidgetKind.SelectableText;

    public string Text
    {
        get => String(PropertyId.Text);
        set => SetString(PropertyId.Text, value);
    }

    public float? FontSize
    {
        get => Number(PropertyId.FontSize);
        set => SetNumber(PropertyId.FontSize, value, 512, false);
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