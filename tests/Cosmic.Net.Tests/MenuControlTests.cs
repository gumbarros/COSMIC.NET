using Cosmic.Net;
using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

internal static class MenuControlTests
{
    internal static void Run()
    {
        foreach (MenuControl menu in new MenuControl[]
                 {
                     new MenuBar(), new ResponsiveMenuBar(), new ContextMenu { Content = new Button("Anchor") }
                 })
        {
            MenuItem[] items =
            [
                MenuItem.Folder(1, 0, "File"),
                MenuItem.Command(2, 1, "Open", enabled: false),
                MenuItem.Command(3, 1, "Open")
            ];
            menu.SetItems(items);
            items[2] = MenuItem.Command(4, 1, "Save");
            Check(menu.Items[2].Id == 3, "menu values snapshot caller-owned lists");

            var window = new Window { Id = "org.example.CosmicNetHello", Content = menu };
            window.Attach(new Session(window));
            var acknowledged = TreeSnapshot.Capture(window);
            var invoked = new List<ulong>();
            menu.OnInvoked = invoked.Add;
            menu.InvokeCommand(1);
            menu.InvokeCommand(2);
            menu.InvokeCommand(3);
            menu.InvokeCommand(4);
            Check(invoked.SequenceEqual([3UL]), "only enabled live commands dispatch by stable ID");

            menu.SetItems([items[0], items[2]]);
            menu.InvokeCommand(3);
            Check(invoked.SequenceEqual([3UL]), "removed commands are suppressed while a replacement is pending");
            Check(TreeSnapshot.Capture(window).Diff(acknowledged, window.NodeId).Single() is
                SetRecord { Property: PropertyId.MenuItems, Value: MenuValue { Items: [_, { Id: 4 }] } },
                "replacing items patches the existing menu in place");

            if (menu is MenuBar or ResponsiveMenuBar)
            {
                try
                {
                    menu.SetItems([MenuItem.Command(5, 0, "Invalid root")]);
                    throw new InvalidOperationException("A non-folder menu bar root was accepted.");
                }
                catch (ArgumentException)
                {
                    Check(menu.Items is [_, { Id: 4 }], "invalid menu replacement preserves items");
                }
            }
            window.Detach();
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
            throw new InvalidOperationException(message);
    }
}
