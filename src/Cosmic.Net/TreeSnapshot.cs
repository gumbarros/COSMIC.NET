using Cosmic.Net.Controls;
using Cosmic.Net.Protocol;

namespace Cosmic.Net;

internal sealed class TreeSnapshot
{
    private readonly Dictionary<ulong, Node> nodes = new();

    internal static TreeSnapshot Capture(Window window)
    {
        if (window.Content is null)
            throw new InvalidOperationException("Window requires one content control.");
        var snapshot = new TreeSnapshot();
        snapshot.Capture(window);
        return snapshot;
    }

    private void Capture(Control control)
    {
        if (nodes.Count == 10_000)
            throw new InvalidOperationException("The widget tree exceeds 10,000 nodes.");
        var children = control.ChildrenInOrder.ToArray();
        nodes.Add(control.NodeId, new Node(control, control.Parent?.NodeId,
            children.Select(child => child.NodeId).ToArray(), new(control.Properties)));
        foreach (var child in children)
            Capture(child);
    }

    internal Control? Find(ulong id) => nodes.TryGetValue(id, out var node) ? node.Control : null;

    internal void AcceptCheckedChange(ulong id, bool value, TreeSnapshot? pending)
    {
        const PropertyId property = PropertyId.IsChecked;
        var current = nodes[id].Properties;
        var confirmed = new BoolValue(value);

        // A queued Set will overwrite this native change at its ACK.
        // Carry the input into the pending snapshot only if that batch left the value alone.
        if (pending is not null && pending.nodes.TryGetValue(id, out var next))
            next.Properties[property] = confirmed;

        current[property] = confirmed;
    }

    internal IReadOnlyList<ProtocolRecord> Diff(TreeSnapshot? previous, ulong root)
    {
        var records = new List<ProtocolRecord>();
        if (previous is not null)
        {
            foreach (var (id, old) in previous.nodes)
            {
                if (!nodes.ContainsKey(id) && old.Parent is { } parent && nodes.ContainsKey(parent))
                    records.Add(new DeleteSubtreeRecord(id));
            }
        }
        // A pre-order traversal need not match allocation order after Move.
        foreach (var (id, node) in nodes.OrderBy(pair => pair.Key))
        {
            Node? old = null;
            if (previous is null || !previous.nodes.TryGetValue(id, out old))
                records.Add(new CreateRecord(id, node.Control.Kind));
            foreach (var (property, value) in node.Properties)
            {
                // A native edit updates the value used if this control is attached again.
                if (property == PropertyId.InitialText && old is not null)
                    continue;
                if (old is null || !old.Properties.TryGetValue(property, out var oldValue) || oldValue != value)
                    records.Add(new SetRecord(id, property, value));
            }
        }
        foreach (var (id, node) in nodes)
        {
            var order = previous is not null && previous.nodes.TryGetValue(id, out var old)
                ? old.Children.Where(nodes.ContainsKey).ToList() : [];
            for (int index = 0; index < node.Children.Length; index++)
            {
                var child = node.Children[index];
                int from = order.IndexOf(child);
                if (from == index)
                    continue;
                if (from < 0)
                    records.Add(new InsertRecord(id, child, (uint)index));
                else
                {
                    records.Add(new MoveRecord(child, (uint)index));
                    order.RemoveAt(from);
                }
                order.Insert(index, child);
            }
        }
        if (previous is null)
            records.Add(new SetRootRecord(root));
        return records;
    }

    private sealed record Node(Control Control, ulong? Parent, ulong[] Children, Dictionary<PropertyId, ProtocolValue> Properties);
}
