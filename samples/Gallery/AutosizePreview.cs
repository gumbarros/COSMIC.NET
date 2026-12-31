using System.Diagnostics;
using Cosmic.Net;
using Cosmic.Net.Controls;

namespace Gallery;

internal static class AutosizePreview
{
    internal static void Open()
    {
        // Autosize requests a resize of its host window, so give it its own process and window.
        var assembly = typeof(AutosizePreview).Assembly.Location;
        using var preview = Process.Start(new ProcessStartInfo("dotnet")
        {
            ArgumentList = { assembly, "--autosize" }
        });
    }

    internal static void Run()
    {
        CosmicApp.Run(new Window
        {
            Id = "org.example.CosmicNetSecond",
            Title = "Cosmic.Net Autosize Preview",
            Width = 560,
            Height = 340,
            Content = new Autosize
            {
                MaxWidth = 420,
                MaxHeight = 260,
                Content = new StackPanel
                {
                    Padding = 24,
                    Spacing = 12,
                    Children =
                    {
                        new TextBlock("Autosize") { FontSize = 26 },
                        new TextBlock("The native widget sizes this window to its content."),
                        new Button("Close preview") { OnClick = () => CosmicApp.Current.RequestStop() },
                        // The Wayland resize includes the window's title bar.
                        new Space { Height = 48 }
                    }
                }
            }
        });
    }
}
