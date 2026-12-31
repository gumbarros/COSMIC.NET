using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Button : Control
{
    private Action? onClick;

    public Button()
    {
    }

    public Button(string text)
    {
        Text = text;
    }

    internal override WidgetKind Kind => WidgetKind.Button;

    public string Text
    {
        get => String(PropertyId.Text);
        set => SetString(PropertyId.Text, value);
    }

    public bool IsEnabled
    {
        get => !Properties.TryGetValue(PropertyId.IsEnabled, out var value) || value is true;
        set => Set(PropertyId.IsEnabled, value);
    }

    public Action? OnClick
    {
        get => onClick;
        set
        {
            VerifyAccess();
            onClick = value;
        }
    }

    internal void Click()
    {
        onClick?.Invoke();
    }
}