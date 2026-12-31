using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public abstract class MenuControl : Control
{
    internal MenuControl()
    {
    }

    private Action<ulong>? onInvoked;

    public IReadOnlyList<MenuItem> Items => Properties.TryGetValue(PropertyId.MenuItems, out var value)
                                            && value is MenuValue menu
        ? menu.Items
        : [];

    /// <summary>Replaces the menu with a snapshot in parent-before-child subtree order.</summary>
    public void SetItems(IEnumerable<MenuItem> items)
    {
        VerifyAccess();
        ArgumentNullException.ThrowIfNull(items);
        MenuValue menu;
        try
        {
            menu = new MenuValue(items);
        }
        catch (ProtocolException error)
        {
            throw new ArgumentException(error.Message, nameof(items), error);
        }

        if (this is MenuBar or ResponsiveMenuBar
            && menu.Items.Any(item => item.ParentId == 0 && item.Kind != MenuItemKind.Folder))
            throw new ArgumentException("Every menu bar root must be a folder.", nameof(items));
        Set(PropertyId.MenuItems, menu);
    }

    public Action<ulong>? OnInvoked
    {
        get => onInvoked;
        set
        {
            VerifyAccess();
            onInvoked = value;
        }
    }

    internal void InvokeCommand(ulong commandId)
    {
        if (Items.Any(item => item.Id == commandId && item is { Kind: MenuItemKind.Command, IsEnabled: true }))
            onInvoked?.Invoke(commandId);
    }
}

public sealed class MenuBar : MenuControl
{
    internal override WidgetKind Kind => WidgetKind.MenuBar;
}

public sealed class ResponsiveMenuBar : MenuControl
{
    internal override WidgetKind Kind => WidgetKind.ResponsiveMenuBar;
}

public sealed class ContextMenu : MenuControl
{
    private Control? content;

    internal override WidgetKind Kind => WidgetKind.ContextMenu;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }
}