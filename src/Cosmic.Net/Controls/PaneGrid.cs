using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

/// <summary>Two native panes separated by a resizable divider.</summary>
public sealed class PaneGrid : Control
{
    private Control? first;
    private Control? second;
    private Action<float>? onRatioChanged;

    public PaneGrid(Control first, Control second)
    {
        ValidateChild(first);
        ValidateChild(second);
        if (ReferenceEquals(first, second))
            throw new InvalidOperationException("The panes must have distinct content.");

        this.first = first;
        this.second = second;
        Adopt(first);
        Adopt(second);
    }

    internal override WidgetKind Kind => WidgetKind.PaneGrid;
    internal override IEnumerable<Control> ChildrenInOrder => [First, Second];

    public Control First
    {
        get => first!;
        set
        {
            ArgumentNullException.ThrowIfNull(value);
            SetContent(ref first, value);
        }
    }

    public Control Second
    {
        get => second!;
        set
        {
            ArgumentNullException.ThrowIfNull(value);
            SetContent(ref second, value);
        }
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

    /// <summary>The order of the panes. Horizontal places the first pane on the left.</summary>
    public Orientation Orientation
    {
        get => Properties.TryGetValue(PropertyId.Orientation, out var value) && value is ushort orientation
            ? (Orientation)orientation
            : Orientation.Horizontal;
        set
        {
            if (value is not (Orientation.Vertical or Orientation.Horizontal))
                throw new ArgumentOutOfRangeException(nameof(value));
            Set(PropertyId.Orientation, (ushort)value);
        }
    }

    /// <summary>The fraction of available space allocated to the first pane.</summary>
    public float Ratio
    {
        get => Number(PropertyId.PaneRatio) ?? 0.5f;
        set => SetNumber(PropertyId.PaneRatio, value, 1, true);
    }

    public Action<float>? OnRatioChanged
    {
        get => onRatioChanged;
        set
        {
            VerifyAccess();
            onRatioChanged = value;
        }
    }

    internal void ApplyResize(float ratio)
    {
        Ratio = ratio;
        onRatioChanged?.Invoke(ratio);
    }
}