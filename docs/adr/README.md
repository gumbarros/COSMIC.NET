# Architecture Decision Records

These are project decision records. Each status reflects the current implementation; historical context is retained where useful.

| ADR | Decision | Status |
| --- | --- | --- |
| [001](001-in-process.md) | C# → C ABI → Rust in-process | Accepted |
| [002](002-managed-tree.md) | Managed tree, replica, and binary wire | Accepted |
| [003](003-app-id.md) | Real application identity | Open for generic distribution |
| [004](004-api-platform.md) | Object-oriented API, Linux first | Accepted |
| [005](005-textbox-editing.md) | First-version TextBox ownership | Implemented; scoped Wayland input verified |
| [006](006-control-pilot.md) | Value controls and vertical scrolling | Implemented; measured keyboard/accessibility gaps remain |
| [007](007-display-and-slider.md) | Static display and scalar input | Implemented |
| [008](008-managed-control-source.md) | Hand-maintained C# control classes | Implemented |
| [009](009-control-families.md) | Expanded native control families and wire v0.5 | Implemented for cataloged families |
| [010](010-managed-protocol-unions.md) | Discriminated unions in the managed protocol | Implemented |

When changing a decision, record context, alternatives, choice, consequences, evidence, and date. Do not overwrite accepted decision history; create a successor ADR.
