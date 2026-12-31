# COSMIC.NET

> **Status: established development project.** See the [roadmap](docs/roadmap.md) for current work.

.NET desktop framework for applications using real libcosmic controls. Idiomatic public C# API, with rendering and the event loop in Rust. No WebView, HTML, or visual reimplementation of controls.

## API overview

```csharp
using Cosmic.Net;
using Cosmic.Net.Controls;

var label = new TextBlock("Hello, COSMIC!");

CosmicApp.Run(new Window
{
    Id = "org.example.CosmicNetHello",
    Title = "My application",
    Content = new StackPanel
    {
        Spacing = 12,
        Children =
        {
            label,
            new Button("Save")
            {
                OnClick = () => label.Text = "Saved!"
            }
        }
    }
});
```

## Principles

- .NET 11. Linux x64/Wayland is the supported baseline.
- Real libcosmic controls, preserving native theming and accessibility.
- Rust owns the event loop and rendering model; C# owns application logic.
- Narrow C ABI, versioned binary buffers, and atomic transactions.
- MVVM, XAML, and Native AOT extend the established core without changing its ownership model.
- Use measured metrics; never claim Rust equivalence without a comparison.

## Repository map

| Document | Purpose |
| --- | --- |
| [Product](docs/product.md) | Scope and developer experience |
| [Architecture](docs/architecture.md) | Components and responsibilities |
| [Interop](docs/interop.md) | ABI, ownership, lifecycle, and dispatcher |
| [Public API](docs/public-api.md) | Controls, events, threading, and MVVM |
| [Control migration](docs/control-generation.md) | Upstream inventory, protocol ID generation, and validation |
| [Renderer](docs/rendering.md) | MVU, reconciliation, and identity |
| [Protocol](contracts/protocol.md) | Binary v0.5 specification, wire format, and events |
| [C header](contracts/cosmic_bridge.h) | ABI contract |
| [Performance](docs/performance.md) | Budgets and benchmark plan |
| [Quality and security](docs/quality.md) | Tests, robustness, DI, risks, and release gates |
| [Distribution](docs/distribution.md) | NuGet, dependencies, and compatibility |
| [Roadmap](docs/roadmap.md) | Current milestones and backlog |
| [Decisions](docs/adr/README.md) | Decision records and open questions |
| [Technical references](docs/references.md) | Primary documentation and references |
