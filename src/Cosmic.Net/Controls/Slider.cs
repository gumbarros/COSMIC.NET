using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Slider : Control, ISliderValue
{
    internal override WidgetKind Kind => WidgetKind.Slider;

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