using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class DndSource : Control
{
    private Control? content;

    internal override WidgetKind Kind => WidgetKind.DndSource;
    internal override IEnumerable<Control> ChildrenInOrder => content is null ? [] : [content];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }

    public string Text
    {
        get => String(PropertyId.DragText);
        set => SetString(PropertyId.DragText, value);
    }

    public Action? OnDragStarted { get; set; }
    public Action? OnDragCancelled { get; set; }
    public Action? OnDragFinished { get; set; }

    internal void NotifyDrag(ushort phase)
    {
        switch (phase)
        {
            case 1: OnDragStarted?.Invoke(); break;
            case 2: OnDragCancelled?.Invoke(); break;
            case 3: OnDragFinished?.Invoke(); break;
        }
    }
}

public sealed class DndDestination : Control
{
    private Control? content;

    internal override WidgetKind Kind => WidgetKind.DndDestination;
    internal override IEnumerable<Control> ChildrenInOrder => content is null ? [] : [content];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }

    public Action<string>? OnTextDropped { get; set; }

    internal void NotifyDrop(string text)
    {
        OnTextDropped?.Invoke(text);
    }
}

public sealed class ReorderableFlexRow : Control
{
    public ReorderableFlexRow()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.ReorderableFlexRow;
    internal override IEnumerable<Control> ChildrenInOrder => Children;

    public StackPanel.ControlCollection Children { get; }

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

    public float Padding
    {
        get => Number(PropertyId.Padding) ?? 0;
        set => SetNumber(PropertyId.Padding, value, 4096, true);
    }

    public float Spacing
    {
        get => Number(PropertyId.Spacing) ?? 0;
        set => SetNumber(PropertyId.Spacing, value, 4096, true);
    }

    public Action<IReadOnlyList<Control>>? OnReorderRequested { get; set; }

    internal void NotifyReorder(IReadOnlyList<ulong> childOrder)
    {
        if (OnReorderRequested is not { } notify || childOrder.Count != Children.Count)
            return;

        var byId = Children.ToDictionary(child => child.NodeId);
        var proposed = new List<Control>(childOrder.Count);
        foreach (var id in childOrder)
        {
            if (!byId.Remove(id, out var child))
                return;
            proposed.Add(child);
        }

        if (!proposed.SequenceEqual(Children))
            notify(proposed.AsReadOnly());
    }
}