using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class CheckBox : Control, ICheckable
{
    private Action<bool>? onCheckedChanged;

    public CheckBox()
    {
    }

    public CheckBox(string text)
    {
        Text = text;
    }

    internal override WidgetKind Kind => WidgetKind.CheckBox;

    public string Text
    {
        get => String(PropertyId.Text);
        set => SetString(PropertyId.Text, value);
    }

    public bool IsChecked
    {
        get => Boolean(PropertyId.IsChecked);
        set => Set(PropertyId.IsChecked, value);
    }

    public Action<bool>? OnCheckedChanged
    {
        get => onCheckedChanged;
        set
        {
            VerifyAccess();
            onCheckedChanged = value;
        }
    }

    void ICheckable.ApplyCheckedChange(bool value)
    {
        IsChecked = value;
        onCheckedChanged?.Invoke(value);
    }
}