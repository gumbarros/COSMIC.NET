using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

/// <summary>The logical coordinates of a native widget in its drawing surface.</summary>
public readonly record struct ControlBounds(float X, float Y, float Width, float Height);

/// <summary>A native container that reports the latest rendered bounds.</summary>
public sealed class RectangleTrackingContainer : Control
{
    private Control? content;
    private Action<ControlBounds>? onBoundsChanged;

    internal override WidgetKind Kind => WidgetKind.RectangleTrackingContainer;
    internal override IEnumerable<Control> ChildrenInOrder => content is null ? [] : [content];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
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

    public float Padding
    {
        get => Number(PropertyId.Padding) ?? 0;
        set => SetNumber(PropertyId.Padding, value, 4096, true);
    }

    /// <summary>The last reported bounds for the current attachment, when available.</summary>
    public ControlBounds? Bounds { get; private set; }

    public Action<ControlBounds>? OnBoundsChanged
    {
        get => onBoundsChanged;
        set
        {
            VerifyAccess();
            onBoundsChanged = value;
        }
    }

    internal void ApplyBounds(ControlBounds bounds)
    {
        Bounds = bounds;
        onBoundsChanged?.Invoke(bounds);
    }

    internal override void Detach()
    {
        base.Detach();
        Bounds = null;
    }
}