# ADR 007 — static display and scalar input

**Date:** 30/12/2026. **Status:** implemented.

The display batch exercises optional logical dimensions, normalized scalars and UTF-8 resource identifiers. ProgressBar uses libcosmic's determinate linear indicator. Icon resolves XDG names through libcosmic's icon builder. Image passes a local path to the native raster renderer. Empty names and paths render blank. Asset lookup and decoding follow native behavior. Programs can replace names or paths through normal property updates.

Slider uses the pinned horizontal native widget and a fixed range of 0 to 1 with a native step of 0.01. The fixed range lets every write validate independently and gives the managed API the same units as ProgressBar. Programmatic values can use any representable fraction in range. Rust owns drag state. A stable Iced widget ID preserves that state when siblings reorder. Arrow keys work when the horizontal Slider has Tab focus and retain the upstream hover behavior. Its AccessKit node reports the range, step and current value. Accessible value writes use the same native edit message as pointer input.

Wire v0.4 adds four widget kinds, four properties and `SliderChanged`. The runtime applies the edit before emitting it. Managed reconciliation handles an input event that arrives while a different batch is pending. A batch that explicitly writes the same property still applies its own value, so the managed model sends the newer input after ACK when needed. C ABI v0.1 signatures and existing wire identifiers are preserved. Both peers must run wire v0.4.

[API behavior and validation](../controls.md#display-controls-and-slider)
