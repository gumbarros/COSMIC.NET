using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class ImageViewer : Control
{
    internal override WidgetKind Kind => WidgetKind.ImageViewer;

    public string Source
    {
        get => String(PropertyId.ImageSource);
        set => SetString(PropertyId.ImageSource, value);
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