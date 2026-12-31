using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Text;
using Cosmic.Net.Controls;
using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Interop;
using Cosmic.Net.Protocol;

namespace Cosmic.Net;

internal sealed class Session
{
    private const int InvalidState = -3;
    private const int CallbackError = -8;
    private readonly Window window;
    private ulong handle;
    private ulong highestId;
    private ulong batchSequence;
    private ulong eventSequence;
    private ulong revision;
    private TreeSnapshot? pending;
    private readonly HashSet<(ulong, PropertyId)> pendingValueWrites = [];
    private TreeSnapshot? acknowledged;
    private ExceptionDispatchInfo? failure;
    private bool ready;
    private bool closing;
    private bool closed;

    internal Session(Window window)
    {
        this.window = window;
        Dispatcher = new Dispatcher(() => Native.Wake(handle));
    }

    internal Dispatcher Dispatcher { get; }

    internal ulong AllocateId()
    {
        return checked(++highestId);
    }

    internal void RequestStop()
    {
        var result = Native.RequestStop(handle);
        if (result is not (0 or InvalidState))
            Check(result, "request_stop");
    }

    internal unsafe void Run()
    {
        if (window.IsAttached || window.Content is null)
            throw new InvalidOperationException("The Window needs its own content before Run.");
        if (Native.GetAbiVersion() != Native.AbiVersion)
            throw new InvalidOperationException("Unexpected Cosmic.Net ABI version.");

        var original = SynchronizationContext.Current;
        var reference = GCHandle.Alloc(this);
        try
        {
            var idBuffer = new UTF8Encoding(false, true).GetBytes(window.Id);
            fixed (byte* id = idBuffer)
            {
                Check(Native.Create(id, (nuint)idBuffer.Length, &Callback,
                    GCHandle.ToIntPtr(reference), out handle), "create");
            }

            window.Attach(this);
            Flush();
            SynchronizationContext.SetSynchronizationContext(new Dispatcher.Context(Dispatcher));
            var result = Native.Run(handle);
            failure?.Throw();
            Check(result, "run");
            if (!ready || !closed)
                throw new InvalidOperationException("The native window lifecycle did not complete.");
        }
        finally
        {
            Dispatcher.Stop();
            SynchronizationContext.SetSynchronizationContext(original);
            if (window.IsAttached)
                window.Detach();
            if (handle != 0)
                Check(Native.Destroy(handle), "destroy");
            reference.Free();
        }
    }

    private unsafe void Flush()
    {
        if (pending is not null || closing)
            return;
        var next = TreeSnapshot.Capture(window);
        var records = next.Diff(acknowledged, window.NodeId);
        if (records.Count == 0)
            return;
        var sequence = checked(batchSequence + 1);
        var buffer = ProtocolCodec.Encode(new BatchFrame(sequence, revision, records));
        fixed (byte* data = buffer)
        {
            Check(Native.Submit(handle, data, (nuint)buffer.Length), "submit");
        }

        batchSequence = sequence;
        pending = next;
        foreach (var record in records)
            if (record is SetRecord
                {
                    Property: PropertyId.IsChecked or PropertyId.SliderValue or PropertyId.SelectionState
                    or PropertyId.CalendarDate or PropertyId.EditorText or PropertyId.ToastState
                    or PropertyId.TableState
                    or PropertyId.Color
                } write)
                pendingValueWrites.Add((write.Id, write.Property));
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int Callback(nint context, byte* data, nuint length)
    {
        Session? session = null;
        try
        {
            session = (Session?)GCHandle.FromIntPtr(context).Target;
            if (session is null || data == null || length is 0 or > ProtocolCodec.MaxFrameSize)
                return CallbackError;
            session.OnEvent(ProtocolCodec.Decode(new ReadOnlySpan<byte>(data, (int)length)));
            return 0;
        }
        catch (Exception error)
        {
            if (session is not null)
                session.failure ??= ExceptionDispatchInfo.Capture(error);
            return CallbackError;
        }
    }

    private void OnEvent(ProtocolFrame decoded)
    {
        Dispatcher.VerifyAccess();
        if (closed || decoded is not EventFrame frame || frame.Sequence != checked(eventSequence + 1))
            throw new InvalidOperationException("Unexpected event sequence.");
        eventSequence = frame.Sequence;
        if (frame.Event is AckRecord ack)
        {
            if (pending is null || ack.BatchSequence != batchSequence || frame.Revision != checked(revision + 1))
                throw new InvalidOperationException("ACK does not match the submitted batch.");
            acknowledged = pending;
            pending = null;
            pendingValueWrites.Clear();
            revision = frame.Revision;
        }
        else
        {
            if (frame.Revision != revision)
                throw new InvalidOperationException("Event revision does not match the acknowledged tree.");
            switch (frame.Event)
            {
                case ReadyRecord when !ready && acknowledged is not null:
                    ready = true;
                    window.NotifyOpened();
                    break;
                case WakeRecord when ready && !closing:
                    Dispatcher.Drain();
                    break;
                case ClickRecord click when ready && !closing:
                    if (acknowledged?.Find(click.WidgetId) is { } clicked && clicked.NodeId == click.WidgetId)
                        switch (clicked)
                        {
                            case Button { IsEnabled: true } button: button.Click(); break;
                            case Warning warning: warning.Dismiss(); break;
                            case MouseArea { IsEnabled: true } area: area.Click(); break;
                            case Cards { IsExpanded: true, Children.Count: >= 2 } cards: cards.ClearRequested(); break;
                        }

                    break;
                case TextChangedRecord edit when ready && !closing:
                    if (acknowledged?.Find(edit.WidgetId) is TextBox textBox && textBox.NodeId == edit.WidgetId)
                        textBox.ApplyEdit(edit.Text);
                    break;
                case EditorTextChangedRecord edit when ready && !closing:
                    if (acknowledged?.Find(edit.WidgetId) is TextEditor editor && editor.NodeId == edit.WidgetId)
                    {
                        AcceptValueChange(edit.WidgetId, PropertyId.EditorText, edit.Text);
                        editor.ApplyEdit(edit.Text);
                    }

                    break;
                case ColorChangedRecord change when ready && !closing:
                    if (acknowledged?.Find(change.WidgetId) is ColorPicker picker && picker.NodeId == change.WidgetId)
                    {
                        AcceptValueChange(change.WidgetId, PropertyId.Color, new RgbColorValue(change.Color));
                        picker.ApplyColorChange(change.Color);
                    }

                    break;
                case ToastDismissedRecord dismissal when ready && !closing:
                    if (acknowledged?.Find(dismissal.WidgetId) is Toaster toaster &&
                        toaster.NodeId == dismissal.WidgetId
                        && acknowledged.AcceptToastDismissal(dismissal.WidgetId, dismissal.ToastId,
                            pendingValueWrites.Contains((dismissal.WidgetId, PropertyId.ToastState)) ? null : pending))
                        toaster.ApplyDismissed(dismissal.ToastId);
                    break;
                case DragStateChangedRecord drag when ready && !closing:
                    if (acknowledged?.Find(drag.WidgetId) is DndSource source && source.NodeId == drag.WidgetId)
                        source.NotifyDrag(drag.Phase);
                    break;
                case TextDroppedRecord drop when ready && !closing:
                    if (acknowledged?.Find(drop.WidgetId) is DndDestination destination &&
                        destination.NodeId == drop.WidgetId)
                        destination.NotifyDrop(drop.Text);
                    break;
                case ReorderRequestedRecord reorder when ready && !closing:
                    if (acknowledged?.Find(reorder.WidgetId) is ReorderableFlexRow row
                        && row.NodeId == reorder.WidgetId
                        && acknowledged.HasCurrentChildOrder(row))
                        row.NotifyReorder(reorder.ChildOrder);
                    break;
                case CheckedChangedRecord change when ready && !closing:
                    if (acknowledged?.Find(change.WidgetId) is { } control
                        && control.NodeId == change.WidgetId && control is ICheckable checkable)
                    {
                        AcceptValueChange(change.WidgetId, PropertyId.IsChecked, change.IsChecked);
                        checkable.ApplyCheckedChange(change.IsChecked);
                    }

                    break;
                case SliderChangedRecord change when ready && !closing:
                    if (acknowledged?.Find(change.WidgetId) is { } slider && slider.NodeId == change.WidgetId
                                                                          && slider is ISliderValue sliderValue)
                    {
                        AcceptValueChange(change.WidgetId, PropertyId.SliderValue, change.Value);
                        sliderValue.ApplyValueChange(change.Value);
                    }

                    break;
                case PaneResizedRecord change when ready && !closing:
                    if (acknowledged?.Find(change.WidgetId) is PaneGrid paneGrid && paneGrid.NodeId == change.WidgetId)
                    {
                        AcceptValueChange(change.WidgetId, PropertyId.PaneRatio, change.Ratio);
                        paneGrid.ApplyResize(change.Ratio);
                    }

                    break;
                case RectangleChangedRecord change when ready && !closing:
                    if (acknowledged?.Find(change.WidgetId) is RectangleTrackingContainer tracker
                        && tracker.NodeId == change.WidgetId)
                        tracker.ApplyBounds(new ControlBounds(change.X, change.Y, change.Width, change.Height));
                    break;
                case MenuInvokedRecord invoke when ready && !closing:
                    if (acknowledged?.Find(invoke.WidgetId) is MenuControl menu && menu.NodeId == invoke.WidgetId)
                        menu.InvokeCommand(invoke.CommandId);
                    break;
                case SelectionChangedRecord change when ready && !closing:
                    if (acknowledged?.Find(change.WidgetId) is SelectionControl selector &&
                        selector.NodeId == change.WidgetId
                        && acknowledged.AcceptSelectionChange(change.WidgetId, change.ItemId,
                            pendingValueWrites.Contains((change.WidgetId, PropertyId.SelectionState)) ? null : pending))
                        selector.ApplySelectionChange(change.ItemId);
                    else if (acknowledged?.Find(change.WidgetId) is TableControl table &&
                             table.NodeId == change.WidgetId
                             && acknowledged.AcceptTableSelectionChange(change.WidgetId, change.ItemId,
                                 pendingValueWrites.Contains((change.WidgetId, PropertyId.TableState))
                                     ? null
                                     : pending))
                        table.ApplySelectionChange(change.ItemId);
                    break;
                case CalendarDateChangedRecord change when ready && !closing:
                    if (acknowledged?.Find(change.WidgetId) is Calendar calendar && calendar.NodeId == change.WidgetId)
                    {
                        AcceptValueChange(change.WidgetId, PropertyId.CalendarDate, new CalendarDateValue(change.Date));
                        calendar.ApplyDateChange(change.Date);
                    }

                    break;
                case CloseRequestedRecord when !closing:
                    closing = true;
                    Dispatcher.Stop();
                    window.NotifyCloseRequested();
                    break;
                case ClosedRecord:
                    closed = closing = true;
                    Dispatcher.Stop();
                    window.NotifyClosed();
                    break;
                case RejectRecord reject:
                    failure = ExceptionDispatchInfo.Capture(
                        new InvalidOperationException(
                            $"Batch {reject.BatchSequence} rejected ({reject.Status}): {reject.Message}"));
                    closing = true;
                    Dispatcher.Stop();
                    break;
                case FatalRecord fatal:
                    failure = ExceptionDispatchInfo.Capture(
                        new InvalidOperationException($"Native failure ({fatal.Status}): {fatal.Message}"));
                    closing = true;
                    Dispatcher.Stop();
                    break;
                default:
                    throw new InvalidOperationException("Event is out of lifecycle order.");
            }
        }

        if (ready)
            Flush();
    }

    private void AcceptValueChange(ulong id, PropertyId property, ProtocolValue value)
    {
        acknowledged!.AcceptValueChange(id, property, value,
            pendingValueWrites.Contains((id, property)) ? null : pending);
    }

    private static void Check(int result, string operation)
    {
        if (result != 0)
            throw new InvalidOperationException($"Cosmic.Net {operation} failed ({result}).");
    }
}