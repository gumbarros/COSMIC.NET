using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class TextBox : Control
{
    private Action<string>? onTextChanged;

    public TextBox()
    {
    }

    public TextBox(string text)
    {
        Text = text;
    }

    internal override WidgetKind Kind => WidgetKind.TextBox;

    public string Text
    {
        get => String(PropertyId.InitialText);
        set
        {
            VerifyAccess();
            if (IsAttached)
                throw new InvalidOperationException("Text can be assigned before the TextBox is attached.");
            SetSingleLine(PropertyId.InitialText, value);
        }
    }

    public string Placeholder
    {
        get => String(PropertyId.Placeholder);
        set => SetSingleLine(PropertyId.Placeholder, value);
    }

    public Action<string>? OnTextChanged
    {
        get => onTextChanged;
        set
        {
            VerifyAccess();
            onTextChanged = value;
        }
    }

    internal void ApplyEdit(string text)
    {
        if (Text == text)
            return;
        SetSingleLine(PropertyId.InitialText, text);
        onTextChanged?.Invoke(text);
    }

    private void SetSingleLine(PropertyId property, string value)
    {
        ArgumentNullException.ThrowIfNull(value);
        if (value.AsSpan().ContainsAny('\r', '\n'))
            throw new ArgumentException("TextBox strings must fit on one line.", nameof(value));
        SetString(property, value);
    }
}