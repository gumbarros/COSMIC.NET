using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class TextEditor : Control
{
    private Action<string>? onTextChanged;

    internal override WidgetKind Kind => WidgetKind.TextEditor;

    public string Text
    {
        get => String(PropertyId.EditorText);
        set => SetString(PropertyId.EditorText, value);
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

    public float? FontSize
    {
        get => Number(PropertyId.FontSize);
        set => SetNumber(PropertyId.FontSize, value, 512, false);
    }

    public string Placeholder
    {
        get => String(PropertyId.Placeholder);
        set
        {
            ArgumentNullException.ThrowIfNull(value);
            if (value.AsSpan().ContainsAny('\r', '\n'))
                throw new ArgumentException("The placeholder must fit on one line.", nameof(value));
            SetString(PropertyId.Placeholder, value);
        }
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
        Text = text;
        onTextChanged?.Invoke(text);
    }
}