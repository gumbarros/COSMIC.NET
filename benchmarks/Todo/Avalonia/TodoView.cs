using Avalonia.Controls;
using Avalonia.Layout;
using TodoWorkload;
namespace TodoAvalonia;

public sealed class TodoView
{
    public TodoState State { get; }
    public StackPanel Root { get; } = new() { Spacing = 8 };
    private readonly StackPanel rows = new() { Spacing = 4 };
    private readonly TextBlock summary = new();
    private readonly List<CheckBox> checks = [];
    private bool updating;
    private string draft = "";
    public TodoView(int count)
    {
        State = new TodoState(count);
        var input = new TextBox { PlaceholderText = "New task" };
        input.TextChanged += (_, _) => draft = input.Text ?? "";
        Root.Children.Add(new TextBlock { Text = "TODO", FontSize = 24 });
        Root.Children.Add(input);
        Root.Children.Add(ActionButton("Add task", () => { if (State.Add(draft)) Refresh(); }));
        var filters = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        foreach (var filter in Enum.GetValues<Filter>())
            filters.Children.Add(ActionButton(filter.ToString(), () => { State.Filter = filter; Refresh(); }));
        Root.Children.Add(filters);
        Root.Children.Add(summary);
        Root.Children.Add(new ScrollViewer { Content = rows, Height = 360 });
        Root.Children.Add(ActionButton("Clear completed", () => { State.ClearCompleted(); Refresh(); }));
        Refresh();
    }
    private static Button ActionButton(string title, Action action) { var button = new Button { Content = title }; button.Click += (_, _) => action(); return button; }
    private void UpdateSummary() => summary.Text = State.Summary;
    public void Refresh()
    {
        rows.Children.Clear(); checks.Clear();
        foreach (var item in State.Visible)
        {
            var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            var check = new CheckBox { Content = item.Title, IsChecked = item.Completed };
            check.IsCheckedChanged += (_, _) => { if (!updating) { item.Completed = check.IsChecked == true; UpdateSummary(); } };
            checks.Add(check);
            row.Children.Add(check);
            row.Children.Add(ActionButton("Remove", () => { State.Remove(item.Id); Refresh(); }));
            rows.Children.Add(row);
        }
        UpdateSummary();
    }
    // Same state and property writes in both frameworks; does not invoke user input.
    public void ToggleAll()
    {
        updating = true;
        var visible = State.Visible.ToArray();
        for (var i = 0; i < visible.Length; i++)
        {
            visible[i].Completed = !visible[i].Completed;
            checks[i].IsChecked = visible[i].Completed;
        }
        updating = false;
        UpdateSummary();
    }
    public void Exercise()
    {
        ToggleAll(); State.Filter = Filter.Completed; Refresh();
        if (State.Visible.Count() != State.Items.Count) throw new Exception("Toggle/filter failed");
        State.Remove(State.Items[0].Id); State.ClearCompleted();
        State.Filter = Filter.All; State.Add("Verified task"); Refresh();
        if (State.Items.Count != 1) throw new Exception("Remove/clear/add failed");
    }
}
