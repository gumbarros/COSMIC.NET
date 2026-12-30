# Rendering and reconciliation

## MVU

libcosmic follows model-view-update: `Application::view` builds Elements; `update` receives messages and changes the model. The Rust layer stores a data tree, not an Element with an arbitrary lifetime or a C# pointer. Rendering uses real libcosmic widgets from the pinned commit, with a central Rust mapping from `WidgetKind`.

```text
update(message):
  if DrainIngress: validate_and_commit_batches()
  if WidgetEvent: enqueue_outbound_event()
  if Wake: enqueue_dispatcher_event()
  deliver_callbacks_at_safe_point()
  return appropriate_runtime_task
view():
  build_from_immutable_model(root)
```

Use the upstream subscription/channel or another real wake mechanism to trigger `update`. Do not poll every frame. The background patch must wake an idle window.

## State and IDs

Stable IDs route messages but do not by themselves preserve internal Iced state when children move. Use real keyed-container support when available and validate reconciliation. If no stable key exists, constrain state-invalidating reordering and document it; never swap the input state of two controls. Remove and recreate only the affected widget when required. Store only the necessary ephemeral state by ID without duplicating the managed model.

## Controlled inputs

TextBox keeps a local Rust draft during composition. Change events carry the value, causal sequence, and revision. C# confirms the value through a patch; an old update must not overwrite a newer edit without an explicit policy. Distinguish programmatic changes from native input to avoid binding loops. Focus, scroll, composition, and hover do not cross the ABI every frame. Library use alone does not guarantee full accessibility support.

## Theme and DPI

Prefer the real COSMIC theme and logical sizes. Scale and theme configuration follow libcosmic. Do not hard-code brand colors in the bridge. Test light/dark, accent, 1.0/1.5/2.0 scales, resize, and input through a real compositor.

## Current layout

Window has one content root. StackPanel maps to Column/Row with spacing and padding. Text and Button map to toolkit wrappers. WPF Measure/Arrange, Grid, Dock, Flex, and CSS style templates are not promised. Validate positive finite width and height. Every new control needs a mapping, schema, property test, and documented limitation.
