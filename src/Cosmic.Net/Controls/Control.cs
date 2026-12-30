using System.Text;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

internal interface ICheckable
{
    void ApplyCheckedChange(bool value);
}

public abstract class Control
{
    private static readonly UTF8Encoding Utf8 = new(false, true);
    private readonly Dictionary<PropertyId, ProtocolValue> properties = [];

    internal Session? Session { get; private set; }
    internal ulong NodeId { get; private set; }
    internal Control? Parent { get; private set; }
    internal abstract WidgetKind Kind { get; }
    internal virtual IEnumerable<Control> ChildrenInOrder => [];
    internal IReadOnlyDictionary<PropertyId, ProtocolValue> Properties => properties;

    public bool IsAttached => Session is not null;

    internal void VerifyAccess() => Session?.Dispatcher.VerifyAccess();

    internal void Attach(Session session, int depth = 1)
    {
        if (depth > 128)
            throw new InvalidOperationException("Widget tree exceeds 128 levels.");
        NodeId = session.AllocateId();
        Session = session;
        foreach (var child in ChildrenInOrder)
            child.Attach(session, depth + 1);
    }

    internal void Detach()
    {
        Session = null;
        NodeId = 0;
        foreach (var child in ChildrenInOrder)
            child.Detach();
    }

    internal void ValidateChild(Control child)
    {
        VerifyAccess();
        ArgumentNullException.ThrowIfNull(child);
        if (child.Parent is not null || child.IsAttached || child is Window)
            throw new InvalidOperationException("Child must be unparented and cannot be a Window.");
        int depth = 1;
        for (Control? ancestor = this; ancestor is not null; ancestor = ancestor.Parent)
        {
            if (ReferenceEquals(ancestor, child))
                throw new InvalidOperationException("A control cannot contain itself.");
            depth++;
        }
        if (depth + child.SubtreeDepth() - 1 > 128)
            throw new InvalidOperationException("Widget tree exceeds 128 levels.");
    }

    private int SubtreeDepth() => 1 + ChildrenInOrder.Select(child => child.SubtreeDepth()).DefaultIfEmpty(0).Max();

    internal void Adopt(Control child)
    {
        child.Parent = this;
        if (Session is { } session)
            child.Attach(session);
    }

    internal static void Release(Control child)
    {
        child.Parent = null;
        child.Detach();
    }

    private protected void SetContent(ref Control? content, Control? value)
    {
        VerifyAccess();
        if (ReferenceEquals(content, value))
            return;
        if (value is not null)
            ValidateChild(value);
        if (content is not null)
            Release(content);
        content = value;
        if (value is not null)
            Adopt(value);
    }

    private protected bool Boolean(PropertyId property) =>
        properties.TryGetValue(property, out var value) && value is BoolValue { Value: true };

    private protected string String(PropertyId property) =>
        properties.TryGetValue(property, out var value) && value is StringValue text ? text.Value : "";

    private protected void SetString(PropertyId property, string value)
    {
        ArgumentNullException.ThrowIfNull(value);
        if (value.Contains('\0') || Utf8.GetByteCount(value) > ProtocolCodec.MaxStringBytes)
            throw new ArgumentException("Text must fit the protocol UTF-8 limit and exclude NUL.", nameof(value));
        Set(property, new StringValue(value));
    }

    private protected float? Number(PropertyId property) =>
        properties.TryGetValue(property, out var value) && value is Float32Value number ? number.Value : null;

    private protected void SetNumber(PropertyId property, float? value, float maximum, bool zeroAllowed)
    {
        VerifyAccess();
        if (value is not { } number)
        {
            if (IsAttached && properties.ContainsKey(property))
                throw new InvalidOperationException("Resetting this property after attach requires a new control.");
            properties.Remove(property);
            return;
        }
        if (!float.IsFinite(number) || number < 0 || (!zeroAllowed && number == 0) || number > maximum)
            throw new ArgumentOutOfRangeException(nameof(value));
        Set(property, new Float32Value(number));
    }

    private protected void Set(PropertyId property, ProtocolValue value)
    {
        VerifyAccess();
        properties[property] = value;
    }
}
