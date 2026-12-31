using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Window : Control
{
    private Control? content;
    private Control? contextDrawer;
    internal override WidgetKind Kind => WidgetKind.Window;

    internal override IEnumerable<Control> ChildrenInOrder
    {
        get
        {
            if (content is { } main)
                yield return main;
            if (contextDrawer is { } drawer)
                yield return drawer;
        }
    }

    public required string Id { get; init; }

    public string Title
    {
        get => String(PropertyId.Title);
        set => SetString(PropertyId.Title, value);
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

    public Control? Content
    {
        get => content;
        set
        {
            if (value is ContextDrawer)
                throw new ArgumentException("Use the Window.ContextDrawer slot for a ContextDrawer.", nameof(value));
            SetContent(ref content, value);
        }
    }

    public ContextDrawer? ContextDrawer
    {
        get => (ContextDrawer?)contextDrawer;
        set => SetContent(ref contextDrawer, value);
    }

    public event EventHandler? Opened;
    public event EventHandler? CloseRequested;
    public event EventHandler? Closed;

    internal void NotifyOpened()
    {
        Opened?.Invoke(this, EventArgs.Empty);
    }

    internal void NotifyCloseRequested()
    {
        CloseRequested?.Invoke(this, EventArgs.Empty);
    }

    internal void NotifyClosed()
    {
        Closed?.Invoke(this, EventArgs.Empty);
    }
}