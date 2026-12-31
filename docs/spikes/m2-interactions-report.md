# M2 interaction validation — 2026-12-31

## Pilot keyboard, accessibility and scale focus

CheckBox and Toggler accept Tab, Space and Enter. The horizontal Slider accepts Tab and arrow keys. The bridge draws a focus outline and keeps rendering the original libcosmic widgets. CheckBox and Toggler expose their labels, toggle states and click actions. Slider exposes its range, step and writable current value. Iced exports the widget tree and focus through AccessKit, including managed edits made while Wayland throttles frames. Actions wake the event loop and use the same replica messages as pointer edits. The follow-up uses the existing dependency graph, C ABI and wire protocol.

| Check | Result | Evidence |
| --- | --- | --- |
| Native tests | Pass, 50 tests | The pilot inventory checks one focus target per control. Headless tests exercise focused keyboard edits, check toggle roles and labels and reject a click for another accessible node. The pointer and Slider drag/reorder tests also pass. |
| Live AT-SPI | Pass on host COSMIC | The probe matches the sample PID and verifies CheckBox, ToggleButton (AccessKit Switch) and Slider. `GrabFocus` publishes checkbox focus. Both toggle actions update the accessible state and reach C#. Setting Slider to 0.75 updates AT-SPI and C#. The probe also checks that actions leave the unrelated reorder button untouched, then restores the previous `ScreenReaderEnabled` setting. |
| Live pilot keyboard | Pass on nested COSMIC | Tab reached the three pilot controls. Space, Enter and arrow keys delivered the expected C# edits. TextBox keyboard/reorder and UTF-8 clipboard also passed. The run exited 1 at the IME assertion because `nihao` produced managed edits directly in the nested session. |
| Live focus through rescaling | Pass on nested COSMIC | The sample delivered `x` at 100% and `y` at 125% to the same TextBox. No Tab or toplevel reactivation occurred between edits. The logical capture stayed 460×456 and the buffers changed from 460×456 to 575×570. A competing activation change interrupted the host scale-focus run. |

### Follow-up reproduction

Pop!_OS 26.04 LTS x86-64, .NET SDK 11.0.100, Rust 1.100.1, Python 3.14.4 and cosmic-comp 1.0.0 (`2b5c481f8bd4ad8d6b9cce6a8c2e6837204a544d`). The nested compositor ran `cosmic-comp --no-xwayland` in a fresh `XDG_RUNTIME_DIR` under `/tmp`, with `WAYLAND_DISPLAY=/run/user/1000/wayland-1` and the host D-Bus address. Probe clients used its nested Wayland socket.

```sh
CARGO_TARGET_DIR=/tmp/cosmic-m2-target CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=5 \
  dotnet build samples/TextInput --no-restore --disable-build-servers -m:1 -v:q
CARGO_TARGET_DIR=/tmp/cosmic-m2-target \
  cargo test --offline --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --lib -j 5
python3 tools/protocol_vectors.py --check
cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check
python3 -m py_compile tools/interaction_smoke.py tools/wayland_interactions.py
bash -n eng/prepare-libcosmic.sh
bash -n eng/m2-interaction-smoke.sh
git diff --check

# Host COSMIC
XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1 \
  DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
  python3 tools/interaction_smoke.py --accessibility-only --artifacts artifacts/m2-pilot-atspi-targeted

# Nested COSMIC
python3 tools/interaction_smoke.py --visual-only --artifacts artifacts/m2-pilot-nested-visual-final
python3 tools/interaction_smoke.py --input-only --artifacts artifacts/m2-pilot-nested-input-final
python3 tools/interaction_smoke.py --scale-focus-only --artifacts artifacts/m2-pilot-nested-focus-final
```

The build succeeded with 179 upstream warnings and zero errors. The native tests, 120 protocol fixtures, formatting, Python compilation, shell syntax and whitespace checks passed. The AT-SPI, nested scale-focus and nested visual probes exited 0. The visual probe verified light/dark switching, physical buffers at both scales and live AT-SPI actions together. The combined host run confirmed TextBox keyboard/reorder and clipboard before losing activation during IME (`artifacts/m2-pilot-20261231`).

## Earlier host run

The observations below describe the build before the pilot focus and AccessKit tree patches.

## Environment

Pop!_OS 26.04 LTS x86-64; .NET SDK 11.0.100; Rust 1.100.1; Python 3.14.4; cosmic-comp 1.0.0 (`2b5c481f8bd4ad8d6b9cce6a8c2e6837204a544d`); libcosmic `a5384bcb2d12bd392304f62f4f6c71934451aec8` with the repository patches. The real session used `wayland-1`, `/run/user/1000`, session D-Bus, Fcitx5/Pinyin and HDMI-A-1 at 1920×1080, 144 Hz, initially 100% scale.

The sandbox shell returned `EPERM` connecting to Wayland and D-Bus. GUI commands ran through the available host executor with the session environment explicitly supplied. Headless tests ran in the shell. These are fresh observations, independent of the historical lifecycle smokes.

## Results and limits

| Interaction | Result | Observed evidence |
| --- | --- | --- |
| TextBox keyboard/focus | Pass for the exercised sequence | Three native header controls precede the inputs. Tab reached the first field, Ctrl+A and typing produced `a`; Tab and typing produced `COSMICb` in the second; Shift+Tab, End, Left and insertion produced `ba` in the first. A managed sibling reorder retained focus and insertion produced `bca` in the same field. Each assertion consumed the C# callback, through the production bridge. |
| Clipboard | Pass for UTF-8 plain text | External `wl-copy` supplied `ação 日本`; Ctrl+V delivered that exact value to C#. Ctrl+C was read back by external `wl-paste`. Ctrl+X produced an empty managed value and preserved the selected clipboard text; Ctrl+V restored it. This does not certify rich clipboard formats or primary selection. |
| IME | Pass for Fcitx5 Pinyin/text-input-v3 | Typing `nihao` produced compositor `preedit_string` events and no managed text edit. An unrelated C# patch ran during composition. Space produced a compositor `commit_string` and exactly the expected managed value `你好`, replacing the previously selected text. Native renderer regression tests separately cover composition through sibling moves. Other IME engines and candidate interaction are not certified. |
| Theme | Pass for live light/dark switching | The same process stayed open while the COSMIC theme mode changed. Captures of only the test toplevel changed dominant RGB from `(95,95,95)` to `(12,12,12)` on the host. PNGs and pixel hashes are saved. This is a live visual change assertion, not a contrast audit. |
| Scale | Pass for rendering at 100% and 125% | Wayland delivered `preferred_scale(120)` then `preferred_scale(150)`. The client submitted 460×480 and 575×600 SHM buffers, respectively, with the same 460×480 logical toplevel. COSMIC's capture protocol normalizes the capture to logical size, so capture dimensions alone cannot prove fractional rendering. |
| Accessibility | Unsupported in this build | The accessibility bus and registry were reachable; no registered application matched the sample PID. That build set `default-features = false` and enabled only `wayland` and `tokio`, excluding libcosmic's `a11y` feature. Roles, names, values, focus announcements, screen-reader navigation and accessible actions therefore remain unverified. |
| Pilot Tab navigation | Known gap | The production renderer's focusable inventory counts TextBox=1, Button=1, CheckBox=0, Toggler=0, Slider=0. The new native test records this limitation. Slider pointer-hover arrow behavior is a separate existing capability. |

Display reconfiguration caused loss of toplevel activation. The visual-only probe records `required_reactivation: true`; input after rescaling is explicitly **not tested** by that probe. Full keyboard/focus preservation across display changes is still open.

## Commands and artifacts

From the repository root, with the normal Wayland and D-Bus environment:

```sh
dotnet build samples/TextInput --no-restore --disable-build-servers -m:1 -v:q
CARGO_NET_OFFLINE=true cargo test --offline --locked --manifest-path native/cosmic-dotnet-native/Cargo.toml --lib
cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check
python3 -m py_compile tools/interaction_smoke.py tools/wayland_interactions.py
bash -n eng/m2-interaction-smoke.sh

# Complete gate, or independently runnable input and visual probes:
bash eng/m2-interaction-smoke.sh --artifacts artifacts/m2-interactions
python3 tools/interaction_smoke.py --input-only --artifacts artifacts/m2-input
python3 tools/interaction_smoke.py --visual-only --artifacts artifacts/m2-visual
```

The sample build passed (existing upstream warnings). All **49 native tests passed**, including the new focus inventory and the existing IME/reorder test. Rust formatting, Python compilation, shell syntax and diff whitespace checks passed. At the time of that run, no ABI, wire contract or production runtime behavior changed.

The recorded host run `artifacts/interactions-20261231-6` passed the keyboard/focus, clipboard, IME and theme assertions. Its original scale assertion failed because it incorrectly expected the normalized capture to become physically larger. The harness now checks the client's submitted physical buffers instead. `artifacts/interactions-20261231-visual` passed the corrected theme and scale assertions and reported accessibility as unsupported; that gate returns exit code 1. Its captures are `light-100.png`, `dark-100.png`, `scale-100.png` and `scale-125.png`. Each run also writes `results.json`, `events.json` and `wayland.log` under the ignored artifacts directory.

Subsequent input runs were interrupted when the test toplevel lost activation, including during Pinyin preedit. The harness stopped injection and restored settings instead of sending keys to another window. Thus there is **no claim of a single uninterrupted all-green six-interaction run**. A nested COSMIC/winit experiment also exercised input, clipboard, IME and theme, but startup/capture-size assumptions prevented a complete run; it is not the release evidence.

The harness restores plain-text clipboard contents, the previous Fcitx group/engine, theme mode and output scale in `finally`. It refuses to overwrite a non-text clipboard. Run it in a disposable or idle desktop session: it briefly changes theme and output scale, and clipboard restoration preserves plain text, not an application's complete multi-format offer. Restoration errors fail the gate. The observed host mode was restored to dark, output scale to 100%, and Fcitx to group `Default`/`keyboard-us`.

## Remaining acceptance work

The combined gate remains open in an idle host session with Fcitx5. Screen-reader navigation and announcements still need user-facing acceptance. The live semantic probe covers the pilot controls. The managed Slider API has no accessible-name property. Attached managed TextBox replacement remains a separate contract decision.
