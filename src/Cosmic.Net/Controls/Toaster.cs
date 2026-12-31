using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed class Toaster : Control
{
    private static readonly System.Text.UTF8Encoding Utf8 = new(false, true);
    private Control? content;
    private ulong latestId;
    private Action<ulong>? onToastDismissed;

    internal override WidgetKind Kind => WidgetKind.Toaster;
    internal override IEnumerable<Control> ChildrenInOrder => content is { } child ? [child] : [];

    public Control? Content
    {
        get => content;
        set => SetContent(ref content, value);
    }

    public ulong? ActiveToastId => Properties.TryGetValue(PropertyId.ToastState, out var value)
                                   && value is ToastValue { Id: > 0 } toast
        ? toast.Id
        : null;

    public Action<ulong>? OnToastDismissed
    {
        get => onToastDismissed;
        set
        {
            VerifyAccess();
            onToastDismissed = value;
        }
    }

    public ulong Show(string text)
    {
        VerifyAccess();
        ArgumentException.ThrowIfNullOrEmpty(text);
        if (text.Contains('\0') || Utf8.GetByteCount(text) > ProtocolCodec.MaxStringBytes)
            throw new ArgumentException("Toast text must fit the protocol UTF-8 limit and exclude NUL.", nameof(text));
        var id = checked(latestId + 1);
        Set(PropertyId.ToastState, new ToastValue(id, text));
        latestId = id;
        return id;
    }

    public void Dismiss()
    {
        Set(PropertyId.ToastState, new ToastValue(0, ""));
    }

    internal void ApplyDismissed(ulong id)
    {
        if (ActiveToastId != id)
            return;
        Dismiss();
        onToastDismissed?.Invoke(id);
    }
}