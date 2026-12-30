# Product and scope

## Product
Build COSMIC applications in C# with the ergonomics of .NET desktop frameworks. The API does not promise WPF, Avalonia, MAUI, or WinUI compatibility and does not reproduce a proprietary interface; it uses the native libcosmic toolkit.

## Personas
- Linux .NET developers who want widgets, themes, and COSMIC integration.
- Teams with existing C# business logic.
- Desktop application developers who do not want to learn Rust for every screen.

## Supported foundation
One window; TextBlock, Button, StackPanel, TextBox, and basic properties; click and text-change events; text updates and simple child lists; lifecycle and dispatcher; native default theme. Linux x64 Wayland with the validated software or GPU configuration. HelloWorld, Counter, and TextInput are the reference samples.

## Out of scope
XAML, WPF compatibility, designer, hot reload, applets, multi-window, Windows/macOS support, custom shaders, virtualized tables, and runtime plugins remain outside the supported foundation. Do not emulate unmapped COSMIC controls; document each control's limits explicitly.

## API principles
Controls are persistent and mutable in C#; Rust widgets are ephemeral and reconstructible. A fluent API may be added later. Layout is not expected to exactly match other frameworks. Orientation, spacing, and padding use logical units rather than physical pixels. Appearance is driven by the native theme.

## Visible acceptance
A developer adds the local package, writes a C# Program class, opens a real window, receives a click, and changes text without writing Rust. Desktop theme changes are respected where validated. Samples are tested with a real compositor, and documentation lists limitations and environment requirements.
