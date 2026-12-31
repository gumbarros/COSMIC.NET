using Cosmic.Net;
using Cosmic.Net.Controls;
using TodoCosmic;
using TodoWorkload;

var smoke = args.Contains("--smoke");
var view = new TodoView(DesktopProbe.Count(args));
var window = new Window { Id = "org.example.CosmicNetHello", Title = "TODO — Cosmic.Net", Width = 720, Height = 640, Content = view.Root };
Task? worker = null;
window.Opened += (_, _) =>
{
    Console.WriteLine("READY");
    if (args.Contains("--probe")) worker = DesktopProbe.RunAsync(view.State, view.ToggleAll, view.Refresh,
        action => CosmicApp.Current.Dispatcher.InvokeAsync(action), () => CosmicApp.Current.RequestStop());
    else if (smoke) worker = Task.Run(async () =>
    {
        await Task.Delay(500);
        await CosmicApp.Current.Dispatcher.InvokeAsync(view.Exercise);
        await Task.Delay(500);
        CosmicApp.Current.RequestStop();
    });
};
CosmicApp.Run(window);
worker?.GetAwaiter().GetResult();
if (smoke) Console.WriteLine("TODO smoke passed");
