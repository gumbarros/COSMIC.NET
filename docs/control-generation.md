# Control inventory and batch migration

Cosmic.Net migrates related libcosmic controls in families. The [reviewed manifest](../contracts/control-manifest.json) records reviewed upstream constructors and stable wire IDs. The generator emits widget and property declarations for the C# and Rust codecs.

```sh
python3 tools/generate_controls.py
python3 tools/generate_controls.py --check
```

## Reproduce the upstream inventory

Run from the repository root with the pinned nightly and cached Cargo dependencies. Rustdoc documents private items so that public factories returning types from private modules retain their trait implementations. The inventory traverses the public exports rooted at `cosmic::widget`.

```sh
bash eng/prepare-libcosmic.sh
catalog_target="${COSMIC_CATALOG_TARGET:-$PWD/artifacts/control-catalog}"
mkdir -p "$catalog_target"
target=x86_64-unknown-linux-gnu
manifest=native/cosmic-dotnet-native/Cargo.toml

CARGO_NET_OFFLINE=true cargo metadata --locked --manifest-path "$manifest" \
  --filter-platform "$target" --format-version 1 > "$catalog_target/metadata.json"

for package in libcosmic iced iced_widget \
  "path+file://$PWD/native/.upstream/libcosmic/iced/core#iced_core@0.14.0" iced_graphics taffy
do
  CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 \
    cargo +nightly-2026-10-28 rustdoc --locked --manifest-path "$manifest" \
    --target-dir "$catalog_target" -p "$package" --lib \
    -- -Z unstable-options --output-format json --document-private-items --cap-lints warn || exit 1
done

python3 tools/control_inventory.py --profile bridge-wayland --target "$target" --check-manifest \
  --metadata "$catalog_target/metadata.json" \
  "$catalog_target"/doc/{cosmic,iced,iced_widget,iced_core,iced_graphics,taffy}.json \
  > "$catalog_target/bridge-wayland.json"
```

| Build profile | Target | Canonical controls | Type export paths | Free constructor paths | Unresolved exports or opaque factories |
| --- | --- | ---: | ---: | ---: | ---: |
| `bridge-wayland` | `x86_64-unknown-linux-gnu` | 66 | 127 | 176 | 0 |

The count covers widget types and types that convert into an Iced `Element`, reached through public type exports and free constructors. The tool reviews erased factories and composite builders whose types do not expose a direct widget conversion. Button builder variants map to Button and the named icon builder maps to Icon. The scope excludes support types, layout helpers and controls that only appear as return values of associated methods. The earlier count of 181 covered direct symbols including modules and functions.

The inventory reports managed coverage by matching the manifest's reviewed constructor paths and explicit canonical type mappings. These mappings account for the associated wrapping methods and MenuColumn. See the [coverage report](control-coverage.md) for the current totals and open families.

The JSON records canonical paths, public aliases, free constructors, the resolved package features and the pinned revisions. Cargo resolves a single supported bridge profile today, with `wayland` and `tokio` explicitly enabled on libcosmic. Use separate metadata and rustdoc outputs with a different profile name when evaluating another feature set. Review changes to canonical paths, constructors, availability and review exceptions when updating the pin.

On Pop!_OS 26.04 LTS x86-64 with Rust nightly 2026-10-28 and Python 3.14.4, the extraction and normalization above passed for the locked Wayland profile. Rustdoc reported upstream documentation warnings under `--cap-lints warn`.

## Inventory of identity, selection and focus

The extraction command also emits `controls[].capabilities` and `capabilities.batches`. Each entry points to the upstream symbol and records which parameter or method matched, the argument types, and whether the signature came from a constructor, public method or trait implementation. The batches group candidates by category, role and parameter type. A control can appear in several batches.

| Category | Wayland controls with direct evidence | Examples |
| --- | ---: | --- |
| Identity | 32 | Slider implements `Widget::id` and `Widget::set_id`. MenuBar takes an Iced window ID. The inventory gives each a separate role. |
| Selection and activation | 14 | Single Dropdown receives `Option<usize>` and emits an index. ComboBox receives `Option<&T>` and emits a value. SegmentedButton and tables expose item activation through their own entity types. |
| Focus | 3 | TextInput exposes `on_focus` and `on_unfocus`. Separate Iced operations expose targeted focus and traversal. |

The totals use direct signature evidence. `capabilities.supporting_api` lists free operations and public helper types separately. `same_module_controls` records shared canonical module paths, such as `ListButton::selected(bool)` alongside ListColumn. `used_as_parameter_by` records signature references, such as the model accepted by SegmentedButton. The inventory uses type identities for known Iced widget IDs, window IDs and libcosmic item IDs. It keeps other ID-like names as candidates. Callback payloads retain resolved type paths so that two item types with the same short name can be reviewed separately.

Use the groups to choose adapter batches after reviewing the relevant controls. A signature can identify a native index, entity, callback or focus operation. The managed contract still needs explicit rules for stable IDs across reorder, selection ownership, callback timing, tab traversal and focus restoration. An empty evidence list is inconclusive for composite controls and behavior implemented inside the widget. For example, the Dialog builder can contain focusable children through its content and action slots.

On Pop!_OS 26.04 LTS x86-64 and Python 3.14.4, `PYTHONDONTWRITEBYTECODE=1 python3 tools/test_control_inventory.py` passed. The Wayland extraction command above passed against the cached nightly rustdoc files. Repeating normalization with `PYTHONHASHSEED=1` and `PYTHONHASHSEED=2` produced byte-identical JSON. This tooling change has no ABI, wire format or GUI behavior impact.

## Maintaining control classes

Maintain C# control classes directly in `src/Cosmic.Net/Controls/`. The controls first introduced through shared templates now have individual source files. Preserve public behavior when moving or editing a class, and add coverage for behavioral changes.

Keep stable widget and property IDs in the manifest's `widgets` and `properties` maps. The `upstream_constructors` map records reviewed constructor paths for the inventory's `--check-manifest` check. When adding support for an upstream widget, document its constructor in the [control catalog](controls.md) and verify it against the pinned inventory.

Regenerate protocol declarations after editing the ID maps, then check the generated files and run the codec tests. See [ADR 008](adr/008-managed-control-source.md) for the source ownership decision.

## Pilot batch

The pilot integrates **CheckBox, Toggler and vertical ScrollView**. CheckBox and Toggler share a boolean value and a native user-change event. ScrollView exercises a child slot and native scroll state across reordering. The [native tests](../native/cosmic-dotnet-native/tests/m2_widgets.rs) already cover silent programmatic value changes, user toggle events, and retained scroll offset. The managed tests cover snapshots, input and pending writes. Both codecs share pilot fixtures, and the sample exercises native input, programmatic updates and row reordering. Compositor checks for keyboard, theme, scale and available accessibility behavior remain open. Record the evidence in the [control catalog](controls.md).


## Static display and scalar input

The display controls expose string, dimension and fraction properties. Slider adds a typed callback. The Rust adapters use native constructors for linear determinate progress, XDG icons, local raster images and horizontal Slider. Slider reuses the managed reconciliation of an edited value against a pending write. See [ADR 007](adr/007-display-and-slider.md) and the [validation results](controls.md#display-controls-and-slider).

## Interactive families

- **Lists and selectors.** Define stable item IDs independent of index and display text. Carry IDs in selection events and preserve selection across reorder. Make removal of the selected item and native focus while replacing the list explicit. A single-select Dropdown is the first candidate for exercising these rules.
- **Menus.** Define a tree of stable command IDs and disabled items. The adapter owns the open path and dismissal. Cover pointer and keyboard activation, and reject events for removed commands.
- **Dialogs.** Declare stable content and action slots together with their ownership rules. Define opening, dismissal intent, initial focus and focus return before wiring events. The adapter owns transient overlay state.
