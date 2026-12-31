# Delivery roadmap

Cosmic.Net is an established implementation. Completed milestones remain documented for traceability; the active roadmap describes incremental product work and remaining validation.

| Phase | Delivery | Current gate |
| --- | --- | --- |
| M0 Foundation | real bridge, HelloWorld, application identity, wakeup | completed on COSMIC/Wayland; historical report retained |
| M1 Core | ABI/protocol, tree, basic controls, dispatcher | completed with Counter, lifecycle, queue, and patch coverage |
| M2 Controls | TextBox, checkbox, scroll, toggler, theme, accessibility | TextBox input/IME/clipboard and live theme/scale verified; pilot Tab and AT-SPI support implemented |
| M3 MVVM | binding, ICommand, collections, cancellation | Todo sample, subscription lifetime, and AOT analysis |
| M4 Packaging | local NuGet, Linux RID, consumer and AOT validation | clean distro, identity, dependencies, benchmarks, approval |
| M5 XAML/tooling | C# generation, templates, diagnostics | parity with the supported C# subset and opt-in tooling |
| M6 Stabilization | security, compatibility, and regressions | 1.0 quality requirements and defined support policy |

## Current state

- The project name is COSMIC.NET.

- The managed tree, Rust replica, binary protocol, ABI lifecycle, dispatcher, wakeup, and transactional updates are implemented and covered by tests.
- The current bridge covers all 66 canonical controls in the pinned Wayland inventory. See the [coverage report](control-coverage.md) for implemented families and API limits.
- Counter, TextInput and ControlPilot are the reference managed samples.
- Control classes are maintained in C#. The generator emits wire IDs for both codecs from the reviewed manifest. The pin resolves to 66 upstream controls for the Wayland bridge profile. See the [inventory](control-generation.md) for the pinned control profile and inventory workflow.
- Real Wayland evidence now covers TextBox keyboard/focus, UTF-8 clipboard, Fcitx5 Pinyin, live theme changes and fractional rendering scale. M2 tracks screen-reader acceptance and controlled TextBox replacement semantics. The pilot accessibility checks cover CheckBox, Toggler and horizontal Slider. See the [interaction report](spikes/m2-interactions-report.md) for measured limits and failing gates.
- Generic application identity and distributable packaging remain tracked design items; the current bridge supports the documented application IDs.

## Validation policy

Every roadmap item requires implementation, relevant automated tests, documentation, and a compositor smoke test when the feature affects native rendering or input. Historical M0/M1 reports describe the environment and commands used at the time; new claims must include fresh evidence.
