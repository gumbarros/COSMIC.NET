using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class WaylandTooltip : Control
{
    private Control? content;

    internal override WidgetKind Kind => WidgetKind.WaylandTooltip;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public string Text
    {
        get => String(PropertyId.Text);
        set => SetString(PropertyId.Text, value);
    }

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }
}