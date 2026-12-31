using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public sealed record OptionGroup(string Title, IEnumerable<SelectionOption> Options);

public sealed class GroupedDropdown : SelectionControl
{
    internal override WidgetKind Kind => WidgetKind.GroupedDropdown;

    public override void SetItems(IEnumerable<SelectionOption> options)
    {
        VerifyAccess();
        ArgumentNullException.ThrowIfNull(options);
        var items = options.Take(SelectionValue.MaxItems + 1).ToArray();
        SetGroups(items.Length == 0 ? [] : [new OptionGroup("", items)]);
    }

    public void SetGroups(IEnumerable<OptionGroup> groups)
    {
        VerifyAccess();
        ArgumentNullException.ThrowIfNull(groups);
        var items = new List<SelectionItem>();
        var layout = new List<SelectionGroupInfo>();
        foreach (var group in groups)
        {
            ArgumentNullException.ThrowIfNull(group);
            ArgumentNullException.ThrowIfNull(group.Options);
            if (layout.Count == SelectionGroupsValue.MaxGroups)
                throw new ArgumentException("A dropdown can contain up to 64 groups.", nameof(groups));

            int start = items.Count;
            foreach (var item in group.Options)
            {
                if (items.Count == SelectionValue.MaxItems)
                    throw new ArgumentException("A dropdown can contain up to 256 options.", nameof(groups));
                items.Add(new SelectionItem(item.Id, item.Text));
            }
            layout.Add(new SelectionGroupInfo((ushort)(items.Count - start), group.Title));
        }

        SelectionValue options;
        SelectionGroupsValue groupLayout;
        try
        {
            options = new SelectionValue(items);
            groupLayout = new SelectionGroupsValue(layout);
        }
        catch (ProtocolException error)
        {
            throw new ArgumentException(error.Message, nameof(groups), error);
        }

        ReplaceItems(options);
        Set(PropertyId.SelectionGroups, groupLayout);
    }
}
