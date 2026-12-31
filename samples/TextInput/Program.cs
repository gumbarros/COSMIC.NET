using Cosmic.Net;
using Cosmic.Net.Controls;
using System.Text.Json;

var interactionSmoke = args is ["--interaction-smoke"];
if (args.Length != 0 && !interactionSmoke)
    throw new ArgumentException("Usage: TextInput [--interaction-smoke]");

void Report(string kind, object? data = null)
{
    if (interactionSmoke)
        Console.WriteLine(JsonSerializer.Serialize(new { kind, data }));
}

var status = new TextBlock("Edite um campo");
var preview = new TextBlock();
var first = new TextBox("Olá") { Placeholder = "Primeiro campo" };
var second = new TextBox("COSMIC") { Placeholder = "Segundo campo" };

first.OnTextChanged = text =>
{
    status.Text = "Editado no primeiro campo";
    preview.Text = text;
    Report("first", text);
};
second.OnTextChanged = text =>
{
    status.Text = "Editado no segundo campo";
    preview.Text = text;
    Report("second", text);
};

var panel = new StackPanel { Spacing = 12, Padding = 16, Children = { first, second, status, preview } };
panel.Children.Add(new Button("Inverter campos")
{
    OnClick = () =>
    {
        panel.Children.Move(0, 1);
        Report("reorder-button");
    }
});

var window = new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Cosmic.Net — TextBox",
    Width = 460,
    Height = 300,
    Content = panel
};

if (interactionSmoke)
{
    // This mode logs only deliberately supplied test data. Normal runs stay silent.
    var check = new CheckBox("Interaction check");
    var toggle = new Toggler("Interaction toggle");
    var slider = new Slider { Value = 0.5f };
    slider.OnValueChanged = value => Report("slider", value);
    check.OnCheckedChanged = value => Report("check", value);
    toggle.OnCheckedChanged = value => Report("toggle", value);
    panel.Children.Add(check);
    panel.Children.Add(toggle);
    panel.Children.Add(slider);
    window.Height = 480;
    window.Opened += (_, _) =>
    {
        Report("ready");
        var app = CosmicApp.Current;
        _ = Task.Run(async () =>
        {
            while (await Console.In.ReadLineAsync() is { } command)
            {
                await app.Dispatcher.InvokeAsync(() =>
                {
                    switch (command)
                    {
                        case "swap": panel.Children.Move(panel.Children.IndexOf(first), panel.Children.IndexOf(second)); break;
                        case "patch": status.Text = "Unrelated managed patch"; break;
                        case "snapshot": Report("snapshot", new { first = first.Text, second = second.Text, check = check.IsChecked, toggle = toggle.IsChecked }); break;
                        case "stop": app.RequestStop(); break;
                        default: throw new ArgumentException($"Unknown smoke command: {command}");
                    }
                    Report("command", command);
                });
                if (command == "stop") break;
            }
        });
    };
    window.Closed += (_, _) => Report("closed");
}

CosmicApp.Run(window);
