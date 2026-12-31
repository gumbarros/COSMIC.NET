using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Canvas : Control
{
    internal override WidgetKind Kind => WidgetKind.Canvas;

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

    public IReadOnlyList<DrawingShape> Shapes
    {
        get => Properties.TryGetValue(PropertyId.Drawing, out var value) && value is DrawingValue drawing
            ? drawing.Shapes
            : [];
        set
        {
            VerifyAccess();
            Set(PropertyId.Drawing, new DrawingValue(value));
        }
    }
}