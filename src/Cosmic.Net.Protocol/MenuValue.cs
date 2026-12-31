namespace Cosmic.Net.Protocol;

public enum MenuItemKind : byte
{
    Command = 1,
    Folder = 2,
    Separator = 3
}

public readonly record struct MenuItem(ulong Id, ulong ParentId, MenuItemKind Kind, bool IsEnabled, string Label)
{
    public static MenuItem Command(ulong id, ulong parentId, string label, bool enabled = true)
    {
        return new MenuItem(id, parentId, MenuItemKind.Command, enabled, label);
    }

    public static MenuItem Folder(ulong id, ulong parentId, string label)
    {
        return new MenuItem(id, parentId, MenuItemKind.Folder, true, label);
    }

    public static MenuItem Separator(ulong id, ulong parentId)
    {
        return new MenuItem(id, parentId, MenuItemKind.Separator, false, "");
    }
}

public sealed record MenuValue
{
    public const int MaxItems = 128;
    public const int MaxDepth = 8;
    public const int MaxLabelBytes = 256;

    public MenuValue(IEnumerable<MenuItem> items)
    {
        ArgumentNullException.ThrowIfNull(items);
        var copy = new List<MenuItem>();
        var ids = new HashSet<ulong>();
        var emptyFolders = new HashSet<ulong>();
        var ancestors = new List<ulong> { 0 };
        foreach (var item in items)
        {
            if (copy.Count == MaxItems)
                throw new ProtocolException("Menus allow up to 128 items.");
            var parent = ancestors.LastIndexOf(item.ParentId);
            if (parent < 0 || parent >= MaxDepth)
                throw new ProtocolException("Menu items must be ordered by subtree with at most eight levels.");
            ancestors.RemoveRange(parent + 1, ancestors.Count - parent - 1);
            if (item.Id == 0 || !ids.Add(item.Id))
                throw new ProtocolException("Menu item IDs must be unique and nonzero.");
            if (ProtocolCodec.SelectionLabelByteCount(item.Label) > MaxLabelBytes)
                throw new ProtocolException("Menu labels allow up to 256 UTF-8 bytes.");

            emptyFolders.Remove(item.ParentId);
            switch (item.Kind)
            {
                case MenuItemKind.Command when item.Label.Length != 0:
                    break;
                case MenuItemKind.Folder when item.IsEnabled && item.Label.Length != 0:
                    emptyFolders.Add(item.Id);
                    ancestors.Add(item.Id);
                    break;
                case MenuItemKind.Separator when !item.IsEnabled && item.Label.Length == 0:
                    break;
                default:
                    throw new ProtocolException("Invalid menu item type, label, or enable state.");
            }

            copy.Add(item);
        }

        if (emptyFolders.Count != 0)
            throw new ProtocolException("Menu folders must contain an item.");
        Items = copy.AsReadOnly();
    }

    public IReadOnlyList<MenuItem> Items { get; }

    public bool Equals(MenuValue? other)
    {
        return ReferenceEquals(this, other)
               || other is not null && Items.SequenceEqual(other.Items);
    }

    public override int GetHashCode()
    {
        var hash = new HashCode();
        foreach (var item in Items)
            hash.Add(item);
        return hash.ToHashCode();
    }
}

public static partial class ProtocolCodec
{
    private ref partial struct Cursor
    {
        public MenuValue Menu()
        {
            var count = U16();
            if (count > MenuValue.MaxItems || count > (data.Length - offset) / 22)
                throw new ProtocolException("Invalid menu item count.");
            var items = new MenuItem[count];
            for (var i = 0; i < items.Length; i++)
                items[i] = new MenuItem(NonzeroU64(), U64(), (MenuItemKind)Take(1)[0], Bool(), String());
            return new MenuValue(items);
        }
    }
}