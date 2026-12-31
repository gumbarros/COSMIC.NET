using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

/// <summary>An option whose nonzero ID identifies it across list changes.</summary>
public readonly record struct SelectionOption(ulong Id, string Text);

/// <summary>A control with one selected option at a time.</summary>
public abstract class SelectionControl : Control
{
    private static readonly SelectionValue Empty = new([]);
    private IReadOnlyList<SelectionOption> items = [];
    private Action<ulong>? onSelectionChanged;

    internal SelectionControl()
    {
    }

    private SelectionValue Selection => Properties.TryGetValue(PropertyId.SelectionState, out var value)
                                        && value is SelectionValue selection
        ? selection
        : Empty;

    public IReadOnlyList<SelectionOption> Items => items;

    /// <summary>Replaces the options and retains selection if its ID is still present.</summary>
    public virtual void SetItems(IEnumerable<SelectionOption> options)
    {
        VerifyAccess();
        ArgumentNullException.ThrowIfNull(options);
        SelectionValue next;
        try
        {
            next = new SelectionValue(options.Select(option => new SelectionItem(option.Id, option.Text)));
        }
        catch (ProtocolException error)
        {
            throw new ArgumentException(error.Message, nameof(options), error);
        }

        ReplaceItems(next);
    }

    private protected void ReplaceItems(SelectionValue next)
    {
        var selectedId = Selection.SelectedId;
        if (next.Contains(selectedId))
            next = next.WithSelectedId(selectedId);
        Set(PropertyId.SelectionState, next);
        items = Array.AsReadOnly([.. next.Items.Select(item => new SelectionOption(item.Id, item.Text))]);
    }

    /// <summary>The selected option ID, or null when there is no selection.</summary>
    public ulong? SelectedId
    {
        get => Selection.SelectedId is 0 ? null : Selection.SelectedId;
        set
        {
            VerifyAccess();
            var current = Selection;
            if (value is { } id && !current.Contains(id))
                throw new ArgumentOutOfRangeException(nameof(value), "Selected ID must name an option in Items.");
            Set(PropertyId.SelectionState, current.WithSelectedId(value ?? 0));
        }
    }

    private protected string SelectionPlaceholder
    {
        get => String(PropertyId.Placeholder);
        set
        {
            ArgumentNullException.ThrowIfNull(value);
            if (value.AsSpan().ContainsAny('\r', '\n'))
                throw new ArgumentException("The placeholder must fit on one line.", nameof(value));
            SetString(PropertyId.Placeholder, value);
        }
    }

    public float? Width
    {
        get => Number(PropertyId.Width);
        set => SetNumber(PropertyId.Width, value, 32768, false);
    }

    /// <summary>Called after the user selects a different option.</summary>
    public Action<ulong>? OnSelectionChanged
    {
        get => onSelectionChanged;
        set
        {
            VerifyAccess();
            onSelectionChanged = value;
        }
    }

    internal void ApplySelectionChange(ulong itemId)
    {
        var current = Selection;
        if (!current.Contains(itemId))
            return;
        Set(PropertyId.SelectionState, current.WithSelectedId(itemId));
        onSelectionChanged?.Invoke(itemId);
    }
}

/// <summary>A native single-selection dropdown.</summary>
public sealed class Dropdown : SelectionControl
{
    internal override WidgetKind Kind => WidgetKind.Dropdown;

    public string Placeholder
    {
        get => SelectionPlaceholder;
        set => SelectionPlaceholder = value;
    }
}

/// <summary>A native searchable single-selection list.</summary>
public sealed class ComboBox : SelectionControl
{
    internal override WidgetKind Kind => WidgetKind.ComboBox;

    public string Placeholder
    {
        get => SelectionPlaceholder;
        set => SelectionPlaceholder = value;
    }
}

/// <summary>A vertical group of native radio buttons with a shared selection.</summary>
public sealed class RadioGroup : SelectionControl
{
    internal override WidgetKind Kind => WidgetKind.RadioGroup;

    public float Spacing
    {
        get => Number(PropertyId.Spacing) ?? 0;
        set => SetNumber(PropertyId.Spacing, value, 4096, true);
    }
}

/// <summary>A native row or column of segments with one selected item at a time.</summary>
public sealed class SegmentedButton : SelectionControl
{
    internal override WidgetKind Kind => WidgetKind.SegmentedButton;

    public Orientation Orientation
    {
        get => Properties.TryGetValue(PropertyId.Orientation, out var value) && value is ushort orientation
            ? (Orientation)orientation
            : Orientation.Horizontal;
        set
        {
            if (value is not (Orientation.Horizontal or Orientation.Vertical))
                throw new ArgumentOutOfRangeException(nameof(value));
            Set(PropertyId.Orientation, (ushort)value);
        }
    }
}

/// <summary>A native navigation sidebar with one selected destination.</summary>
public sealed class NavBar : SelectionControl
{
    internal override WidgetKind Kind => WidgetKind.NavBar;
}