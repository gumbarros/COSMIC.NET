# Control inventory and batch migration

Cosmic.Net discovers controls from the pinned libcosmic API and migrates them in families that share behavior. The inventory answers what the upstream build exports. The [reviewed pilot manifest](../contracts/control-manifest.json) records the pinned upstream constructors, control shapes and explicit wire IDs. The repository tool emits C# pilot controls and widget and property declarations for both codecs. The extraction below and the pilot generator are available today.

```sh
python3 tools/generate_controls.py
python3 tools/generate_controls.py --check
```

The headless smoke checks the generated source against the manifest. The broader workflow below covers recursive normalization, update diffs and further output generation as the catalog grows.

## Reproduce the upstream inventory

Run from the repository root. Use the bridge manifest and lockfile to resolve the dependency features used by the runtime. The pinned nightly below is for rustdoc JSON extraction. The runtime build uses the toolchain in [rust-toolchain.toml](../rust-toolchain.toml).

```sh
bash eng/prepare-libcosmic.sh
catalog_target="${COSMIC_CATALOG_TARGET:-$PWD/artifacts/control-catalog}"
mkdir -p "$catalog_target"

CARGO_NET_OFFLINE=true cargo metadata --locked \
  --manifest-path native/cosmic-dotnet-native/Cargo.toml \
  --filter-platform x86_64-unknown-linux-gnu --format-version 1 \
  > "$catalog_target/metadata.json"

for package in libcosmic iced_widget; do
  CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 \
    cargo +nightly-2026-10-28 rustdoc --locked \
    --manifest-path native/cosmic-dotnet-native/Cargo.toml \
    --target-dir "$catalog_target" -p "$package" --lib \
    -- -Z unstable-options --output-format json --cap-lints warn
done
```

The commands expect the nightly and Cargo dependencies in the local cache. They produce `doc/cosmic.json` and `doc/iced_widget.json` under the catalog target. For a quick view of the direct `cosmic::widget` exports, run this in the same shell.

```sh
python3 - "$catalog_target/doc/cosmic.json" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    doc = json.load(source)
index = doc["index"]
paths = doc["paths"]
root = index[str(doc["root"])]["inner"]["module"]
widget = next(
    index[str(item)]["inner"]["module"]
    for item in root["items"]
    if index[str(item)]["name"] == "widget" and "module" in index[str(item)]["inner"]
)
rows = []
for item_id in widget["items"]:
    item = index[str(item_id)]
    if item["visibility"] != "public":
        continue
    kind, detail = next(iter(item["inner"].items()))
    if kind == "use":
        path = paths.get(str(detail["id"]), {})
        rows.append((detail["name"], path.get("kind", kind),
                     "::".join(path.get("path", [])) or detail["source"]))
    else:
        path = paths.get(str(item_id), {})
        rows.append((item["name"], kind, "::".join(path.get("path", []))))
for row in sorted(rows):
    print(*row, sep="\t")
print(f"{len(rows)} public entries", file=sys.stderr)
PY
```

On Pop!_OS 26.04 x86-64, libcosmic `a5384bcb2d12bd392304f62f4f6c71934451aec8` and Iced `0fd022eb8c086ca9c6a0312adb2e0597977beb25` produced both JSON files with the bridge's locked dependency graph. The direct module had 181 public entries, including 58 functions. That figure counts symbols such as modules, constructors and reexports. The Iced run needed `--cap-lints warn` for an unresolved documentation link in `scrollable.rs`.

## Normalize and review by control family

1. **Follow public exports.** Walk the public modules rooted at `cosmic::widget`, resolve aliases and reexports against their defining crate, and group constructors by the control they produce. Keep aliases available for lookup. Rustdoc IDs are local to an extraction, so use crate names and canonical Rust paths to match entries between runs.
2. **Record the build profile.** Save the source revisions, Rust target and resolved features with the inventory. Run separate extractions for supported optional feature profiles. A control can be available in one profile and absent in another. Keep raw rustdoc JSON in build artifacts.
3. **Review the manifest.** For each control, record its upstream paths, public .NET names, types, defaults, ranges, children and slots, and state ownership. Describe which events come from native input, whether programmatic writes emit events, and how identity survives a move or replacement. Keep wire IDs explicit and preserve existing assignments when adding or reordering entries. A control can remain in the inventory with a reason for deferral.
4. **Generate a family and validate it.** Use the manifest to emit repetitive C# control classes, wire declarations, property validation tables, and sample registrations. Use Rust templates for adapter shapes already proven by tests. Keep custom native handling for editing, focus, drag-and-drop and other widget-specific state. Extend the shared fixtures when the wire changes and run both codec suites independently.
5. **Review upstream updates.** Compare normalized inventories from the previous and candidate build profiles. Report added, removed and changed signatures or feature availability. Review the mappings affected by the diff and compile the adapters against the candidate. Include contract, relevant ADR, fixture and codec changes together when the wire changes.

## Where a C# source generator fits

An incremental Roslyn source generator fits the **managed output**. It can read a reviewed manifest through `AdditionalFiles`, emit repetitive C# controls in the library compilation, and point diagnostics at invalid manifest entries. This is most useful when IDE diagnostics and avoiding checked-in generated C# justify the analyzer maintenance.

The pilot uses an explicit repository tool that reads the manifest and emits the cross-language outputs deterministically. One invocation can build the managed and Rust outputs, compare generation results in CI, and make protocol changes inspectable before compilation. If Roslyn is adopted, give it sole ownership of the C# files it emits. Keep upstream extraction, Cargo execution, Rust generation and fixture authoring outside the compiler. The fixture tool currently encodes the reviewed wire contract independently.

## Pilot batch

The pilot integrates **CheckBox, Toggler and vertical ScrollView**. CheckBox and Toggler share a boolean value and a native user-change event. ScrollView exercises a child slot and native scroll state across reordering. The [native tests](../native/cosmic-dotnet-native/tests/m2_widgets.rs) already cover silent programmatic value changes, user toggle events, and retained scroll offset. The managed tests cover snapshots, input and pending writes. Both codecs share pilot fixtures, and the sample exercises native input, programmatic updates and row reordering. Compositor checks for keyboard, theme, scale and available accessibility behavior remain open. Record the evidence in the [control catalog](controls.md).
