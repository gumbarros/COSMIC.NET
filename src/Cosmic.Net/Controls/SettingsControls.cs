using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class ListColumn : Control
{
    public ListColumn()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.ListColumn;
    internal override IEnumerable<Control> ChildrenInOrder => Children;

    public StackPanel.ControlCollection Children { get; }
}

public sealed class SettingsSection : Control
{
    public SettingsSection()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.SettingsSection;
    internal override IEnumerable<Control> ChildrenInOrder => Children;

    public string Title
    {
        get => String(PropertyId.Title);
        set => SetString(PropertyId.Title, value);
    }

    public StackPanel.ControlCollection Children { get; }
}

public sealed class IdContainer : Control
{
    private Control? content;

    internal override WidgetKind Kind => WidgetKind.IdContainer;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }
}