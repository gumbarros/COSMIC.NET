namespace Cosmic.Net.Protocol;

public readonly record struct SelectionGroupInfo(ushort ItemCount, string Title);

public sealed record SelectionGroupsValue : ProtocolValue
{
    public const int MaxGroups = 64;
    public const int MaxPayloadBytes = 16 * 1024;

    public SelectionGroupsValue(IEnumerable<SelectionGroupInfo> groups) : base(ValueType.GroupedSelection)
    {
        ArgumentNullException.ThrowIfNull(groups);
        var copy = new List<SelectionGroupInfo>();
        int count = 0;
        int size = 2;
        foreach (var group in groups)
        {
            if (copy.Count == MaxGroups)
                throw new ProtocolException("Selection layout exceeds 64 groups.");
            count += group.ItemCount;
            if (group.ItemCount == 0 || count > SelectionValue.MaxItems)
                throw new ProtocolException("Selection groups must contain 1..256 options in total.");
            size += 6 + ProtocolCodec.SelectionLabelByteCount(group.Title);
            if (size > MaxPayloadBytes)
                throw new ProtocolException("Selection layout exceeds the 16 KiB payload limit.");
            copy.Add(group);
        }
        Groups = copy.AsReadOnly();
    }

    public IReadOnlyList<SelectionGroupInfo> Groups { get; }

    public bool Equals(SelectionGroupsValue? other) => ReferenceEquals(this, other)
        || other is not null && Groups.SequenceEqual(other.Groups);

    public override int GetHashCode()
    {
        var hash = new HashCode();
        foreach (var group in Groups)
            hash.Add(group);
        return hash.ToHashCode();
    }
}
