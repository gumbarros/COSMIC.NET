# Cosmic.Net Gallery

Run the native gallery from the repository root in a Linux x64 Wayland session.

```sh
dotnet run --project samples/Gallery
dotnet run --project samples/Gallery -- --page Inputs
```

The sidebar groups all 65 managed control types across eight pages. Overview includes an audio settings demo whose waveform responds to the volume slider. The [coverage report](../../docs/control-coverage.md) lists the 66 upstream entries those types cover. Open the Autosize preview from Layout to see the native widget resize its own window.

## Validation

Pop!_OS 26.04 LTS x86-64, .NET SDK 11.0.100, Rust 1.100.1, Python 3.14.4, and cosmic-comp 1.0.0 on Wayland.

| Command | Result |
| --- | --- |
| `CARGO_NET_OFFLINE=true dotnet build samples/Gallery --disable-build-servers -m:1 -v:q` | Passed with 179 upstream Rust warnings and zero errors. |
| `CARGO_NET_OFFLINE=true dotnet build tests/Cosmic.Net.Tests --no-restore --disable-build-servers -m:1 -v:q` and `dotnet run --no-build --project tests/Cosmic.Net.Tests` | Build and headless managed checks passed. |
| `dotnet run --no-build --project tests/Cosmic.Net.Protocol.Tests -- contracts/vectors.json` | 120 shared fixtures and the boundary and mutation checks passed. |
| `dotnet run --no-build --project samples/Gallery -- --page missing` | Printed usage and returned exit code 2. |
| `PYTHONDONTWRITEBYTECODE=1 python3 samples/Gallery/capture.py docs/images/gallery.png --page Overview` | Saved the redesigned Overview at 1040 × 700. |
| `dotnet samples/Gallery/bin/Debug/net11.0/Gallery.dll`, followed by Tab twice and Left four times on the active gallery window | The Wayland probe confirmed that the waveform changed after keyboard input to the volume slider. |
| `for page in Inputs Selection Menus Feedback Media Layout 'Tables & drag'; do PYTHONDONTWRITEBYTECODE=1 python3 samples/Gallery/capture.py "/tmp/cosmic-gallery-$page.png" --page "$page"; done` | All seven other pages rendered at 1040 × 700. |
| `PYTHONDONTWRITEBYTECODE=1 python3 samples/Gallery/capture.py /tmp/cosmic-gallery-autosize.png --autosize` | Rendered the standalone Autosize preview. |

The Wayland checks covered each page on initial render and the Overview volume interaction. Pointer navigation through the sidebar still needs a manual pass. The gallery uses the existing ABI v0.1 and wire protocol v0.5.
