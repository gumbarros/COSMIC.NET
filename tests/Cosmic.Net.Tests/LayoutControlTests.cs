using Cosmic.Net.Controls;
using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;
using Orientation = Cosmic.Net.Controls.Orientation;

namespace Cosmic.Net.Tests;

internal static class LayoutControlTests
{
    public static void Run()
    {
        var space = new Space { Width = 20, Height = 12 };
        var rule = new Rule();
        var flex = new FlexRow { Padding = 4, Children = { space, rule } };
        var grid = new Grid { Columns = 2, Children = { flex } };
        var container = new Container { Content = grid };
        var ratio = new AspectRatio { Ratio = 2, Content = container };
        var wrap = new WrapPanel { Spacing = 8, Children = { ratio } };
        var layer = new LayerContainer { Layer = ThemeLayer.Primary, Content = wrap };
        var compact = new Autosize { MaxWidth = 80, MaxHeight = 60 };
        Throws<InvalidOperationException>(() => new Responsive(compact, compact), "duplicate responsive slots");
        var responsive = new Responsive(compact, layer) { Breakpoint = 300 };
        var window = new Window { Id = "org.example.CosmicNetHello", Content = responsive };

        Check(rule.Orientation == Orientation.Horizontal, "rule orientation default");
        Check(wrap.Orientation == Orientation.Horizontal, "wrap orientation default");
        Check(new Grid().Columns == 1, "grid column count default");
        Check(new AspectRatio().Ratio == 1, "aspect ratio default");
        Check(new LayerContainer().Layer == ThemeLayer.Background, "theme layer default");
        Throws<ArgumentOutOfRangeException>(() => ratio.Ratio = 0, "zero aspect ratio");
        Throws<ArgumentOutOfRangeException>(() => grid.Columns = 10_001, "out-of-range grid count");
        Throws<ArgumentOutOfRangeException>(() => compact.MaxHeight = 0, "zero autosize bound");
        Throws<ArgumentOutOfRangeException>(() => responsive.Breakpoint = float.PositiveInfinity,
            "nonfinite breakpoint");
        Throws<InvalidOperationException>(() => responsive.Compact = layer, "other responsive slot already parented");
        Throws<InvalidOperationException>(() => container.Content = space, "parented content");
        Check(container.Content == grid, "failed content replacement retains the original");

        window.Attach(new Session(window));
        try
        {
            var initial = TreeSnapshot.Capture(window);
            var batch = initial.Diff(null, window.NodeId);
            Check(batch.Select(record => record.Value).OfType<CreateRecord>().Select(record => record.WidgetKind)
                .SequenceEqual(
                [
                    WidgetKind.Window, WidgetKind.Responsive, WidgetKind.Autosize, WidgetKind.LayerContainer,
                    WidgetKind.WrapPanel, WidgetKind.AspectRatio, WidgetKind.Container,
                    WidgetKind.Grid, WidgetKind.FlexRow, WidgetKind.Space, WidgetKind.Rule
                ]), "layout wire kinds");
            Check(batch.Select(record => record.Value).OfType<InsertRecord>()
                    .Where(record => record.Parent == responsive.NodeId)
                    .Select(record => record.Child).SequenceEqual([compact.NodeId, layer.NodeId]),
                "responsive slot order on wire");
            Check(batch.Select(record => record.Value).OfType<SetRecord>().Any(record => record.Id == grid.NodeId
                && record.Property == PropertyId.GridColumns && record.Value is (ushort)2), "grid columns on wire");
            Check(batch.Select(record => record.Value).OfType<SetRecord>().Any(record => record.Id == ratio.NodeId
                && record.Property == PropertyId.AspectRatio && record.Value is 2f), "aspect ratio on wire");

            var ruleId = rule.NodeId;
            flex.Children.Move(1, 0);
            var moved = TreeSnapshot.Capture(window).Diff(initial, window.NodeId);
            Check(moved is [MoveRecord { Index: 0 } move] && move.Child == ruleId,
                "reordering preserves the node ID");

            var wideId = layer.NodeId;
            responsive.Compact = new TextBlock("compact");
            Check(!compact.IsAttached && layer.NodeId == wideId,
                "replacing one slot preserves the other slot's identity");
            container.Content = null;
            Check(!grid.IsAttached && !rule.IsAttached, "removing content detaches its subtree");
        }
        finally
        {
            window.Detach();
        }

        var cards = new Cards { Children = { new Space(), new TextBlock("second card") } };
        Check(cards is { ShowMoreText: "Show more", ClearAllText: "Clear all" }, "card label defaults");
        cards.ShowLessText = "Collapse";
        Check(cards.ShowLessText == "Collapse", "card label replacement");
        var expansionChanges = 0;
        cards.OnExpandedChanged = expanded =>
        {
            Check(cards.IsExpanded == expanded, "card expansion callback observes committed value");
            expansionChanges++;
        };
        cards.IsExpanded = true;
        Check(expansionChanges == 0, "programmatic card expansion is silent");
        ((ICheckable)cards).ApplyCheckedChange(false);
        Check(expansionChanges == 1 && !cards.IsExpanded, "native card expansion dispatch");

        var clearRequested = false;
        cards.OnClearRequested = () => clearRequested = true;
        cards.ClearRequested();
        Check(clearRequested && cards.Children.Count == 2, "clear request leaves mutation to the application");
    }

    private static void Check(bool condition, string scenario)
    {
        if (!condition)
            throw new InvalidOperationException($"Layout control test failed: {scenario}");
    }

    private static void Throws<T>(Action action, string scenario) where T : Exception
    {
        try
        {
            action();
        }
        catch (T)
        {
            return;
        }

        throw new InvalidOperationException($"Expected {typeof(T).Name} for {scenario}.");
    }
}