# Menu controls

`MenuBar` shows native top-level folders. `ResponsiveMenuBar` shows the same folders when they fit and collapses them into a native menu button when space is limited. `ContextMenu` wraps an optional content control and opens on the native secondary pointer action. Menu popups use the libcosmic overlay within the host window.

```csharp
using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

var menu = new MenuBar();
menu.SetItems([
    MenuItem.Folder(1, 0, "File"),
    MenuItem.Command(2, 1, "Open"),
    MenuItem.Separator(3, 1),
    MenuItem.Command(4, 1, "Export", enabled: false)
]);
menu.OnInvoked = commandId => status.Text = $"Invoked command {commandId}";
```

Use stable, nonzero IDs within each menu. A parent ID of zero starts a root entry. Supply each folder immediately before all of its descendants. Context menus can have root commands and separators. Menu bars require folders at the root.

`SetItems` copies the entries and validates them as one definition. On replacement, the native overlay closes and discards input from the previous definition. Folders open submenus, separators divide entries, and only enabled commands invoke `OnInvoked` on the UI thread.

`ControlPilot` shows a menu bar, a responsive bar in a narrow container, and a context menu. The [wire contract](../contracts/protocol.md) defines item limits and event ordering.
