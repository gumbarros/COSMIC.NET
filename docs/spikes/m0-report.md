# M0 — .NET and libcosmic bridge

**Historical result on 29/12/2026:** the C# → Rust → libcosmic → C# path passed on COSMIC/Wayland with timer, click, and close. The compositor reported both expected window IDs.

## Environment

The run used Pop!_OS 26.04, Linux x86-64, GCC 15.2.0, .NET SDK 10.0.404, and Rust/Cargo 1.100.1. The host called the library on the main thread and checked it through `/proc/thread-self`. libcosmic was pinned to `a5384bcb2d12bd392304f62f4f6c71934451aec8`; Iced to `0fd022eb8c086ca9c6a0312adb2e0597977beb25`; explicit features were Wayland and Tokio with libcosmic controls and Tiny Skia; `wgpu` was disabled.

The upstream manifest declares Rust 1.93; this environment compiled with 1.100.1. Reproduction requires Git, Python 3, a C compiler/linker, pkg-config, the .NET SDK, Rust via rustup, and Wayland/xkbcommon development packages on Debian/Ubuntu.

## ABI and wakeup

The library exported six `cosmic_m0_*` C ABI functions with ABI ID `0x4d300001`. `create` accepted the two compiled UTF-8 IDs and returned a monotonic handle; `submit_label` copied bounded UTF-8 text; `run` blocked on the main thread; `request_stop` was repeatable; and `destroy` released the session before `run` or after it returned.

The queue used `AtomicWaker` and an Iced `Subscription::run_with`. The subscription registered the waker before checking the queue to cover the read/submit race. Callbacks used borrowed event buffers: `1` opened the window, `2` reported a click, `3` reported the applied UTF-8 label, and `4` reported close. Rust caught unwinding at the FFI boundary; `-6` represented an internal failure and `-8` a callback failure.

## Recorded commands

| Command | Result |
| --- | --- |
| `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/tmp/cosmic-net-target bash eng/m0-smoke.sh --headless` | Exit 0; vectors, Rust library/sample, FIFO/limit/wake tests, .NET build, and ABI/lifecycle checks passed. |
| `cargo fmt --manifest-path native/cosmic-dotnet-native/Cargo.toml --check` | Exit 0. |
| `... bash eng/m0-smoke.sh --native` | Exit 101 without a compositor: Winit reported `NoCompositor`. |
| `... bash eng/m0-smoke.sh --gui` | Exit 1 after the same compositor failure; `destroy` still worked. |

With compositor access, the native smoke opened the Wayland window, received mouse events, and exited 0. The GUI run opened both windows and recorded titles, app IDs, clicks, timer updates, and close events. A `ext_foreign_toplevel_list_v1` query confirmed both application identities. Panel grouping and portal identity require their own validation.

## Reproduction

```sh
bash eng/m0-smoke.sh --native
bash eng/m0-smoke.sh --gui
```

The required end-to-end path was demonstrated by HelloWorld. Concurrent event-loop stop and generic distribution identity were outside the historical result and remain tracked in the roadmap.
