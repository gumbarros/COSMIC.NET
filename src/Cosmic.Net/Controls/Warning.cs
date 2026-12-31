using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Warning : Control
{
    internal override WidgetKind Kind => WidgetKind.Warning;

    public string Text
    {
        get => String(PropertyId.Text);
        set => SetString(PropertyId.Text, value);
    }

    public required Action OnDismiss
    {
        get => field ?? throw new InvalidOperationException("Warning requires a dismiss handler.");
        set
        {
            VerifyAccess();
            ArgumentNullException.ThrowIfNull(value);
            field = value;
        }
    }

    internal void Dismiss()
    {
        OnDismiss();
    }
}