using Cosmic.Net.Controls;
using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;
using MenuItem = Cosmic.Net.Protocol.MenuItem;
using Orientation = Cosmic.Net.Controls.Orientation;

namespace Gallery;

internal sealed class GalleryPages(Toaster toaster, ContextDrawer drawer)
{
    private static readonly SelectionOption[] Modes =
        [new(1, "Quiet"), new(2, "Balanced"), new(3, "Performance")];

    internal Control Overview()
    {
        const float DefaultVolume = 0.64f;
        var volume = new Slider { Value = DefaultVolume, Width = 300 };
        var signal = new Canvas { Width = 302, Height = 140 };
        var percent = new TextBlock();
        void ShowVolume(float value)
        {
            percent.Text = $"Volume · {value:P0}";
            signal.Shapes = DrawSignal(value);
        }

        volume.OnValueChanged = ShowVolume;
        ShowVolume(DefaultVolume);

        var mode = Configure(new SegmentedButton { Width = 300 }, Modes, 2);
        var output = Configure(new Dropdown { Width = 300 },
            [new(1, "Built-in speakers"), new(2, "Headphones")]);
        var enabled = new Toggler("Sound effects") { IsChecked = true };
        var startup = new CheckBox("Play a sound at startup") { IsChecked = true };

        var intro = new LayerContainer
        {
            Layer = ThemeLayer.Primary,
            Padding = 24,
            Content = Flow(
                new Container
                {
                    Width = 382,
                    Content = Column(9,
                        new TextBlock("COSMIC.NET") { FontSize = 16 },
                        new TextBlock("Control gallery") { FontSize = 46 },
                        new TextBlock("Explore 65 native controls across eight categories.") { FontSize = 16 })
                },
                signal)
        };
        var outputPanel = OverviewCard("Output", output, percent, volume);
        var preferences = OverviewCard("Sound profile", mode, enabled, startup);

        return new StackPanel
        {
            Padding = 28,
            Spacing = 18,
            Children =
            {
                intro,
                new TextBlock("Audio settings preview") { FontSize = 26 },
                Flow(outputPanel, preferences),
                Row(new Button("Apply settings") { OnClick = () => toaster.Show("Audio preferences applied") },
                    new Button("Reset")
                    {
                        OnClick = () =>
                        {
                            volume.Value = DefaultVolume;
                            ShowVolume(DefaultVolume);
                            mode.SelectedId = 2;
                            output.SelectedId = 1;
                            enabled.IsChecked = startup.IsChecked = true;
                        }
                    })
            }
        };
    }

    private static LayerContainer OverviewCard(string title, params Control[] controls)
    {
        var content = Column(12, new TextBlock(title) { FontSize = 20 });
        foreach (var control in controls)
            content.Children.Add(control);
        return new LayerContainer
        {
            Layer = ThemeLayer.Primary,
            Padding = 20,
            Width = 366,
            Height = 190,
            Content = content
        };
    }

    private static IReadOnlyList<DrawingShape> DrawSignal(float volume)
    {
        ReadOnlySpan<float> peaks =
            [8, 14, 25, 35, 28, 49, 71, 56, 83, 102, 75, 55, 87, 107, 79, 55, 65, 44, 29, 37, 21, 12];
        var shapes = new List<DrawingShape>
        {
            new DrawingLine(new(25, 70), new(277, 70), 1, new(133, 155, 194, 96))
        };
        for (var index = 0; index < peaks.Length; index++)
        {
            const float Radius = 3.5f;
            var blend = index / (float)(peaks.Length - 1);
            var color = new DrawingColor((byte)(75 + 102 * blend), (byte)(214 - 76 * blend), 246);
            var height = 1 + peaks[index] * volume;
            var x = 31 + 11.4f * index;
            var top = 70 - height / 2;
            shapes.Add(new DrawingRectangle(new(x - Radius, top), Radius * 2, height, color));
            shapes.Add(new DrawingCircle(new(x, top), Radius, color));
            shapes.Add(new DrawingCircle(new(x, top + height), Radius, color));
        }

        return shapes;
    }

    internal Control Inputs()
    {
        var status = new TextBlock();
        var name = new TextBox { Placeholder = "Project name", OnTextChanged = text => status.Text = $"Name: {text}" };
        var editor = new TextEditor { Text = "A native multiline editor.\nTry typing on either line.", Height = 78 };
        var spin = new SpinButton { Value = 0.4f, OnValueChanged = value => status.Text = $"SpinButton: {value:P0}" };
        var vertical = new VerticalSlider
        {
            Width = 24, Height = 80, Value = 0.5f,
            OnValueChanged = value => status.Text = $"VerticalSlider: {value:P0}"
        };
        return Page("Inputs", "Edit text and adjust values with native controls.",
            Section("TextBox and TextEditor", name, editor),
            Section("Slider, SpinButton and VerticalSlider",
                Row(Column(14, new Slider
                    {
                        Width = 240, Value = 0.5f,
                        OnValueChanged = value => status.Text = $"Slider: {value:P0}"
                    }, spin), vertical)),
            Section("Button, CheckBox and Toggler",
                Row(new Button("Run action") { OnClick = () => status.Text = "Action invoked" },
                    new Button("Unavailable") { IsEnabled = false }, status),
                Row(new CheckBox("Include details") { OnCheckedChanged = value => status.Text = $"Details: {value}" },
                    new Toggler("Enable preview") { OnCheckedChanged = value => status.Text = $"Preview: {value}" })));
    }

    internal Control Selection()
    {
        var status = new TextBlock("Choose a mode or a date.");
        void Selected(ulong id) => status.Text = $"Selected: {Modes.Single(option => option.Id == id).Text}";

        var dropdown = Configure(new Dropdown { Width = 210 }, Modes);
        var combo = Configure(new ComboBox { Width = 210, Placeholder = "Search modes" }, Modes);
        var radio = Configure(new RadioGroup { Spacing = 10 }, Modes);
        var segmented = Configure(new SegmentedButton(), Modes);
        var grouped = new GroupedDropdown { Width = 210 };
        grouped.SetGroups([new OptionGroup("Everyday", Modes[..2]), new OptionGroup("Advanced", Modes[2..])]);
        grouped.SelectedId = 2;
        foreach (var control in new SelectionControl[] { dropdown, combo, radio, segmented, grouped })
            control.OnSelectionChanged = Selected;

        var calendar = new Calendar
        {
            OnSelectedDateChanged = date => status.Text = $"Selected date: {date:yyyy-MM-dd}"
        };
        return Page("Selection", "The sidebar is a NavBar. These examples show other ways to choose a value.",
            Section("Dropdown, ComboBox and GroupedDropdown", new WrapPanel
            {
                Spacing = 12, Children = { dropdown, combo, grouped }
            }),
            Section("RadioGroup and SegmentedButton", Row(radio, segmented)),
            status,
            Section("Calendar", calendar));
    }

    internal Control Menus()
    {
        var status = new TextBlock("Open a menu to run an action.");
        var menu = new MenuBar();
        var responsive = new ResponsiveMenuBar();
        MenuItem[] items =
        [
            MenuItem.Folder(1, 0, "View options"),
            MenuItem.Command(2, 1, "Refresh"),
            MenuItem.Command(3, 1, "Export", false)
        ];
        foreach (var control in new MenuControl[] { menu, responsive })
        {
            control.SetItems(items);
            control.OnInvoked = _ => status.Text = "Refreshed";
        }

        var context = new ContextMenu
        {
            Content = Surface(new TextBlock("Right-click here"), 180),
            OnInvoked = _ => status.Text = "Context action invoked"
        };
        context.SetItems([MenuItem.Command(1, 0, "Inspect")]);

        var toggle = new NavBarToggle { IsChecked = true };
        toggle.OnCheckedChanged = value => status.Text = $"Navigation toggle: {value}";
        var header = new HeaderBar { Title = "Preview", EndItems = { toggle } };
        return Page("Menus", "Try a menu bar, an overflow menu, or a context action.",
            Section("MenuBar and ResponsiveMenuBar", Row(menu, new Container { Width = 72, Content = responsive })),
            Section("ContextMenu and MenuColumn", new MenuColumn { Children = { context } }),
            Section("HeaderBar and NavBarToggle", header),
            status);
    }

    internal Control Feedback()
    {
        var anchor = new Button("Open dialog");
        var close = new Button("Done");
        var popup = new Popover(anchor, new Dialog
        {
            Title = "Preview complete",
            Body = "This is a native COSMIC dialog in a modal popover.",
            Width = 300,
            PrimaryAction = close
        }) { IsModal = true };
        anchor.OnClick = () => popup.IsOpen = !popup.IsOpen;
        close.OnClick = () => popup.IsOpen = false;

        var warning = new Container();
        warning.Content = new Warning { Text = "Changes are local to this preview.", OnDismiss = () => warning.Content = null };

        return Page("Feedback", "Show progress, contextual help, and transient messages.",
            Section("ProgressBar and CircularProgress", Row(
                new ProgressBar { Value = 0.72f, Width = 264, Height = 9 },
                new CircularProgress { Value = 0.72f, Diameter = 36 })),
            Section("Popover, Dialog, Toaster and ContextDrawer", Row(popup,
                new Button("Show toast") { OnClick = () => toaster.Show("Your preview is ready") },
                new Button("Open drawer") { OnClick = () => drawer.IsOpen = !drawer.IsOpen })),
            Section("Tooltip and WaylandTooltip", Row(
                new Tooltip { Text = "Rendered inside the window", Content = new TextBlock("Hover for a tooltip") },
                new WaylandTooltip { Text = "Rendered in a Wayland popup", Content = new TextBlock("Hover for a Wayland tooltip") })),
            Section("Warning", warning));
    }

    internal Control Media()
    {
        var image = Asset("orbit.png");
        var canvas = new Canvas
        {
            Width = 155, Height = 105,
            Shapes =
            [
                new DrawingCircle(new(55, 53), 32, new(70, 194, 189)),
                new DrawingCircle(new(100, 53), 32, new(132, 105, 231)),
                new DrawingCircle(new(78, 53), 15, new(247, 192, 112))
            ]
        };
        var swatch = new TextBlock("#46C2BD");
        var picker = new ColorPicker { Color = new RgbColor(70, 194, 189) };
        picker.OnColorChanged = color => swatch.Text = $"#{color.Red:X2}{color.Green:X2}{color.Blue:X2}";
        return Page("Media", "Compare bitmap, vector, and canvas rendering.",
            Section("Image, Svg and ImageViewer", Row(
                new Image { Source = image, Width = 144, Height = 96 },
                new Svg { Source = Asset("orbit.svg"), Width = 144, Height = 96 },
                new ImageViewer { Source = image, Width = 144, Height = 96 })),
            Section("Canvas, Icon and ColorPicker", Row(canvas,
                new Icon { Name = "applications-graphics-symbolic", Width = 32, Height = 32 },
                picker, swatch)),
            Section("TextBlock and SelectableText",
                new TextBlock("TextBlock · native labels and headings") { FontSize = 20 },
                new SelectableText { Text = "SelectableText · select and copy this line." }));
    }

    internal Control Layout()
    {
        var size = new TextBlock("Measuring…");
        var tracker = new RectangleTrackingContainer
        {
            Content = Surface(new TextBlock("Drag the divider to resize this pane.")),
            OnBoundsChanged = bounds => size.Text = $"{bounds.Width:0} × {bounds.Height:0} logical px"
        };
        var responsive = new Responsive(new TextBlock("Compact branch"), new TextBlock("Wide branch"))
        {
            Breakpoint = 300, Height = 34
        };
        var panes = new PaneGrid(tracker, responsive) { Height = 80, Ratio = 0.5f };
        var cards = new Cards
        {
            Width = 290,
            Children = { Surface(new TextBlock("First card")), Surface(new TextBlock("Second card")) }
        };
        cards.OnClearRequested = cards.Children.Clear;

        return Page("Layout", "Resize panes, expand cards, and compare composition helpers.",
            Section("PaneGrid, RectangleTrackingContainer and Responsive", panes, size),
            Section("Grid, FlexRow, WrapPanel and AspectRatio", new Grid
            {
                Columns = 2,
                Children =
                {
                    new FlexRow { Width = 260, Children = { Chip("Flex"), Chip("Flexible"), Chip("Row") } },
                    new WrapPanel { Width = 214, Spacing = 8, Children = { Chip("Wrap"), Chip("Across"), Chip("Rows") } },
                    new AspectRatio { Width = 126, Ratio = 2, Content = Chip("2:1 aspect") },
                    new ListColumn
                    {
                        Children = { new TextBlock("ListColumn"), new Rule(), new Space { Height = 8 }, new TextBlock("Second row") }
                    }
                }
            }),
            Section("Cards, Autosize, Lazy, RcElementWrapper and IdContainer",
                cards, new Button("Open autosized window") { OnClick = AutosizePreview.Open },
                new IdContainer { Content = new Lazy { Content = new TextBlock("Lazy content") } },
                new RcElementWrapper { Content = new TextBlock("Shared native element") }));
    }

    internal Control TablesAndDrag()
    {
        var status = new TextBlock("Select a row, drag the text, or reorder the chips.");
        TableColumn[] columns = [new(1, "Job", 140), new(2, "Status", 130)];
        TableRow[] rows = [new(1, ["Import", "Ready"]), new(2, ["Export", "Queued"]), new(3, ["Archive", "Done"])];
        var table = new TableView { Width = 330 };
        var compact = new CompactTableView();
        foreach (var view in new TableControl[] { table, compact })
        {
            view.SetData(columns, rows);
            view.OnSelectionChanged = id => status.Text = $"Selected job: {rows[(int)id - 1].Cells[0]}";
        }

        var reorder = new ReorderableFlexRow
        {
            Width = 340, Spacing = 8, Children = { Chip("Import"), Chip("Export"), Chip("Archive") }
        };
        reorder.OnReorderRequested = order =>
        {
            for (var index = 0; index < order.Count; index++)
            {
                var previous = reorder.Children.IndexOf(order[index]);
                if (previous != index)
                    reorder.Children.Move(previous, index);
            }

            status.Text = "Job order updated";
        };
        var source = new DndSource { Text = "COSMIC", Content = Chip("Drag this text") };
        var destination = new DndDestination
        {
            Content = Surface(new TextBlock("Drop text here"), 176),
            OnTextDropped = text => status.Text = $"Dropped: {text}"
        };

        return Page("Tables & drag", "Inspect data and move items with native drag and drop.",
            Section("TableView and CompactTableView", new WrapPanel { Spacing = 16, Children = { table, compact } }),
            Section("DndSource, DndDestination and ReorderableFlexRow", Row(source, destination), reorder),
            new MouseArea { Content = Chip("Press here to try MouseArea"), OnClick = () => status.Text = "MouseArea pressed" },
            status);
    }

    private static Control Page(string title, string description, params Control[] sections)
    {
        var content = new StackPanel
        {
            Padding = 28,
            Spacing = 20,
            Children =
            {
                Column(7, new TextBlock(title) { FontSize = 36 }, new TextBlock(description)),
                new Rule()
            }
        };
        foreach (var section in sections)
            content.Children.Add(section);
        return content;
    }

    private static Control Section(string title, params Control[] children)
    {
        var section = new SettingsSection { Title = title };
        foreach (var child in children)
            section.Children.Add(child);
        return section;
    }

    private static StackPanel Column(float spacing, params Control[] children)
    {
        var panel = new StackPanel { Spacing = spacing };
        foreach (var child in children)
            panel.Children.Add(child);
        return panel;
    }

    private static StackPanel Row(params Control[] children)
    {
        var panel = Column(16, children);
        panel.Orientation = Orientation.Horizontal;
        return panel;
    }

    private static WrapPanel Flow(params Control[] children)
    {
        var panel = new WrapPanel { Spacing = 20 };
        foreach (var child in children)
            panel.Children.Add(child);
        return panel;
    }

    private static LayerContainer Surface(Control content, float? width = null) =>
        new() { Content = content, Width = width, Padding = 12, Layer = ThemeLayer.Primary };

    private static Control Chip(string text) => Surface(new TextBlock(text));

    private static T Configure<T>(T control, SelectionOption[] options, ulong selectedId = 1) where T : SelectionControl
    {
        control.SetItems(options);
        control.SelectedId = selectedId;
        return control;
    }

    private static string Asset(string name) => Path.Combine(AppContext.BaseDirectory, "Assets", name);
}
