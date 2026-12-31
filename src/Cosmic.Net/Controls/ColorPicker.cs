using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class ColorPicker : Control
{
    private Action<RgbColor>? onColorChanged;

    internal override WidgetKind Kind => WidgetKind.ColorPicker;

    public RgbColor Color
    {
        get => Properties.TryGetValue(PropertyId.Color, out var value) && value is RgbColorValue color
            ? color.Color
            : default;
        set => Set(PropertyId.Color, new RgbColorValue(value));
    }

    public Action<RgbColor>? OnColorChanged
    {
        get => onColorChanged;
        set
        {
            VerifyAccess();
            onColorChanged = value;
        }
    }

    internal void ApplyColorChange(RgbColor color)
    {
        Color = color;
        onColorChanged?.Invoke(color);
    }
}