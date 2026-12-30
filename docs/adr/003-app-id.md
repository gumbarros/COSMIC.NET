# ADR 003 — real application identity

**Status:** solution for generic distribution remains open. M0 uses fixed IDs.

The libcosmic `Application` trait requires `const APP_ID: &'static str`. A .NET application must provide its own ID at startup so that one precompiled native library can serve multiple applications.

## Upstream proposal

Gumbarros opened an issue requesting runtime-defined IDs for precompiled native hosts and FFI bindings. The proposal keeps `APP_ID` as the default and adds `Application::app_id()`, using it in relevant places such as window configuration, D-Bus activation, and single-instance behavior. A `Settings` field was also suggested. [Issue #1575 on libcosmic](https://github.com/pop-os/libcosmic/issues/1575)

## M0 temporary solution

The M0 bridge already compiles two `Application` specializations, with `org.example.CosmicNetHello` and `org.example.CosmicNetSecond`. `create` selects one and rejects other IDs. In commit `a5384bcb2d12bd392304f62f4f6c71934451aec8`, `iced_settings` transfers the constant to the Iced settings and the Linux backend's `application_id`. The COSMIC compositor reported both IDs and titles simultaneously through `ext_foreign_toplevel_list_v1`. [Report and reproduction](../spikes/m0-report.md)

## Distribution

If the upstream API is delayed and a consumer needs its own identity, the option to evaluate is generating a per-application Rust shim with the constant set at build time. This would require native compilation per application and undermine the goal of distributing a single precompiled library through NuGet. Editing the `.so` at runtime was rejected for the spike because it would depend on binary details and require proving that every identity use was updated consistently.

Before enabling generic distribution, validate two IDs with their corresponding `.desktop` files, Wayland grouping, and portal identity. Also verify D-Bus activation and single-instance behavior when enabled.
