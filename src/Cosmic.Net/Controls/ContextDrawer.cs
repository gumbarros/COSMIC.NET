using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class ContextDrawer : Control, ICheckable
{
    private Control? content;
    private Action<bool>? onOpenChanged;

    internal override WidgetKind Kind => WidgetKind.ContextDrawer;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public string Title
    {
        get => String(PropertyId.Title);
        set => SetString(PropertyId.Title, value);
    }

    public bool IsOpen
    {
        get => Boolean(PropertyId.IsChecked);
        set => Set(PropertyId.IsChecked, new BoolValue(value));
    }

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }

    public Action<bool>? OnOpenChanged
    {
        get => onOpenChanged;
        set
        {
            VerifyAccess();
            onOpenChanged = value;
        }
    }

    void ICheckable.ApplyCheckedChange(bool value)
    {
        IsOpen = value;
        onOpenChanged?.Invoke(value);
    }
}