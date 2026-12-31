using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Tests;

internal static class SelectionTests
{
    internal static void Run()
    {
        var first = new SelectionOption(10, "Same label");
        var second = new SelectionOption(20, "Same label");
        var original = new[] { first, second };
        var dropdown = new Dropdown { Placeholder = "Choose", Width = 180 };
        dropdown.SetItems(original);
        dropdown.SelectedId = 20;
        original[1] = new SelectionOption(30, "Replacement");
        Check(dropdown.Items[1] == second, "original list mutations cannot change a snapshot");

        var window = new Window { Id = "org.example.CosmicNetHello", Content = dropdown };
        window.Attach(new Session(window));
        var acknowledged = TreeSnapshot.Capture(window);
        var notifications = 0;
        dropdown.OnSelectionChanged = id =>
        {
            Check(dropdown.SelectedId == id, "callback sees the current selected ID");
            notifications++;
        };

        dropdown.SetItems([second, first]);
        var pending = TreeSnapshot.Capture(window);
        Check(dropdown.SelectedId == 20 && notifications == 0, "reordering preserves selection silently");
        Check(pending.Diff(acknowledged, window.NodeId).Single() is SetRecord
        {
            Property: PropertyId.SelectionState,
            Value: SelectionValue { SelectedId: 20 } state
        } && state.Items[0].Id == 20, "item order and selected ID use one property write");

        Check(acknowledged.AcceptSelectionChange(dropdown.NodeId, 10, null), "native ID exists in acknowledged state");
        dropdown.ApplySelectionChange(10);
        var afterInput = TreeSnapshot.Capture(window);
        Check(afterInput.Diff(pending, window.NodeId).Single() is SetRecord
        {
            Property: PropertyId.SelectionState,
            Value: SelectionValue { SelectedId: 10 } reconciled
        } && reconciled.Items[0].Id == 20, "native input reconciles after ACK and keeps the reordered list");

        dropdown.Width = 120;
        var unrelatedWrite = TreeSnapshot.Capture(window);
        Check(afterInput.AcceptSelectionChange(dropdown.NodeId, 20, unrelatedWrite),
            "native selection merges into a batch that left options alone");
        dropdown.ApplySelectionChange(20);
        Check(TreeSnapshot.Capture(window).Diff(unrelatedWrite, window.NodeId).Count == 0,
            "an unrelated write does not echo the selection event");

        dropdown.SetItems([first]);
        dropdown.ApplySelectionChange(20);
        Check(dropdown.SelectedId is null && notifications == 2,
            "removed selection clears silently and ignores late input");
        try
        {
            dropdown.SetItems([second, second]);
            throw new InvalidOperationException("Duplicate IDs should fail.");
        }
        catch (ArgumentException)
        {
            Check(dropdown.Items.SequenceEqual([first]), "failed replacement leaves the prior items intact");
        }

        var visited = 0;

        IEnumerable<SelectionOption> InfiniteOptions()
        {
            while (true)
                yield return new SelectionOption((ulong)++visited, "Option");
        }

        try
        {
            dropdown.SetItems(InfiniteOptions());
            throw new InvalidOperationException("Selection enumeration should be bounded.");
        }
        catch (ArgumentException)
        {
            Check(visited == SelectionValue.MaxItems + 1, "enumeration checks the item count before storing more");
        }

        window.Detach();
        var radios = new RadioGroup { Spacing = 8 };
        radios.SetItems([first, second]);
        radios.SelectedId = 10;
        radios.ApplySelectionChange(20);
        Check(radios.SelectedId == 20, "radio groups share stable selection behavior");

        var grouped = new GroupedDropdown();
        grouped.SetGroups([new OptionGroup("First", [first]), new OptionGroup("Second", [second])]);
        grouped.SelectedId = 20;
        grouped.SetGroups([new OptionGroup("Both", [second, first])]);
        Check(grouped.SelectedId == 20 && grouped.Items.SequenceEqual([second, first]),
            "regrouping duplicate labels retains the selected ID");
        try
        {
            grouped.SetGroups([new OptionGroup("Empty", [])]);
            throw new InvalidOperationException("Empty groups should fail.");
        }
        catch (ArgumentException)
        {
            Check(grouped.Items.SequenceEqual([second, first]), "invalid grouping preserves options");
        }
    }

    private static void Check(bool condition, string subject)
    {
        if (!condition)
            throw new InvalidOperationException($"Selection check failed: {subject}.");
    }
}