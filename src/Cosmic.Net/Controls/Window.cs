using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Window : Control
{
    private Control? content;
    internal override WidgetKind Kind => WidgetKind.Window;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public required string Id { get; init; }
    public string Title { get => String(PropertyId.Title); set => SetString(PropertyId.Title, value); }
    public float? Width { get => Number(PropertyId.Width); set => SetNumber(PropertyId.Width, value, 32768, false); }
    public float? Height { get => Number(PropertyId.Height); set => SetNumber(PropertyId.Height, value, 32768, false); }

    public Control? Content { get => content; set => SetContent(ref content, value); }

    public event EventHandler? Opened;
    public event EventHandler? CloseRequested;
    public event EventHandler? Closed;

    internal void NotifyOpened() => Opened?.Invoke(this, EventArgs.Empty);
    internal void NotifyCloseRequested() => CloseRequested?.Invoke(this, EventArgs.Empty);
    internal void NotifyClosed() => Closed?.Invoke(this, EventArgs.Empty);
}
