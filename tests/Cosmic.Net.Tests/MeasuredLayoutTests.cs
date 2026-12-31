using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;
using Orientation = Cosmic.Net.Controls.Orientation;

namespace Cosmic.Net.Tests;

internal static class MeasuredLayoutTests
{
    internal static void Run()
    {
        var tracker = new RectangleTrackingContainer { Content = new TextBlock("First pane"), Padding = 4 };
        var second = new TextBlock("Second pane");
        var grid = new PaneGrid(tracker, second) { Orientation = Orientation.Vertical, Ratio = 0.3f };
        var window = new Window { Id = "org.example.CosmicNetHello", Content = grid };
        window.Attach(new Session(window));
        var acknowledged = TreeSnapshot.Capture(window);
        var initial = acknowledged.Diff(null, window.NodeId);
        Check(initial.Select(record => record.Value).OfType<InsertRecord>()
            .Where(record => record.Parent == grid.NodeId)
            .Select(record => record.Child).SequenceEqual([tracker.NodeId, second.NodeId]), "ordered pane slots");

        var resizeCount = 0;
        grid.OnRatioChanged = ratio =>
        {
            Check(grid.Ratio == ratio, "resize handler observes committed ratio");
            resizeCount++;
        };
        grid.Ratio = 0.9f;
        Check(resizeCount == 0, "managed resizing is silent");
        var pending = TreeSnapshot.Capture(window);
        acknowledged.AcceptValueChange(grid.NodeId, PropertyId.PaneRatio, 0.7f, null);
        grid.ApplyResize(0.7f);
        Check(resizeCount == 1 && TreeSnapshot.Capture(window).Diff(pending, window.NodeId).Single()
                is SetRecord { Property: PropertyId.PaneRatio, Value: 0.7f },
            "native resizing reconciles with the in-flight managed write");

        Check(tracker.Bounds is null, "geometry is unavailable before the first native draw");
        ControlBounds? reported = null;
        tracker.OnBoundsChanged = bounds =>
        {
            Check(tracker.Bounds == bounds, "bounds handler observes the new rectangle");
            reported = bounds;
        };
        var bounds = new ControlBounds(11, 12, 13, 14);
        tracker.ApplyBounds(bounds);
        Check(reported == bounds, "native rectangle reaches the subscriber");
        window.Detach();
        Check(tracker.Bounds is null, "detaching discards geometry");
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
            throw new InvalidOperationException(message);
    }
}