using Cosmic.Net;
using Cosmic.Net.Controls;

var status = new TextBlock("Toggle either control.");
var checkbox = new CheckBox("CheckBox");
var toggler = new Toggler("Toggler");
checkbox.OnCheckedChanged = value => status.Text = $"CheckBox: {value}";
toggler.OnCheckedChanged = value => status.Text = $"Toggler: {value}";

var rows = new StackPanel { Spacing = 12 };
for (int number = 1; number <= 30; number++)
    rows.Children.Add(new TextBlock($"Row {number}"));

CosmicApp.Run(new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Cosmic.Net Control Pilot",
    Width = 480,
    Height = 420,
    Content = new StackPanel
    {
        Padding = 16,
        Spacing = 12,
        Children =
        {
            checkbox, toggler, status,
            new Button("Invert both from C#")
            {
                OnClick = () =>
                {
                    checkbox.IsChecked = !checkbox.IsChecked;
                    toggler.IsChecked = !toggler.IsChecked;
                    status.Text = "Programmatic update";
                }
            },
            new Button("Move last row to the top")
            {
                OnClick = () => rows.Children.Move(rows.Children.Count - 1, 0)
            },
            new ScrollView { Height = 180, Content = rows }
        }
    }
});
