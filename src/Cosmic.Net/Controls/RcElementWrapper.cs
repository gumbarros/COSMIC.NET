using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class RcElementWrapper : Control
{
    private Control? content;

    internal override WidgetKind Kind => WidgetKind.RcElementWrapper;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }
}