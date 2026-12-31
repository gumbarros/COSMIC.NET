namespace TodoWorkload;

public enum Filter { All, Active, Completed }
public sealed class TodoItem(int id, string title)
{
    public int Id { get; } = id;
    public string Title { get; } = title;
    public bool Completed { get; set; }
}
public sealed class TodoState
{
    private int nextId;
    public List<TodoItem> Items { get; } = [];
    public Filter Filter { get; set; }
    public IEnumerable<TodoItem> Visible => Items.Where(x => Filter == Filter.All || x.Completed == (Filter == Filter.Completed));
    public TodoState(int count)
    {
        for (var i = 0; i < count; i++) Add($"Task {i + 1}");
    }
    public bool Add(string title)
    {
        title = title.Trim();
        if (title.Length == 0) return false;
        Items.Add(new TodoItem(++nextId, title));
        return true;
    }
    public void Remove(int id) => Items.RemoveAll(x => x.Id == id);
    public void ClearCompleted() => Items.RemoveAll(x => x.Completed);
    public string Summary => $"{Items.Count(x => !x.Completed)} active / {Items.Count} total";
}
