using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Popover : Control, ICheckable
{
    private Action<bool>? onOpenChanged;

    public Popover(Control content, Control popup)
    {
        ValidateChild(content);
        ValidateChild(popup);
        if (ReferenceEquals(content, popup))
            throw new ArgumentException("The anchor and popup must be different controls.", nameof(popup));
        Content = content;
        Popup = popup;
    }

    internal override WidgetKind Kind => WidgetKind.Popover;
    internal override IEnumerable<Control> ChildrenInOrder => [Content, Popup];

    public Control Content
    {
        get;
        init
        {
            ArgumentNullException.ThrowIfNull(value);
            SetContent(ref field, value);
        }
    }

    public Control Popup
    {
        get;
        set
        {
            ArgumentNullException.ThrowIfNull(value);
            SetContent(ref field, value);
        }
    }

    public bool IsOpen
    {
        get => Boolean(PropertyId.IsChecked);
        set => Set(PropertyId.IsChecked, value);
    }

    public bool IsModal
    {
        get => Boolean(PropertyId.IsModal);
        set => Set(PropertyId.IsModal, value);
    }

    public Action<bool>? OnOpenChanged
    {
        get => onOpenChanged;
        set
        {
            VerifyAccess();
            onOpenChanged = value;
        }
    }

    void ICheckable.ApplyCheckedChange(bool value)
    {
        IsOpen = value;
        onOpenChanged?.Invoke(value);
    }
}

public sealed class Dialog : Control
{
    private Control? primaryAction;
    private Control? secondaryAction;

    public Dialog()
    {
        Children = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.Dialog;

    internal override IEnumerable<Control> ChildrenInOrder
    {
        get
        {
            foreach (var child in Children)
                yield return child;
            if (secondaryAction is not null)
                yield return secondaryAction;
            if (primaryAction is not null)
                yield return primaryAction;
        }
    }

    public StackPanel.ControlCollection Children { get; }

    public string Title
    {
        get => String(PropertyId.Title);
        set => SetString(PropertyId.Title, value);
    }

    public string Body
    {
        get => String(PropertyId.Text);
        set => SetString(PropertyId.Text, value);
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

    public Control? PrimaryAction
    {
        get => primaryAction;
        set
        {
            SetContent(ref primaryAction, value);
            UpdateActionSlots();
        }
    }

    public Control? SecondaryAction
    {
        get => secondaryAction;
        set
        {
            SetContent(ref secondaryAction, value);
            UpdateActionSlots();
        }
    }

    private void UpdateActionSlots()
    {
        var slots = (ushort)((primaryAction is null ? 0 : 1) | (secondaryAction is null ? 0 : 2));
        Set(PropertyId.DialogActions, slots);
    }
}

public sealed class HeaderBar : Control
{
    public HeaderBar()
    {
        EndItems = new StackPanel.ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.HeaderBar;
    internal override IEnumerable<Control> ChildrenInOrder => EndItems;

    public string Title
    {
        get => String(PropertyId.Title);
        set => SetString(PropertyId.Title, value);
    }

    public StackPanel.ControlCollection EndItems { get; }
}

public sealed class MouseArea : Control
{
    private Control? content;
    private Action? onClick;

    internal override WidgetKind Kind => WidgetKind.MouseArea;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }

    public bool IsEnabled
    {
        get => !Properties.TryGetValue(PropertyId.IsEnabled, out var value) || value is true;
        set => Set(PropertyId.IsEnabled, value);
    }

    public Action? OnClick
    {
        get => onClick;
        set
        {
            VerifyAccess();
            onClick = value;
        }
    }

    internal void Click()
    {
        onClick?.Invoke();
    }
}

public sealed class NavBarToggle : Control, ICheckable
{
    private Action<bool>? onCheckedChanged;

    internal override WidgetKind Kind => WidgetKind.NavBarToggle;

    public bool IsChecked
    {
        get => Boolean(PropertyId.IsChecked);
        set => Set(PropertyId.IsChecked, value);
    }

    public Action<bool>? OnCheckedChanged
    {
        get => onCheckedChanged;
        set
        {
            VerifyAccess();
            onCheckedChanged = value;
        }
    }

    void ICheckable.ApplyCheckedChange(bool value)
    {
        IsChecked = value;
        onCheckedChanged?.Invoke(value);
    }
}