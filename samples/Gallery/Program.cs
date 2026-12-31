using Cosmic.Net;
using Cosmic.Net.Controls;
using Cosmic.Net.Controls.Abstractions;
using Gallery;

if (args is ["--autosize"])
{
    AutosizePreview.Run();
    return 0;
}

var drawer = new ContextDrawer
{
    Title = "Preview settings",
    Content = new Toggler("Show details") { IsChecked = true }
};
var toaster = new Toaster();
var pages = new GalleryPages(toaster, drawer);
(string Title, Func<Control> Build)[] entries =
[
    ("Overview", pages.Overview),
    ("Inputs", pages.Inputs),
    ("Selection", pages.Selection),
    ("Menus", pages.Menus),
    ("Feedback", pages.Feedback),
    ("Media", pages.Media),
    ("Layout", pages.Layout),
    ("Tables & drag", pages.TablesAndDrag)
];
var initialIndex = 0;
if (args is ["--page", var title])
    initialIndex = Array.FindIndex(entries, entry => entry.Title.Equals(title, StringComparison.OrdinalIgnoreCase));
if (initialIndex < 0 || args is not ([] or ["--page", _]))
{
    Console.Error.WriteLine($"Usage: Gallery [--autosize | --page <{string.Join(" | ", entries.Select(entry => entry.Title))}>]");
    return 2;
}

var window = new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Cosmic.Net Gallery",
    Width = 1040,
    Height = 700,
    ContextDrawer = drawer,
    Content = toaster
};
var nav = new NavBar { Width = 204 };
nav.SetItems(entries.Select((entry, index) => new SelectionOption((ulong)index + 1, entry.Title)));
var page = new Container();
var layout = new StackPanel
{
    Orientation = Orientation.Horizontal,
    Children = { nav, page }
};
toaster.Content = layout;

void ShowPage(ulong id)
{
    var entry = entries[(int)id - 1];
    drawer.IsOpen = false;
    toaster.Dismiss();
    page.Content = new ScrollView { Content = entry.Build() };
}

nav.OnSelectionChanged = ShowPage;
var initialId = (ulong)initialIndex + 1;
nav.SelectedId = initialId;
ShowPage(initialId);
CosmicApp.Run(window);
return 0;
