using Cosmic.Net;
using Cosmic.Net.Controls;

bool smoke = args is ["--smoke", _];
if (args.Length > 1 && !smoke || args is ["--smoke"])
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
var checkbox = new CheckBox("CheckBox");
var toggler = new Toggler("Toggler");
checkbox.OnCheckedChanged = value => status.Text = $"CheckBox: {value}";
toggler.OnCheckedChanged = value => status.Text = $"Toggler: {value}";

var rows = new StackPanel { Spacing = 12 };
for (int number = 1; number <= 30; number++)
    rows.Children.Add(new TextBlock($"Row {number}"));

var progress = new ProgressBar { Width = 220, Height = 8, Value = 0.3f };
var icon = new Icon { Name = "folder-symbolic", Width = 24, Height = 24 };
var image = new Image { Source = imageSource, Width = 48, Height = 48 };
var slider = new Slider { Width = 220, Value = progress.Value };
int sliderEvents = 0;
slider.OnValueChanged = value =>
{
    sliderEvents++;
    progress.Value = value;
    status.Text = $"Progress: {value:P0}";
};

var window = new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Cosmic.Net Control Pilot",
    Width = 480,
    Height = 540,
    Content = new StackPanel
    {
        Padding = 16,
        Spacing = 12,
        Children =
        {
            checkbox, toggler, status,
            new StackPanel { Orientation = Orientation.Horizontal, Spacing = 12, Children = { icon, image } },
            progress, slider,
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
if (!smoke)
{
    CosmicApp.Run(window);
    return 0;
}

Task? worker = null;
bool closed = false;
window.Opened += (_, _) =>
{
    var app = CosmicApp.Current;
    worker = Task.Run(async () =>
    {
        await Task.Delay(TimeSpan.FromSeconds(1));
        await app.Dispatcher.InvokeAsync(() =>
        {
            progress.Value = slider.Value = 0.75f;
            icon.Name = "folder-open-symbolic";
            image.Width = 64;
            window.Title = "Cosmic.Net Control Pilot — display patch";
        });
        await Task.Delay(TimeSpan.FromSeconds(1));
        app.RequestStop();
    });
};
window.Closed += (_, _) => closed = true;
CosmicApp.Run(window);
worker?.GetAwaiter().GetResult();
if (!closed || progress.Value != 0.75f || sliderEvents != 0)
    throw new InvalidOperationException("The display patch or silent Slider assignment failed.");
Console.WriteLine("ControlPilot smoke passed.");
return 0;
