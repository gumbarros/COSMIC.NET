using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class TextBlock : Control
{
    public TextBlock()
    {
    }

    public TextBlock(string text)
    {
        Text = text;
    }

    internal override WidgetKind Kind => WidgetKind.TextBlock;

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
}