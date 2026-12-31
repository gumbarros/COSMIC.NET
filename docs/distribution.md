# Packaging and distribution

## Supported baseline

.NET 11, Linux x64 glibc/Wayland, and a validated COSMIC desktop are the supported baseline. The Rust toolchain and MSRV follow the pinned libcosmic revision. Arm64, musl, X11, Windows, and macOS are candidates, not supported targets.

## Package layout

```text
Cosmic.Net.nupkg
  lib/net11.0/Cosmic.Net.dll
  lib/net11.0/Cosmic.Net.Interop.dll
  lib/net11.0/Cosmic.Net.Protocol.dll
  runtimes/linux-x64/native/libcosmic_dotnet_native.so
  buildTransitive/...
  README.md
  THIRD-PARTY-NOTICES.txt
```

The package namespace is `Cosmic.Net`; the native library name is `cosmic_dotnet_native`. Test RID resolution for normal, single-file, and AOT publish. Load fallbacks only from trusted paths; never load an arbitrary `.so` from the current directory.

Application identity remains the main packaging constraint. Do not publish a generic NuGet package until the selected identity strategy is validated. Consumer tests must run outside the repository and without access to Rust source.

## Linux

Map dependencies with `ldd` and `readelf`, then test on a clean Wayland distribution. Control the minimum glibc and system libraries; do not package graphics drivers. Validate the desktop file, icons, portals, Wayland `app_id`, grouping, D-Bus activation, and single-instance behavior.

## Build and release

CI runs `dotnet restore/build/test`, `cargo fmt/clippy/test --locked`, native Release builds, smoke tests, packaging, and consumer tests. Pin actions by reviewed SHA, retain lockfiles, generate SBOM and third-party notices, record toolchains and sources, and publish only with explicit approval. No automatic public release is enabled.

## Licensing and governance

libcosmic is MPL-2.0 upstream. Confirm every dependency license and the obligations for modified MPL files before distribution. COSMIC.NET code is licensed under the [MIT License](../LICENSE). The project name is COSMIC.NET. Review COSMIC branding before distribution and do not imply affiliation with System76.
