# COSMIC.NET

> **Status: established development project.** Counter, TextInput, the transactional tree, basic controls, and the dispatcher run through the native libcosmic bridge on COSMIC/Wayland. See the [roadmap](docs/roadmap.md) for current work.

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

Application ID behavior is documented in [ADR 003](docs/adr/003-app-id.md).

## Principles

- .NET 10 LTS; Linux x64/Wayland is the supported baseline.
- Real libcosmic controls, preserving native theming and accessibility.
- Rust owns the event loop and rendering model; C# owns application logic.
- Narrow C ABI, versioned binary buffers, and atomic transactions.
- MVVM, XAML, and Native AOT extend the established core without changing its ownership model.
- Use measured metrics; never claim Rust equivalence without a comparison.

## Getting started

1. Read [AGENTS.md](AGENTS.md), [architecture](docs/architecture.md), and [interop](docs/interop.md).
2. Read the [wire protocol](contracts/protocol.md) and the relevant [ADR](docs/adr/README.md).
3. Run `python3 tools/protocol_vectors.py --check` to verify the shared fixtures.
4. Run the sample and the headless smoke test before changing the bridge.
5. Record implementation results and decisions in the relevant documentation.

## Run the samples

```sh
dotnet run --project samples/Counter
bash eng/m1-smoke.sh --headless
bash eng/m1-smoke.sh --gui
```

Counter and the graphical smoke test use a Linux x64 Wayland session. See the [M1 report](docs/spikes/m1-report.md) for the recorded commands and results.

```sh
dotnet run --project samples/TextInput
```

TextInput receives edits from two native widgets and updates a C# label. See the [control catalog](docs/controls.md#textbox-bridge-behavior) for behavior and Wayland smoke coverage.

Run the control migration pilot on Wayland. The [coverage report](docs/control-coverage.md) lists the 66 upstream controls mapped by the bridge and the supported API subsets. Pass an image path to exercise the Image control.

```sh
dotnet run --project samples/ControlPilot
```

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

Project name and licensing remain subject to maintainer approval for public release.
