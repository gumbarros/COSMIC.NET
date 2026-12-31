using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Threading;
using TodoAvalonia;
using TodoWorkload;

internal static class Program
{
    [STAThread]
    public static void Main(string[] args) => AppBuilder.Configure<TodoApplication>().UsePlatformDetect().UseWayland().StartWithClassicDesktopLifetime(args);
}
public sealed class TodoApplication : Application
{
    public override void Initialize() => Styles.Add(new Avalonia.Themes.Fluent2.Fluent2Theme());
    public override void OnFrameworkInitializationCompleted()
    {
        if (ApplicationLifetime is IClassicDesktopStyleApplicationLifetime desktop)
        {
            var view = new TodoView(DesktopProbe.Count(desktop.Args ?? []));
            var window = new Window { Title = "TODO — Avalonia", Width = 720, Height = 640, Content = view.Root };
            desktop.MainWindow = window;
            window.Opened += async (_, _) =>
            {
                Console.WriteLine("READY");
                if (desktop.Args?.Contains("--probe") == true)
                {
                    _ = DesktopProbe.RunAsync(view.State, view.ToggleAll, view.Refresh,
                        async action => await Dispatcher.UIThread.InvokeAsync(action),
                        () => Dispatcher.UIThread.Post(window.Close));
                }
                else if (desktop.Args?.Contains("--smoke") == true)
                {
                    await Task.Delay(500);
                    view.Exercise();
                    await Task.Delay(500);
                    window.Close();
                    Console.WriteLine("TODO smoke passed");
                }
            };
        }
        base.OnFrameworkInitializationCompleted();
    }
}
