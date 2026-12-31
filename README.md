# ![COSMIC.NET](docs/images/cosmic-net-logo.svg)

> **Status: established development project.** See the [roadmap](docs/roadmap.md) for current work.

.NET desktop framework for applications using real [libcosmic](https://github.com/pop-os/libcosmic) controls. Idiomatic public C# API, with rendering and the event loop in Rust.

[![Cosmic.Net Gallery overview running on COSMIC, with a live waveform and interactive audio settings](docs/images/gallery.png)](samples/Gallery)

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

## Performance vs Avalonia

Stateful TODO, **100 tasks**, .NET 11 Release/JIT, Pop!_OS 26.04, Intel Core 7 150U. Both apps use native Wayland (opt-in on Avalonia 12.2.2). The same state model and unvirtualized control hierarchy run in each app.

### Desktop application measurements

Twenty warm-cache fresh-process startups and five 30-second idle/update runs per framework; values below are medians. Startup ends when the COSMIC compositor lists the mapped window.

| Metric | Cosmic.Net | Avalonia 12.2.2 |
| --- | ---: | ---: |
| Compositor-listed startup | **104.5 ms** | 964.6 ms |
| Idle process RSS | **79.6 MiB** | 249.8 MiB |
| Idle process PSS | **56.7 MiB** | 143.4 MiB |
| Process CPU for 300 full-list toggles over 10 s | 2.12 CPU s | 2.36 CPU s |

In this workload, Cosmic's mapped-window startup latency was **9.2× lower**, with **68% less idle RSS**. Update CPU varied across runs; the full report includes every pair and its range.

### Managed-tree microbenchmarks

BenchmarkDotNet 0.16.0-preview.2: three isolated launches, 30 measured iterations per case, all outliers retained. Mean time for a full 100-task list:

| Detached operation | Cosmic.Net | Avalonia 12.2.2 |
| --- | ---: | ---: |
| Construct controls | 51.71 µs | 351.64 µs |
| Toggle every task | 1.57 µs | 25.04 µs |
| Filter and rebuild | 33.29 µs | 259.82 µs |

[Results, variability and known failures](benchmarks/Todo/comparison-v2.md) · [Apps and reproduction commands](benchmarks/Todo/README.md)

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

## License

COSMIC.NET is licensed under the [MIT License](LICENSE). Third-party components and trademarks remain subject to their respective terms.

## Trademark notice

COSMIC and its logo are trademarks of System76. The COSMIC.NET logo incorporates an adaptation of the COSMIC logo. COSMIC.NET is an independent project and is not affiliated with or endorsed by System76. [COSMIC branding by System76](https://blog.system76.com/blog/post/cosmic-branding).
