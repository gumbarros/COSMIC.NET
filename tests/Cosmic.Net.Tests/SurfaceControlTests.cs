using Cosmic.Net.Controls;
using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Tests;

internal static class SurfaceControlTests
{
    internal static void Run()
    {
        var tooltip = new WaylandTooltip { Text = "Hint", Content = new Button("Anchor") };
        var drawer = new ContextDrawer { Title = "Details", IsOpen = true, Content = new TextBlock("Content") };
        var window = new Window { Id = "org.example.CosmicNetHello", Content = tooltip, ContextDrawer = drawer };
        window.Attach(new Session(window));
        try
        {
            var initial = TreeSnapshot.Capture(window);
            var records = initial.Diff(null, window.NodeId);
            if (!records.Select(record => record.Value).OfType<CreateRecord>().Any(record =>
                    record.Id == tooltip.NodeId && record.WidgetKind == WidgetKind.WaylandTooltip)
                || !records.Select(record => record.Value).OfType<InsertRecord>().Any(record =>
                    record.Parent == window.NodeId && record.Index == 1 && record.Child == drawer.NodeId))
                throw new InvalidOperationException(
                    "The tooltip and drawer must use their native wire kinds and slots.");

            var events = new List<bool>();
            drawer.OnOpenChanged = events.Add;
            ((ICheckable)drawer).ApplyCheckedChange(false);
            drawer.IsOpen = true;
            if (!events.SequenceEqual([false]) || !drawer.IsOpen)
                throw new InvalidOperationException("Only native drawer changes should invoke the callback.");

            window.ContextDrawer = null;
            if (drawer.IsAttached || !TreeSnapshot.Capture(window).Diff(initial, window.NodeId)
                    .Select(record => record.Value).OfType<DeleteSubtreeRecord>().Any())
                throw new InvalidOperationException("Removing a window drawer must detach its subtree.");
            try
            {
                new StackPanel().Children.Add(drawer);
                throw new Exception("A context drawer must stay in the application slot.");
            }
            catch (InvalidOperationException)
            {
            }
        }
        finally
        {
            window.Detach();
        }
    }
}