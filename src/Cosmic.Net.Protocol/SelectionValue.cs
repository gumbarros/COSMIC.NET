namespace Cosmic.Net.Protocol;

public readonly record struct SelectionItem(ulong Id, string Text);

public sealed record SelectionValue
{
    public const int MaxItems = 256;
    public const int MaxPayloadBytes = 64 * 1024;

    public SelectionValue(IEnumerable<SelectionItem> items, ulong selectedId = 0)
        : this(CopyItems(items), selectedId)
    {
    }

    private SelectionValue(IReadOnlyList<SelectionItem> items, ulong selectedId)
    {
        Items = items;
        if (selectedId != 0 && !Contains(selectedId))
            throw new ProtocolException("Selected ID must name an item in the selection list.");
        SelectedId = selectedId;
    }

    public IReadOnlyList<SelectionItem> Items { get; }
    public ulong SelectedId { get; }

    public bool Contains(ulong id)
    {
        return Items.Any(item => item.Id == id);
    }

    public SelectionValue WithSelectedId(ulong selectedId)
    {
        return selectedId == SelectedId ? this : new SelectionValue(Items, selectedId);
    }

    public bool Equals(SelectionValue? other)
    {
        return ReferenceEquals(this, other)
               || other is not null && SelectedId == other.SelectedId && Items.SequenceEqual(other.Items);
    }

    public override int GetHashCode()
    {
        var hash = new HashCode();
        hash.Add(SelectedId);
        foreach (var item in Items)
            hash.Add(item);
        return hash.ToHashCode();
    }

    private static IReadOnlyList<SelectionItem> CopyItems(IEnumerable<SelectionItem> items)
    {
        ArgumentNullException.ThrowIfNull(items);
        var ids = new HashSet<ulong>();
        var copy = new List<SelectionItem>();
        var size = 12;
        foreach (var item in items)
        {
            if (copy.Count == MaxItems)
                throw new ProtocolException("Selection list exceeds 256 items.");
            if (item.Id == 0 || !ids.Add(item.Id))
                throw new ProtocolException("Selection item IDs must be unique and nonzero.");
            size += 12 + ProtocolCodec.SelectionLabelByteCount(item.Text);
            if (size > MaxPayloadBytes)
                throw new ProtocolException("Selection list exceeds the 64 KiB payload limit.");
            copy.Add(item);
        }

        return copy.AsReadOnly();
    }
}