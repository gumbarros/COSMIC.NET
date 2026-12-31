using Cosmic.Net.Controls;
using Cosmic.Net.Controls.Abstractions;

namespace ControlPilot;

internal static class DragPilot
{
    internal static Control Build(TextBlock status)
    {
        var row = new ReorderableFlexRow
        {
            Width = 320,
            Padding = 6,
            Spacing = 12,
            Children =
            {
                new TextBlock("First"), new TextBlock("Second"), new TextBlock("Third")
            }
        };
        row.OnReorderRequested = order =>
        {
            for (var index = 0; index < order.Count; index++)
            {
                var previous = row.Children.IndexOf(order[index]);
                if (previous != index)
                    row.Children.Move(previous, index);
            }

            status.Text = "Item order updated";
        };

        return new StackPanel
        {
            Spacing = 6,
            Children =
            {
                new DndSource
                {
                    Text = "Café COSMIC",
                    Content = new Container { Padding = 8, Content = new TextBlock("Drag text") },
                    OnDragCancelled = () => status.Text = "Drag cancelled"
                },
                new DndDestination
                {
                    Content = new Container { Width = 220, Padding = 8, Content = new TextBlock("Drop text here") },
                    OnTextDropped = text => status.Text = text
                },
                row
            }
        };
    }
}