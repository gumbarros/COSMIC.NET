using Cosmic.Net;
using Cosmic.Net.Controls;
using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;
using Cosmic.Net.Tests;

var first = new TextBlock("old");
var second = new Button("next");
var panel = new StackPanel { Children = { first, second } };
var window = new Window { Id = "org.example.CosmicNetHello", Content = panel };
var session = new Session(window);
window.Attach(session);

var initial = TreeSnapshot.Capture(window);
var initialBatch = initial.Diff(null, window.NodeId);
Check(
    initialBatch.Select(record => record.Value).OfType<CreateRecord>().Select(record => record.Id)
        .SequenceEqual([1UL, 2UL, 3UL, 4UL]), "initial IDs");
Check(initialBatch[^1] is SetRootRecord { Id: 1 }, "initial root");
Check(initialBatch.Select(record => record.Value).OfType<InsertRecord>().Count() == 3, "initial links");

first.Text = "updated";
panel.Children.Move(1, 0);
var updated = TreeSnapshot.Capture(window);
var patch = updated.Diff(initial, window.NodeId);
Check(patch is [SetRecord { Id: 3, Property: PropertyId.Text }, MoveRecord { Child: 4, Index: 0 }],
    "text + move delta");

panel.Children.Remove(first);
Check(first is { NodeId: 0, IsAttached: false }, "detach");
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
Check(
    editorInitial.Diff(null, window.NodeId).Select(record => record.Value).OfType<SetRecord>().Any(item =>
        item.Id == input.NodeId && item.Property == PropertyId.InitialText && item.Value is "seed"),
    "initial text reaches new widget");
Throws<InvalidOperationException>(() => input.Text = "overwrite", "attached text belongs to the native editor");
Throws<ArgumentException>(() => input.Placeholder = "two\nlines", "single-line placeholder");
var textChanges = 0;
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
Check(edits is [SetRecord { Property: PropertyId.Text } change]
      && change.Id == output.NodeId && change.Value is "日本", "callback updates label without echoing the edit");
var oldInputId = input.NodeId;
editorPanel.Children.Remove(input);
editorPanel.Children.Add(input);
Check(
    input.NodeId > oldInputId && TreeSnapshot.Capture(window).Diff(edited, window.NodeId).Select(record => record.Value)
        .OfType<SetRecord>().Any(item =>
            item.Id == input.NodeId && item.Property == PropertyId.InitialText && item.Value is "日本"),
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
Check(pilotBatch.Select(record => record.Value).OfType<CreateRecord>().Select(item => item.WidgetKind).SequenceEqual(
        [WidgetKind.Window, WidgetKind.ScrollView, WidgetKind.StackPanel, WidgetKind.CheckBox, WidgetKind.Toggler]),
    "pilot control kinds reach the wire");
Check(pilotBatch.Select(record => record.Value).OfType<SetRecord>().Any(item => item.Id == scroll.NodeId
    && item.Property == PropertyId.Height && item.Value is 160f), "bounded scroll height");
Throws<InvalidOperationException>(() => scroll.Content = toggler, "scroll rejects parented children");
Check(scroll.Content == values, "failed scroll replacement preserves content");

var checkedChanges = 0;
checkBox.OnCheckedChanged = checkedValue =>
{
    Check(checkBox.IsChecked == checkedValue, "checkbox callback sees the new value");
    checkedChanges++;
};
toggler.IsChecked = true;
Check(checkedChanges == 0, "programmatic updates are silent");
var pendingPilot = TreeSnapshot.Capture(window);
Check(pendingPilot.Diff(pilotInitial, window.NodeId).Single() is SetRecord
      {
          Property: PropertyId.IsChecked, Value: true
      } write
      && write.Id == toggler.NodeId, "programmatic toggle generates one update");
pilotInitial.AcceptValueChange(checkBox.NodeId, PropertyId.IsChecked, true, pendingPilot);
((ICheckable)checkBox).ApplyCheckedChange(true);
Check(checkedChanges == 1 && TreeSnapshot.Capture(window).Diff(pendingPilot, window.NodeId).Count == 0,
    "native input is reflected in an unrelated pending snapshot without an echo");

checkBox.IsChecked = false;
var pendingWrite = TreeSnapshot.Capture(window);
pendingPilot.AcceptValueChange(checkBox.NodeId, PropertyId.IsChecked, false, null);
((ICheckable)checkBox).ApplyCheckedChange(false);
pendingPilot.AcceptValueChange(checkBox.NodeId, PropertyId.IsChecked, true, null);
((ICheckable)checkBox).ApplyCheckedChange(true);
Check(TreeSnapshot.Capture(window).Diff(pendingWrite, window.NodeId).Single() is SetRecord
    {
        Property: PropertyId.IsChecked, Value: true
    },
    "latest native input is reconciled after an explicit pending write");
scroll.Content = null;
Check(!values.IsAttached && TreeSnapshot.Capture(window).Diff(pendingWrite, window.NodeId).Single()
    is DeleteSubtreeRecord, "clearing scroll content detaches its subtree");
window.Detach();

var progress = new ProgressBar { Width = 200, Height = 6 };
var icon = new Icon { Name = "folder-symbolic", Width = 24 };
var image = new Image { Source = "Café.png", Height = 48 };
var slider = new Slider();
Check(progress.Value == 0 && slider.Value == 0 && new Icon().Name == "" && new Image().Source == "",
    "display and slider properties default to zero or empty");
Throws<ArgumentOutOfRangeException>(() => progress.Value = 1.5f, "progress is a fraction");
Throws<ArgumentOutOfRangeException>(() => slider.Value = float.NaN, "slider value is finite");
Throws<ArgumentException>(() => image.Source = "image\0.png", "image source is a protocol string");
window.Content = new StackPanel { Children = { progress, icon, image, slider } };
window.Attach(new Session(window));
var displayInitial = TreeSnapshot.Capture(window);
var displayRecords = displayInitial.Diff(null, window.NodeId);
Check(displayRecords.Select(record => record.Value).OfType<CreateRecord>().Select(record => record.WidgetKind)
        .SequenceEqual(
        [
            WidgetKind.Window, WidgetKind.StackPanel, WidgetKind.ProgressBar, WidgetKind.Icon, WidgetKind.Image,
            WidgetKind.Slider
        ]),
    "display and slider kinds reach the wire");
Check(displayRecords.Select(record => record.Value).OfType<SetRecord>().Any(record => record.Id == image.NodeId
        && record.Property == PropertyId.ImageSource && record.Value is "Café.png"),
    "image path reaches the wire");
var sliderChanges = 0;
slider.OnValueChanged = value =>
{
    Check(slider.Value == value, "slider callback sees the new value");
    sliderChanges++;
};
slider.Value = 0.25f;
var sliderWrite = TreeSnapshot.Capture(window);
Check(sliderChanges == 0, "programmatic slider assignments are silent");
displayInitial.AcceptValueChange(slider.NodeId, PropertyId.SliderValue, 0.75f, null);
slider.ApplyValueChange(0.75f);
Check(TreeSnapshot.Capture(window).Diff(sliderWrite, window.NodeId).Single()
        is SetRecord { Property: PropertyId.SliderValue, Value: 0.75f },
    "native slider input wins after ACK of an older explicit write");
var latest = TreeSnapshot.Capture(window);
progress.Value = 0.5f;
var displayWrite = TreeSnapshot.Capture(window);
latest.AcceptValueChange(slider.NodeId, PropertyId.SliderValue, 1f, displayWrite);
slider.ApplyValueChange(1);
Check(sliderChanges == 2 && TreeSnapshot.Capture(window).Diff(displayWrite, window.NodeId).Count == 0,
    "a native slider edit is carried into a pending batch for an unrelated property");
window.Detach();

var verticalSlider = new VerticalSlider { Width = 20, Height = 100, Value = 0.25f };
var identified = new IdContainer { Content = verticalSlider };
var section = new SettingsSection { Title = "Volume", Children = { identified } };
var list = new ListColumn { Children = { section } };
window.Content = list;
window.Attach(new Session(window));
var settingsTree = TreeSnapshot.Capture(window).Diff(null, window.NodeId);
Check(settingsTree.Select(record => record.Value).OfType<CreateRecord>().Select(record => record.WidgetKind)
        .SequenceEqual(
        [
            WidgetKind.Window, WidgetKind.ListColumn, WidgetKind.SettingsSection, WidgetKind.IdContainer,
            WidgetKind.VerticalSlider
        ]),
    "settings containers own their ordered children and vertical slider");
Check(settingsTree.Select(record => record.Value).OfType<SetRecord>().Any(record => record.Id == verticalSlider.NodeId
        && record.Property == PropertyId.Height && record.Value is 100f),
    "vertical slider height reaches the wire");
float? verticalInput = null;
verticalSlider.OnValueChanged = value => verticalInput = verticalSlider.Value == value ? value : null;
((ISliderValue)verticalSlider).ApplyValueChange(0.75f);
Check(verticalInput == 0.75f, "vertical slider callback sees the updated value");
identified.Content = null;
Check(!verticalSlider.IsAttached, "clearing identity container content detaches the child");
window.Detach();

var anchor = new MouseArea { Content = new TextBlock("Anchor") };
var popupContent = new NavBarToggle();
var popover = new Popover(anchor, popupContent) { IsOpen = true };
window.Content = popover;
window.Attach(new Session(window));
var overlayTree = TreeSnapshot.Capture(window).Diff(null, window.NodeId);
Check(overlayTree.Select(record => record.Value).OfType<InsertRecord>().Where(record => record.Parent == popover.NodeId)
        .Select(record => record.Child).SequenceEqual([anchor.NodeId, popupContent.NodeId]),
    "popover anchor and popup use ordered slots");
bool? openEvent = null;
popover.OnOpenChanged = value => openEvent = value;
((ICheckable)popover).ApplyCheckedChange(false);
Check(!popover.IsOpen && openEvent == false, "popover native dismissal updates IsOpen");
Throws<InvalidOperationException>(() => popover.Popup = anchor, "popover rejects sharing its anchor");
window.Detach();

var signals = 0;
var dispatcher = new Dispatcher(() =>
{
    signals++;
    return 0;
});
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
for (var i = 0; i < 65; i++)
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
Throws<InvalidOperationException>(() => failedWake.Post(() => throw new Exception("Rejected action ran")),
    "wake failure");
failedWake.Drain();

var full = new Dispatcher(() => 0);
for (var i = 0; i < 1024; i++)
    full.Post(() => { });
Throws<InvalidOperationException>(() => full.Post(() => { }), "queue backpressure");
full.Stop();

LayoutControlTests.Run();
MeasuredLayoutTests.Run();
MenuControlTests.Run();
SurfaceControlTests.Run();
DragControlTests.Run();
SelectionTests.Run();
TableControlTests.Run();
DisplayControlTests.Run();
var editor = new TextEditor { Text = "First\nSecond", Height = 120 };
window.Content = editor;
window.Attach(new Session(window));
var documentInitial = TreeSnapshot.Capture(window);
editor.Text = "First\nReplacement";
Check(TreeSnapshot.Capture(window).Diff(documentInitial, window.NodeId).Single() is
        SetRecord { Property: PropertyId.EditorText, Value: "First\nReplacement" },
    "multiline document can be replaced while attached");
string? editorEvent = null;
editor.OnTextChanged = _ => editorEvent = editor.Text;
editor.ApplyEdit("Native\nedit");
Check(editorEvent == "Native\nedit", "document callback observes the new text");
window.Detach();
var toaster = new Toaster { Content = new TextBlock("Toast anchor") };
var firstToast = toaster.Show("First toast");
window.Content = toaster;
window.Attach(new Session(window));
var toastAcknowledged = TreeSnapshot.Capture(window);
var secondToast = toaster.Show("Replacement toast");
ulong? dismissalEvent = null;
toaster.OnToastDismissed = id => dismissalEvent = id;
Check(toastAcknowledged.AcceptToastDismissal(toaster.NodeId, firstToast, null),
    "native dismissal clears the acknowledged toast");
toaster.ApplyDismissed(firstToast);
Check(toaster.ActiveToastId == secondToast && dismissalEvent is null,
    "a stale dismissal leaves the replacement active");
toaster.ApplyDismissed(secondToast);
Check(toaster.ActiveToastId is null && dismissalEvent == secondToast,
    "dismissal updates the model before invoking the callback");
window.Detach();
var picker = new ColorPicker { Color = new RgbColor(20, 40, 60) };
window.Content = picker;
window.Attach(new Session(window));
var colorAcknowledged = TreeSnapshot.Capture(window);
var colorEvents = new List<RgbColor>();
picker.OnColorChanged = _ => colorEvents.Add(picker.Color);
var pendingColor = new RgbColor(55, 65, 75);
picker.Color = pendingColor;
var colorPending = TreeSnapshot.Capture(window);
var nativeColor = new RgbColor(100, 90, 80);
colorAcknowledged.AcceptValueChange(picker.NodeId, PropertyId.Color, new RgbColorValue(nativeColor), null);
picker.ApplyColorChange(nativeColor);
Check(colorEvents.SequenceEqual([nativeColor]), "only native color updates invoke callbacks with the current color");
Check(TreeSnapshot.Capture(window).Diff(colorPending, window.NodeId).Single() is
        SetRecord { Property: PropertyId.Color, Value: RgbColorValue value } && value.Color == nativeColor,
    "pending color writes reconcile to the last native value");
window.Detach();

var owned = new StackPanel { Children = { new Button("Owned action") } };
var lazy = new Lazy { Content = owned };
Throws<InvalidOperationException>(() => owned.Children.Add(new TextBox()),
    "composition content limits apply to later descendants");
var wrapper = new RcElementWrapper { Content = new TextBlock("Owned text") };
window.Content = new StackPanel { Children = { lazy, wrapper } };
window.Attach(new Session(window));
var composition = TreeSnapshot.Capture(window).Diff(null, window.NodeId);
Check(composition.Select(record => record.Value).OfType<CreateRecord>()
          .Any(record => record.WidgetKind == WidgetKind.Lazy) &&
      composition.Select(record => record.Value).OfType<CreateRecord>()
          .Any(record => record.WidgetKind == WidgetKind.RcElementWrapper),
    "composition wrappers are distinct native nodes");
window.Detach();
Console.WriteLine("Managed tree and dispatcher checks passed.");

static void Check(bool condition, string description)
{
    if (!condition)
        throw new InvalidOperationException(description);
}

static void Throws<T>(Action action, string description) where T : Exception
{
    try
    {
        action();
    }
    catch (T)
    {
        return;
    }

    throw new InvalidOperationException($"Expected {typeof(T).Name}: {description}");
}

static void RunWorker(Action action)
{
    Exception? failure = null;
    var worker = new Thread(() =>
    {
        try
        {
            action();
        }
        catch (Exception error)
        {
            failure = error;
        }
    });
    worker.Start();
    worker.Join();
    if (failure is not null)
        throw new InvalidOperationException("Worker assertion failed.", failure);
}