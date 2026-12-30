using Cosmic.Net;
using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

var first = new TextBlock("old");
var second = new Button("next");
var panel = new StackPanel { Children = { first, second } };
var window = new Window { Id = "org.example.CosmicNetHello", Content = panel };
var session = new Session(window);
window.Attach(session);

var initial = TreeSnapshot.Capture(window);
var initialBatch = initial.Diff(null, window.NodeId);
Check(initialBatch.OfType<CreateRecord>().Select(record => record.Id).SequenceEqual([1UL, 2UL, 3UL, 4UL]), "initial IDs");
Check(initialBatch[^1] is SetRootRecord { Id: 1 }, "initial root");
Check(initialBatch.OfType<InsertRecord>().Count() == 3, "initial links");

first.Text = "updated";
panel.Children.Move(1, 0);
var updated = TreeSnapshot.Capture(window);
var patch = updated.Diff(initial, window.NodeId);
Check(patch.Count == 2 && patch[0] is SetRecord { Id: 3, Property: PropertyId.Text }
    && patch[1] is MoveRecord { Child: 4, Index: 0 }, "text + move delta");

panel.Children.Remove(first);
Check(first.NodeId == 0 && !first.IsAttached, "detach");
panel.Children.Add(first);
var replacement = TreeSnapshot.Capture(window).Diff(updated, window.NodeId);
Check(first.NodeId == 5 && replacement[0] is DeleteSubtreeRecord { Id: 3 }
    && replacement[1] is CreateRecord { Id: 5 }, "fresh ID after reattach");

Throws<InvalidOperationException>(() => panel.Children.Add(panel), "cycles");
Throws<InvalidOperationException>(() => panel.Children.Add(second), "duplicate parents");
Throws<ArgumentOutOfRangeException>(() => window.Width = float.NaN, "invalid size");
RunWorker(() => Throws<InvalidOperationException>(() => first.Text = "wrong thread", "thread affinity"));
window.Detach();

var input = new TextBox("seed") { Placeholder = "Type here" };
var output = new TextBlock();
var editorPanel = new StackPanel { Children = { input, output } };
window.Content = editorPanel;
window.Attach(new Session(window));
var editorInitial = TreeSnapshot.Capture(window);
Check(editorInitial.Diff(null, window.NodeId).OfType<SetRecord>().Any(
    item => item.Id == input.NodeId && item.Property == PropertyId.InitialText && item.Value == new StringValue("seed")),
    "initial text reaches new widget");
Throws<InvalidOperationException>(() => input.Text = "overwrite", "attached text belongs to the native editor");
Throws<ArgumentException>(() => input.Placeholder = "two\nlines", "single-line placeholder");
int textChanges = 0;
input.OnTextChanged = text =>
{
    Check(input.Text == text, "event observes the committed text");
    output.Text = text;
    textChanges++;
};
input.ApplyEdit("日本");
input.ApplyEdit("日本");
Check(textChanges == 1, "duplicate edit does not notify");
var edited = TreeSnapshot.Capture(window);
var edits = edited.Diff(editorInitial, window.NodeId);
Check(edits.Count == 1 && edits[0] is SetRecord { Property: PropertyId.Text } change
    && change.Id == output.NodeId && change.Value == new StringValue("日本"), "callback updates label without echoing the edit");
var oldInputId = input.NodeId;
editorPanel.Children.Remove(input);
editorPanel.Children.Add(input);
Check(input.NodeId > oldInputId && TreeSnapshot.Capture(window).Diff(edited, window.NodeId).OfType<SetRecord>().Any(
    item => item.Id == input.NodeId && item.Property == PropertyId.InitialText && item.Value == new StringValue("日本")),
    "reattach seeds a new ID with the last committed text");
window.Detach();

var checkBox = new CheckBox("Flag");
var toggler = new Toggler("Mode");
var values = new StackPanel { Children = { checkBox, toggler } };
var scroll = new ScrollView { Content = values, Height = 160 };
window.Content = scroll;
window.Attach(new Session(window));
var pilotInitial = TreeSnapshot.Capture(window);
var pilotBatch = pilotInitial.Diff(null, window.NodeId);
Check(pilotBatch.OfType<CreateRecord>().Select(item => item.WidgetKind).SequenceEqual(
    [WidgetKind.Window, WidgetKind.ScrollView, WidgetKind.StackPanel, WidgetKind.CheckBox, WidgetKind.Toggler]),
    "pilot control kinds reach the wire");
Check(pilotBatch.OfType<SetRecord>().Any(item => item.Id == scroll.NodeId
    && item.Property == PropertyId.Height && item.Value == new Float32Value(160)), "bounded scroll height");
Throws<InvalidOperationException>(() => scroll.Content = toggler, "scroll rejects parented children");
Check(scroll.Content == values, "failed scroll replacement preserves content");

int checkedChanges = 0;
checkBox.OnCheckedChanged = checkedValue =>
{
    Check(checkBox.IsChecked == checkedValue, "checkbox callback sees the new value");
    checkedChanges++;
};
toggler.IsChecked = true;
Check(checkedChanges == 0, "programmatic updates are silent");
var pendingPilot = TreeSnapshot.Capture(window);
Check(pendingPilot.Diff(pilotInitial, window.NodeId).Single() is SetRecord
    { Property: PropertyId.IsChecked, Value: BoolValue { Value: true } } write
    && write.Id == toggler.NodeId, "programmatic toggle generates one update");
pilotInitial.AcceptCheckedChange(checkBox.NodeId, true, pendingPilot);
((ICheckable)checkBox).ApplyCheckedChange(true);
Check(checkedChanges == 1 && TreeSnapshot.Capture(window).Diff(pendingPilot, window.NodeId).Count == 0,
    "native input is reflected in an unrelated pending snapshot without an echo");

checkBox.IsChecked = false;
var pendingWrite = TreeSnapshot.Capture(window);
pendingPilot.AcceptCheckedChange(checkBox.NodeId, false, null);
((ICheckable)checkBox).ApplyCheckedChange(false);
pendingPilot.AcceptCheckedChange(checkBox.NodeId, true, null);
((ICheckable)checkBox).ApplyCheckedChange(true);
Check(TreeSnapshot.Capture(window).Diff(pendingWrite, window.NodeId).Single() is SetRecord
    { Property: PropertyId.IsChecked, Value: BoolValue { Value: true } },
    "latest native input is reconciled after an explicit pending write");
scroll.Content = null;
Check(!values.IsAttached && TreeSnapshot.Capture(window).Diff(pendingWrite, window.NodeId).Single()
    is DeleteSubtreeRecord, "clearing scroll content detaches its subtree");
window.Detach();

int signals = 0;
var dispatcher = new Dispatcher(() => { signals++; return 0; });
var ran = new List<int>();
Task? completion = null;
RunWorker(() =>
{
    dispatcher.Post(() => ran.Add(1));
    completion = dispatcher.InvokeAsync(() => ran.Add(2));
});
Check(signals == 1 && ran.Count == 0, "coalesced wake");
dispatcher.Drain();
Check(completion!.IsCompletedSuccessfully && ran.SequenceEqual([1, 2]), "FIFO dispatcher");
for (int i = 0; i < 65; i++)
    dispatcher.Post(() => ran.Add(3));
dispatcher.Drain();
Check(signals == 3 && ran.Count == 66, "drain budget and resignal");
dispatcher.Drain();
Check(ran.Count == 67, "remaining work");
var cancelled = dispatcher.InvokeAsync(() => throw new Exception("Cancelled action ran"));
dispatcher.Stop();
Check(cancelled.IsCanceled, "cancelled on close");
Throws<InvalidOperationException>(() => dispatcher.Post(() => { }), "post after shutdown");

var failedWake = new Dispatcher(() => -3);
Throws<InvalidOperationException>(() => failedWake.Post(() => throw new Exception("Rejected action ran")), "wake failure");
failedWake.Drain();

var full = new Dispatcher(() => 0);
for (int i = 0; i < 1024; i++)
    full.Post(() => { });
Throws<InvalidOperationException>(() => full.Post(() => { }), "queue backpressure");
full.Stop();

Console.WriteLine("Managed tree and dispatcher checks passed.");

static void Check(bool condition, string description)
{
    if (!condition)
        throw new InvalidOperationException(description);
}

static void Throws<T>(Action action, string description) where T : Exception
{
    try { action(); }
    catch (T) { return; }
    throw new InvalidOperationException($"Expected {typeof(T).Name}: {description}");
}

static void RunWorker(Action action)
{
    Exception? failure = null;
    var worker = new Thread(() =>
    {
        try { action(); }
        catch (Exception error) { failure = error; }
    });
    worker.Start();
    worker.Join();
    if (failure is not null)
        throw new InvalidOperationException("Worker assertion failed.", failure);
}
