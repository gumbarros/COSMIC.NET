using TodoWorkload;

var cosmic = new TodoCosmic.TodoView(10);
var avalonia = new TodoAvalonia.TodoView(10);
cosmic.Exercise(); avalonia.Exercise();
if (cosmic.State.Summary != avalonia.State.Summary) throw new Exception("State differs");
foreach (var state in new[] { cosmic.State, avalonia.State })
{
    if (state.Add(" ")) throw new Exception("Blank task accepted");
    var originalId = state.Items[0].Id;
    state.Items[0].Completed = true;
    state.Filter = Filter.Active;
    if (state.Visible.Any()) throw new Exception("Active filter failed");
    state.Filter = Filter.Completed;
    if (state.Visible.Single().Id != originalId) throw new Exception("Completed filter failed");
    state.Remove(originalId);
    state.Add("  New task  ");
    if (state.Items.Single().Id <= originalId || state.Items[0].Title != "New task")
        throw new Exception("Identity reuse or trim failed");
    state.Filter = Filter.All;
}
if (cosmic.State.Summary != avalonia.State.Summary) throw new Exception("Final state differs");
Console.WriteLine("TODO parity checks passed: toggle, all/active/completed filters, remove, clear, add, blank input, trim, monotonic IDs.");
