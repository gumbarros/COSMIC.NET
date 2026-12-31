using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Lazy : Control
{
    private Control? content;

    internal override WidgetKind Kind => WidgetKind.Lazy;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }
}