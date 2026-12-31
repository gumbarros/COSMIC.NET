using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Tests;

internal static class DragControlTests
{
    internal static void Run()
    {
        var first = new TextBlock("First");
        var second = new TextBlock("Second");
        var source = new DndSource { Text = "Café\nCOSMIC", Content = new TextBlock("Drag") };
        var target = new DndDestination { Content = new TextBlock("Drop") };
        var row = new ReorderableFlexRow { Children = { first, second } };
        var window = new Window
        {
            Id = "org.example.CosmicNetHello",
            Content = new StackPanel { Children = { source, target, row } }
        };
        window.Attach(new Session(window));
        try
        {
            var initial = TreeSnapshot.Capture(window);
            var records = initial.Diff(null, window.NodeId);
            if (!records.Select(record => record.Value).OfType<SetRecord>().Any(record => record.Id == source.NodeId
                    && record is { Property: PropertyId.DragText, Value: "Café\nCOSMIC" }))
                throw new InvalidOperationException("The source must serialize its drag text.");

            var dragPhases = new List<string>();
            source.OnDragStarted = () => dragPhases.Add("start");
            source.OnDragCancelled = () => dragPhases.Add("cancel");
            source.OnDragFinished = () => dragPhases.Add("finish");
            source.NotifyDrag(1);
            source.NotifyDrag(2);
            source.NotifyDrag(3);
            if (!dragPhases.SequenceEqual(["start", "cancel", "finish"]))
                throw new InvalidOperationException("Source phases must reach their handlers.");

            string? copied = null;
            target.OnTextDropped = text => copied = text;
            target.NotifyDrop("Café");
            if (copied != "Café")
                throw new InvalidOperationException("A completed drop must report its text.");

            var firstId = first.NodeId;
            var secondId = second.NodeId;
            IReadOnlyList<Cosmic.Net.Controls.Abstractions.Control>? proposal = null;
            row.OnReorderRequested = order => proposal = order;
            row.NotifyReorder([secondId, secondId]);
            row.NotifyReorder([firstId, secondId]);
            if (proposal is not null)
                throw new InvalidOperationException("Invalid and unchanged orders must be silent.");
            row.NotifyReorder([secondId, firstId]);
            if (proposal is null || !proposal.SequenceEqual([second, first]) || !initial.HasCurrentChildOrder(row))
                throw new InvalidOperationException("A proposal must preserve the managed order before acceptance.");

            row.Children.Move(1, 0);
            if (initial.HasCurrentChildOrder(row) || second.NodeId != secondId
                                                  || !TreeSnapshot.Capture(window).Diff(initial, window.NodeId)
                                                      .SequenceEqual([new MoveRecord(secondId, 0)]))
                throw new InvalidOperationException(
                    "Acceptance moves the same child ID and invalidates stale requests.");
        }
        finally
        {
            window.Detach();
        }
    }
}