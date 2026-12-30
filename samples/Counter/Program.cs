using Cosmic.Net;
using Cosmic.Net.Controls;

bool smoke = args is ["--smoke"];
if (args.Length != 0 && !smoke)
{
    Console.Error.WriteLine("Usage: Counter [--smoke]");
    return 2;
}

int count = 0;
var label = new TextBlock("0") { FontSize = 24 };
var window = new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Cosmic.Net Counter",
    Width = 460,
    Height = 240,
    Content = new StackPanel
    {
        Padding = 24,
        Spacing = 12,
        Children = { label, new Button("Increment") { OnClick = () => label.Text = (++count).ToString() } },
    },
};

if (smoke)
{
    Task? worker = null;
    bool shown = false;
    bool closed = false;
    bool backgroundApplied = false;
    window.Opened += (_, _) =>
    {
        shown = true;
        var app = CosmicApp.Current;
        worker = Task.Run(async () =>
        {
            await Task.Delay(TimeSpan.FromSeconds(1));
            await app.Dispatcher.InvokeAsync(() =>
            {
                backgroundApplied = true;
                label.Text = (++count).ToString();
                window.Title = "Cosmic.Net Counter — background patch";
            });
            await Task.Delay(TimeSpan.FromSeconds(1));
            app.RequestStop();
        });
    };
    window.Closed += (_, _) => closed = true;
    CosmicApp.Run(window);
    worker?.GetAwaiter().GetResult();
    if (!shown || !backgroundApplied || !closed)
        throw new InvalidOperationException("Counter smoke did not complete the window lifecycle.");
    Console.WriteLine($"Counter smoke passed. Count: {count}");
}
else
{
    CosmicApp.Run(window);
}
return 0;
