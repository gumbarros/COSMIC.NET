using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Tests;

internal static class TableControlTests
{
    internal static void Run()
    {
        foreach (var table in new TableControl[] { new TableView(), new CompactTableView() })
        {
            TableColumn[] columns = [new(1, "Name", 160), new(2, "State")];
            var cells = new[] { "Name", "Active" };
            TableRow first = new(10, cells);
            TableRow second = new(20, ["Name", "Active"]);
            table.SetData(columns, [first, second]);
            table.SelectedId = 20;
            cells[0] = "Changed";
            Check(table.Rows[0].Cells[0] == "Name", "table snapshots copy cell data");

            var window = new Window { Id = "org.example.CosmicNetHello", Content = table };
            window.Attach(new Session(window));
            var acknowledged = TreeSnapshot.Capture(window);
            ulong? notified = null;
            table.OnSelectionChanged = id =>
            {
                Check(table.SelectedId == id, "selection is applied before the handler");
                notified = id;
            };

            table.SetData(columns, [second, first]);
            Check(table.SelectedId == 20 && notified is null, "row moves retain selection silently");
            var pending = TreeSnapshot.Capture(window);
            Check(acknowledged.AcceptTableSelectionChange(table.NodeId, 10, null),
                "native input resolves against acknowledged rows");
            table.ApplySelectionChange(10);
            Check(notified == 10 && TreeSnapshot.Capture(window).Diff(pending, window.NodeId).Single()
                                     is SetRecord { Property: PropertyId.TableState, Value: TableValue value }
                                 && value.Rows[0].Id == 20 && value.SelectedId == 10,
                "native selection reconciles with reordered rows after an older write");

            table.SetData(columns, [second]);
            table.ApplySelectionChange(10);
            Check(table.SelectedId is null && notified == 10, "removing the row drops stale input");

            try
            {
                table.SetData(columns, [new TableRow(30, ["Only one cell"])]);
                throw new InvalidOperationException("Invalid table shape was accepted.");
            }
            catch (ArgumentException)
            {
                Check(table.Rows is [{ Id: 20 } _], "invalid replacement is atomic");
            }

            window.Detach();
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
            throw new InvalidOperationException(message);
    }
}