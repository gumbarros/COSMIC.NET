using ControlPilot;
using Cosmic.Net;
using Cosmic.Net.Controls;
using MenuItem = Cosmic.Net.Protocol.MenuItem;
using RgbColor = Cosmic.Net.Protocol.RgbColor;

var smoke = args is ["--smoke", _];
if ((args.Length > 1 && !smoke) || args is ["--smoke"])
{
    Console.Error.WriteLine("Usage: ControlPilot [image-path | --smoke image-path]");
    return 2;
}

var imageSource = args.Length == 0 ? "" : Path.GetFullPath(args[^1]);
if (imageSource != "" && !File.Exists(imageSource))
{
    Console.Error.WriteLine($"Image file does not exist: {imageSource}");
    return 2;
}

var status = new TextBlock("Toggle either control.");
var trackedStatus = new RectangleTrackingContainer { Content = status };
var boundsLabel = new TextBlock();
trackedStatus.OnBoundsChanged = bounds =>
    boundsLabel.Text = $"{bounds.Width:0} × {bounds.Height:0}";
var statusPanes = new PaneGrid(trackedStatus, boundsLabel) { Ratio = 0.7f, Height = 36 };
var checkbox = new CheckBox("CheckBox");
var toggler = new Toggler("Toggler");
checkbox.OnCheckedChanged = value => status.Text = $"CheckBox: {value}";
toggler.OnCheckedChanged = value => status.Text = $"Toggler: {value}";

var rows = new StackPanel { Spacing = 12 };
for (var number = 1; number <= 30; number++)
    rows.Children.Add(new TextBlock($"Row {number}"));

var progress = new ProgressBar { Width = 220, Height = 8, Value = 0.3f };
var icon = new Icon { Name = "folder-symbolic", Width = 24, Height = 24 };
var image = new Image { Source = imageSource, Width = 48, Height = 48 };
var slider = new Slider { Width = 220, Value = progress.Value };
var sliderEvents = 0;
slider.OnValueChanged = value =>
{
    sliderEvents++;
    progress.Value = value;
    status.Text = $"Progress: {value:P0}";
};

var circular = new CircularProgress { Diameter = 32, Value = progress.Value };
var verticalSlider = new VerticalSlider { Width = 24, Height = 72, Value = progress.Value };
verticalSlider.OnValueChanged = value => circular.Value = value;
var dropdown = new Dropdown { Width = 170, Placeholder = "Choose a preset" };
dropdown.SetItems([
    new SelectionOption(10, "Quiet"), new SelectionOption(20, "Balanced"), new SelectionOption(30, "Loud")
]);
dropdown.OnSelectionChanged = _ => status.Text = "Preset selected";
var grouped = new GroupedDropdown { Width = 170 };
grouped.SetGroups([
    new OptionGroup("Indoor", [new SelectionOption(1, "Quiet")]),
    new OptionGroup("Outdoor", [new SelectionOption(2, "Loud")])
]);
grouped.SelectedId = 1;
var editor = new TextEditor { Height = 84, Text = "Edit this native document.\nThe second line is part of the model." };
var popupAnchor = new Button("Details");
var closeDetails = new Button("Done");
var popup = new Popover(popupAnchor, new Dialog
{
    Title = "Native controls",
    Body = "Live COSMIC controls",
    Width = 260,
    PrimaryAction = closeDetails
}) { IsModal = true };
popupAnchor.OnClick = () => popup.IsOpen = !popup.IsOpen;
closeDetails.OnClick = () => popup.IsOpen = false;
var menu = new MenuBar();
menu.SetItems([
    MenuItem.Folder(1, 0, "File"),
    MenuItem.Command(2, 1, "Save"),
    MenuItem.Command(3, 1, "Export", false)
]);
menu.OnInvoked = id => status.Text = $"Menu command {id}";
var responsiveMenu = new ResponsiveMenuBar();
responsiveMenu.SetItems([
    MenuItem.Folder(1, 0, "View settings"),
    MenuItem.Command(2, 1, "Reset")
]);
responsiveMenu.OnInvoked = id => status.Text = $"Responsive menu command {id}";
var contextMenu = new ContextMenu { Content = new TextBlock("Right-click for actions") };
contextMenu.SetItems([MenuItem.Command(1, 0, "Copy")]);
contextMenu.OnInvoked = id => status.Text = $"Context menu command {id}";
TableColumn[] tableColumns = [new(1, "Job", 100), new(2, "Status", 100)];
TableRow[] tableRows = [new(10, ["Import", "Ready"]), new(20, ["Export", "Queued"])];
var table = new TableView { Width = 220 };
var compactTable = new CompactTableView();
table.SetData(tableColumns, tableRows);
compactTable.SetData(tableColumns, tableRows);
table.OnSelectionChanged = id => status.Text = $"Selected job {id}";
compactTable.OnSelectionChanged = id => status.Text = $"Selected compact job {id}";
var controls = new SettingsSection
{
    Title = "Native controls",
    Children =
    {
        new Tooltip { Text = "Choose by stable option ID", Content = dropdown },
        new Grid
        {
            Columns = 3,
            Children =
            {
                verticalSlider, circular,
                new AspectRatio { Width = 48, Content = new ImageViewer { Source = imageSource } }
            }
        },
        new Rule(), popup, grouped, contextMenu,
        new SelectableText { Text = "This native text can be selected." }, editor,
        table, compactTable,
        DragPilot.Build(status)
    }
};
rows.Children.Insert(0, new IdContainer { Content = controls });

var picker = new ColorPicker { Color = new RgbColor(53, 132, 228) };
picker.OnColorChanged = color => status.Text = $"Color #{color.Red:X2}{color.Green:X2}{color.Blue:X2}";
var cachedLabel = new TextBlock("Cached native content");
var drawer = new ContextDrawer { Title = "Pilot settings", Content = new TextBlock("Native context drawer") };
var toaster = new Toaster
{
    Content = new StackPanel
    {
        Padding = 16,
        Spacing = 12,
        Children =
        {
            menu, new Container { Width = 72, Content = responsiveMenu },
            checkbox, toggler, statusPanes,
            new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12, Children = { icon, image } },
            progress, slider, picker,
            new Lazy { Content = cachedLabel },
            new RcElementWrapper { Content = new TextBlock("Owned native content") },
            new WaylandTooltip
            {
                Text = "Open or close the native context drawer",
                Content = new Button("Pilot settings") { OnClick = () => drawer.IsOpen = !drawer.IsOpen }
            },
            new Button("Invert both from C#")
            {
                OnClick = () =>
                {
                    checkbox.IsChecked = !checkbox.IsChecked;
                    toggler.IsChecked = !toggler.IsChecked;
                    status.Text = "Programmatic update";
                }
            },
            new Button("Move last row to the top")
            {
                OnClick = () => rows.Children.Move(rows.Children.Count - 1, 0)
            },
            new ScrollView { Height = 180, Content = rows }
        }
    }
};
var window = new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Cosmic.Net Control Pilot",
    Width = 480,
    Height = 540,
    Content = toaster,
    ContextDrawer = drawer
};
if (!smoke)
{
    CosmicApp.Run(window);
    return 0;
}

Task? worker = null;
var closed = false;
var expiredToast = new TaskCompletionSource<ulong>(TaskCreationOptions.RunContinuationsAsynchronously);
var measuredStatus = new TaskCompletionSource<ControlBounds>(TaskCreationOptions.RunContinuationsAsynchronously);
trackedStatus.OnBoundsChanged += bounds => measuredStatus.TrySetResult(bounds);
toaster.OnToastDismissed = id => expiredToast.TrySetResult(id);
window.Opened += (_, _) =>
{
    var app = CosmicApp.Current;
    worker = Task.Run(async () =>
    {
        try
        {
            ulong shownToast = 0;
            await app.Dispatcher.InvokeAsync(() =>
            {
                progress.Value = slider.Value = 0.75f;
                circular.Value = verticalSlider.Value = 0.75f;
                dropdown.SetItems([
                    new SelectionOption(30, "Loud"), new SelectionOption(20, "Balanced"),
                    new SelectionOption(10, "Quiet")
                ]);
                picker.Color = new RgbColor(75, 166, 95);
                cachedLabel.Text = "Updated cached native content";
                dropdown.SelectedId = 20;
                grouped.SelectedId = 2;
                editor.Text = "Updated from managed code.\nThe second line remains editable.";
                popup.IsOpen = true;
                drawer.IsOpen = true;
                icon.Name = "folder-open-symbolic";
                image.Width = 64;
                window.Title = "Cosmic.Net Control Pilot — display patch";
                shownToast = toaster.Show("Native toast");
            });
            if (await expiredToast.Task.WaitAsync(TimeSpan.FromSeconds(8)) != shownToast)
                throw new InvalidOperationException("The native timer dismissed a different toast.");
            if (await measuredStatus.Task.WaitAsync(TimeSpan.FromSeconds(2)) is not { Width: > 0, Height: > 0 })
                throw new InvalidOperationException("The native tracker produced empty bounds.");
        }
        finally
        {
            app.RequestStop();
        }
    });
};
window.Closed += (_, _) => closed = true;
CosmicApp.Run(window);
worker?.GetAwaiter().GetResult();
if (!closed || progress.Value != 0.75f || verticalSlider.Value != 0.75f || dropdown.SelectedId != 20
    || sliderEvents != 0 || toaster.ActiveToastId is not null)
    throw new InvalidOperationException("The display patch or silent Slider assignment failed.");
Console.WriteLine("ControlPilot smoke passed.");
return 0;