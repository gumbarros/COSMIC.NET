# Technical references

Consulted for the initial design on 29/12/2026. Implementation work must inspect the pinned commit; online documentation may differ from it.

- libcosmic: https://github.com/pop-os/libcosmic — toolkit and MPL-2.0 license.
- COSMIC Toolkit Book: https://pop-os.github.io/libcosmic-book/ — application model.
- MVU: https://pop-os.github.io/libcosmic-book/mvu.html — state, view, update.
- Application trait: https://pop-os.github.io/libcosmic/cosmic/trait.Application.html — APP_ID, Flags, Message, view/init.
- Application lifecycle: https://pop-os.github.io/libcosmic-book/application-trait.html — update/Tasks/Subscriptions.
- Iced: https://github.com/iced-rs/iced — runtime and renderers.
- winit EventLoop: https://docs.rs/winit/latest/winit/event_loop/struct.EventLoop.html — thread constraints.
- winit EventLoopProxy: https://docs.rs/winit/latest/winit/event_loop/struct.EventLoopProxy.html — conceptual wakeup mechanism; confirm access through libcosmic.
- .NET native ABI: https://learn.microsoft.com/dotnet/standard/native-interop/abi-support — C ABI for Rust, LibraryImport.
- .NET lifecycle: https://dotnet.microsoft.com/en-us/platform/support/policy — .NET 10 LTS.
- Rust Nomicon FFI: https://doc.rust-lang.org/nomicon/ffi.html — unwind and ownership (verify the version).
- Bindings Iced/Haskell: https://github.com/ibaryshnikov/iced-hs — experimental reference, not COSMIC integration.
- Bindings Iced/Python: https://github.com/Kijewski/pyiced — wrapper example.
- Cross-language discussion: https://github.com/pop-os/libcosmic/discussions/105 — history of interest, not official support.
- csbindgen: https://github.com/Cysharp/csbindgen — candidate if binding generation grows; the initial ABI can remain manual.
- CommunityToolkit MVVM: https://learn.microsoft.com/dotnet/communitytoolkit/mvvm/ — future integration, not a required dependency.

This material does not claim measured performance or a published package.
