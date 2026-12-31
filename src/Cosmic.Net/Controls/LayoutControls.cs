using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Rule : Control
{
    internal override WidgetKind Kind => WidgetKind.Rule;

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
}

public sealed class Container : Control
{
    private Control? content;
    internal override WidgetKind Kind => WidgetKind.Container;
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
}

public sealed class AspectRatio : Control
{
    private Control? content;
    internal override WidgetKind Kind => WidgetKind.AspectRatio;
    internal override IEnumerable<Control> ChildrenInOrder => content is null ? [] : [content];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }

    public float Ratio
    {
        get => Number(PropertyId.AspectRatio) ?? 1;
        set => SetNumber(PropertyId.AspectRatio, value, 32768, false);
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
}

public sealed class WrapPanel : Control
{
    public WrapPanel()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.WrapPanel;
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

    public float Spacing
    {
        get => Number(PropertyId.Spacing) ?? 0;
        set => SetNumber(PropertyId.Spacing, value, 4096, true);
    }

    public float Padding
    {
        get => Number(PropertyId.Padding) ?? 0;
        set => SetNumber(PropertyId.Padding, value, 4096, true);
    }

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
}

public sealed class Grid : Control
{
    public Grid()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.Grid;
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

    public int Columns
    {
        get => Properties.TryGetValue(PropertyId.GridColumns, out var value) && value is ushort columns
            ? columns
            : 1;
        set
        {
            if (value is < 1 or > 10_000)
                throw new ArgumentOutOfRangeException(nameof(value));
            Set(PropertyId.GridColumns, (ushort)value);
        }
    }
}

public sealed class MenuColumn : Control
{
    public MenuColumn()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.MenuColumn;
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
}

public sealed class FlexRow : Control
{
    public FlexRow()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.FlexRow;
    internal override IEnumerable<Control> ChildrenInOrder => Children;

    public StackPanel.ControlCollection Children { get; }

    public float? Width
    {
        get => Number(PropertyId.Width);
        set => SetNumber(PropertyId.Width, value, 32768, false);
    }

    public float Padding
    {
        get => Number(PropertyId.Padding) ?? 0;
        set => SetNumber(PropertyId.Padding, value, 4096, true);
    }
}

public enum ThemeLayer : ushort
{
    Background,
    Primary,
    Secondary
}

public sealed class LayerContainer : Control
{
    private Control? content;
    internal override WidgetKind Kind => WidgetKind.LayerContainer;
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

    public ThemeLayer Layer
    {
        get => Properties.TryGetValue(PropertyId.ThemeLayer, out var value) && value is ushort layer
            ? (ThemeLayer)layer
            : ThemeLayer.Background;
        set
        {
            if (value is not (ThemeLayer.Background or ThemeLayer.Primary or ThemeLayer.Secondary))
                throw new ArgumentOutOfRangeException(nameof(value));
            Set(PropertyId.ThemeLayer, (ushort)value);
        }
    }
}

public sealed class Responsive : Control
{
    private Control? compact;
    private Control? wide;

    public Responsive(Control compact, Control wide)
    {
        ValidateChild(compact);
        ValidateChild(wide);
        if (ReferenceEquals(compact, wide))
            throw new InvalidOperationException("Responsive content must use distinct controls for each slot.");

        this.compact = compact;
        this.wide = wide;
        Adopt(compact);
        Adopt(wide);
    }

    internal override WidgetKind Kind => WidgetKind.Responsive;
    internal override IEnumerable<Control> ChildrenInOrder => [Compact, Wide];

    public Control Compact
    {
        get => compact!;
        set
        {
            ArgumentNullException.ThrowIfNull(value);
            SetContent(ref compact, value);
        }
    }

    public Control Wide
    {
        get => wide!;
        set
        {
            ArgumentNullException.ThrowIfNull(value);
            SetContent(ref wide, value);
        }
    }

    public float Breakpoint
    {
        get => Number(PropertyId.Breakpoint) ?? 600;
        set => SetNumber(PropertyId.Breakpoint, value, 32768, false);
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
}

public sealed class Autosize : Control
{
    private Control? content;
    internal override WidgetKind Kind => WidgetKind.Autosize;
    internal override IEnumerable<Control> ChildrenInOrder => content is null ? [] : [content];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }

    public float MaxWidth
    {
        get => Number(PropertyId.MaxWidth) ?? 32768;
        set => SetNumber(PropertyId.MaxWidth, value, 32768, false);
    }

    public float MaxHeight
    {
        get => Number(PropertyId.MaxHeight) ?? 32768;
        set => SetNumber(PropertyId.MaxHeight, value, 32768, false);
    }
}

public sealed class Cards : Control, ICheckable
{
    private Action<bool>? onExpandedChanged;
    private Action? onClearRequested;

    public Cards()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.Cards;
    internal override IEnumerable<Control> ChildrenInOrder => Children;

    public StackPanel.ControlCollection Children { get; }

    public float? Width
    {
        get => Number(PropertyId.Width);
        set => SetNumber(PropertyId.Width, value, 32768, false);
    }

    public bool IsExpanded
    {
        get => Boolean(PropertyId.IsChecked);
        set => Set(PropertyId.IsChecked, value);
    }

    public string ShowMoreText
    {
        get => Label(PropertyId.ShowMoreText, "Show more");
        set => SetString(PropertyId.ShowMoreText, value);
    }

    public string ShowLessText
    {
        get => Label(PropertyId.ShowLessText, "Show less");
        set => SetString(PropertyId.ShowLessText, value);
    }

    public string ClearAllText
    {
        get => Label(PropertyId.ClearAllText, "Clear all");
        set => SetString(PropertyId.ClearAllText, value);
    }

    public Action<bool>? OnExpandedChanged
    {
        get => onExpandedChanged;
        set
        {
            VerifyAccess();
            onExpandedChanged = value;
        }
    }

    public Action? OnClearRequested
    {
        get => onClearRequested;
        set
        {
            VerifyAccess();
            onClearRequested = value;
        }
    }

    void ICheckable.ApplyCheckedChange(bool value)
    {
        IsExpanded = value;
        onExpandedChanged?.Invoke(value);
    }

    internal void ClearRequested()
    {
        onClearRequested?.Invoke();
    }

    private string Label(PropertyId property, string defaultText)
    {
        return String(property) is { Length: > 0 } text ? text : defaultText;
    }
}