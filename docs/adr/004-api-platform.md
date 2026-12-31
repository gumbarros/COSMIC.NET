# ADR 004 — API and platform

Status: proposed.

Context: desired experience of new Window, StackPanel, and Button, without Rust per screen.

Decision: .NET 10 LTS, Linux x64 Wayland, persistent OOP API, without WPF/Avalonia binary compatibility. MVVM after basic controls; compiled XAML after MVVM. Native AOT is a design requirement, not a promise until a publish is tested.

The managed target was updated to .NET 11 in [ADR 010](010-managed-protocol-unions.md).

Alternatives: direct functional MVU (closer to Iced, less familiar to users); using Avalonia with a COSMIC theme (these are not the real libcosmic controls); multiple platforms from the start (increases the matrix and risk).

Consequences: the reconciliation layer is implemented and provides the intended ergonomics. The API and platform can expand through the roadmap. The project name is COSMIC.NET. COSMIC.NET code is licensed under the [MIT License](../../LICENSE).
