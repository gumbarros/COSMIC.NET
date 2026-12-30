using Cosmic.Net;
using Cosmic.Net.Controls;

var status = new TextBlock("Edite um campo");
var preview = new TextBlock();
var first = new TextBox("Olá") { Placeholder = "Primeiro campo" };
var second = new TextBox("COSMIC") { Placeholder = "Segundo campo" };

first.OnTextChanged = text =>
{
    status.Text = "Editado no primeiro campo";
    preview.Text = text;
};
second.OnTextChanged = text =>
{
    status.Text = "Editado no segundo campo";
    preview.Text = text;
};

var panel = new StackPanel { Spacing = 12, Padding = 16, Children = { first, second, status, preview } };
panel.Children.Add(new Button("Inverter campos") { OnClick = () => panel.Children.Move(0, 1) });

CosmicApp.Run(new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "Cosmic.Net — TextBox",
    Width = 460,
    Height = 300,
    Content = panel,
});
