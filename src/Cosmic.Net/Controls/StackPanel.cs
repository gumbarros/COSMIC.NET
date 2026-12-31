using System.Collections.ObjectModel;
using Cosmic.Net.Controls.Abstractions;
using Cosmic.Net.Protocol;

namespace Cosmic.Net.Controls;

public enum Orientation : ushort
{
    Vertical,
    Horizontal
}

public sealed class StackPanel : Control
{
    public StackPanel()
    {
        Children = new ControlCollection(this);
    }

    internal override WidgetKind Kind => WidgetKind.StackPanel;
    internal override IEnumerable<Control> ChildrenInOrder => Children;

    public ControlCollection Children { get; }

    public float Spacing
    {
        get => Number(PropertyId.Spacing) ?? 0;
        set => SetNumber(PropertyId.Spacing, value, 4096, true);
    }

    public float Padding
    {
        get => Number(PropertyId.Padding) ?? 0;
        set => SetNumber(PropertyId.Padding, value, 4096, true);
    }

    public Orientation Orientation
    {
        get => Properties.TryGetValue(PropertyId.Orientation, out var value) && value is ushort orientation
            ? (Orientation)orientation
            : Orientation.Vertical;
        set
        {
            if (value is not (Orientation.Vertical or Orientation.Horizontal))
                throw new ArgumentOutOfRangeException(nameof(value));
            Set(PropertyId.Orientation, (ushort)value);
        }
    }

    public sealed class ControlCollection : Collection<Control>
    {
        private readonly Control owner;

        internal ControlCollection(Control owner)
        {
            this.owner = owner;
        }

        public void Move(int fromIndex, int toIndex)
        {
            owner.VerifyAccess();
            if ((uint)toIndex >= (uint)Count)
                throw new ArgumentOutOfRangeException(nameof(toIndex));
            var child = this[fromIndex];
            Items.RemoveAt(fromIndex);
            Items.Insert(toIndex, child);
        }

        protected override void InsertItem(int index, Control item)
        {
            owner.ValidateChild(item);
            base.InsertItem(index, item);
            owner.Adopt(item);
        }

        protected override void SetItem(int index, Control item)
        {
            owner.VerifyAccess();
            var old = this[index];
            if (ReferenceEquals(item, old))
                return;
            owner.ValidateChild(item);
            base.SetItem(index, item);
            Release(old);
            owner.Adopt(item);
        }

        protected override void RemoveItem(int index)
        {
            owner.VerifyAccess();
            var old = this[index];
            base.RemoveItem(index);
            Release(old);
        }

        protected override void ClearItems()
        {
            owner.VerifyAccess();
            foreach (var child in Items)
                Release(child);
            base.ClearItems();
        }
    }
}