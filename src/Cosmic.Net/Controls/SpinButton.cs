using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class SpinButton : Control, ISliderValue
{
    private Action<float>? onValueChanged;

    internal override WidgetKind Kind => WidgetKind.SpinButton;

    public float Value
    {
        get => Number(PropertyId.SliderValue) ?? 0;
        set => SetNumber(PropertyId.SliderValue, value, 1, true);
    }

    public Orientation Orientation
    {
        get => Properties.TryGetValue(PropertyId.Orientation, out var value) && value is ushort orientation
            ? (Orientation)orientation
            : Orientation.Horizontal;
        set
        {
            if (value is not (Orientation.Vertical or Orientation.Horizontal))
                throw new ArgumentOutOfRangeException(nameof(value));
            Set(PropertyId.Orientation, (ushort)value);
        }
    }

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
        Value = value;
        onValueChanged?.Invoke(value);
    }
}