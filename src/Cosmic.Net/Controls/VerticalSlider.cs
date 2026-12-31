using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class VerticalSlider : Control, ISliderValue
{
    internal override WidgetKind Kind => WidgetKind.VerticalSlider;

    public float Value
    {
        get => Number(PropertyId.SliderValue) ?? 0;
        set => SetNumber(PropertyId.SliderValue, value, 1, true);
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

    private Action<float>? onValueChanged;

    public Action<float>? OnValueChanged
    {
        get => onValueChanged;
        set
        {
            VerifyAccess();
            onValueChanged = value;
        }
    }

    void ISliderValue.ApplyValueChange(float value)
    {
        ApplyValueChange(value);
    }

    internal void ApplyValueChange(float value)
    {
        Value = value;
        onValueChanged?.Invoke(value);
    }
}