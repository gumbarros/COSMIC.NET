#!/usr/bin/env python3
"""Normalize the controls exposed by cosmic::widget in a rustdoc JSON extraction."""
import argparse
from collections import defaultdict
import json
from pathlib import Path

from control_capabilities import WIDGET, capability_report

ROOT = Path(__file__).resolve().parents[1]
ELEMENT = ("iced_core", "element", "Element")

# These builders resolve to the same control even when their generic types differ.
BUILDERS = {
    "cosmic::widget::button::Builder": "cosmic::widget::button::widget::Button",
    "cosmic::widget::icon::named::Named": "cosmic::widget::icon::Icon",
}

# Reviewed against the pinned implementation where the signature erases the
# widget type or the factory builds a composite control.
FACTORIES = {
    "cosmic::widget::toaster::toaster": "cosmic::widget::toaster::widget::Toaster",
}
COMPOSITES = {
    "cosmic::widget::context_drawer::ContextDrawer",
    "cosmic::widget::responsive_menu_bar::ResponsiveMenuBar",
}
SUPPORT_EXPORTS = {
    "cosmic::widget::dropdown::widget::menu_widget",
    "lyon_path",  # Canvas geometry dependency.
}


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


class Rustdoc:
    def __init__(self, path):
        data = read(path)
        self.index = data["index"]
        self.paths = data["paths"]
        self.root = str(data["root"])
        self.crate = self.index[self.root]["name"]
        self.version = data["crate_version"]

    def path(self, item_id):
        return tuple(self.paths.get(str(item_id), {}).get("path", ()))

    def exports(self, modules, prefix, ancestors=frozenset()):
        for item_id in modules:
            item = self.index[str(item_id)]
            if item["visibility"] != "public":
                continue
            kind, body = next(iter(item["inner"].items()))
            if kind == "use":
                name = body["name"]
                target = str(body["id"])
                glob = body["is_glob"]
            else:
                name, target, glob = item["name"], str(item_id), False
            export = prefix if glob else (*prefix, name)
            yield export, self, target, glob, ancestors


class Inventory:
    def __init__(self, docs):
        self.definitions = {}
        self.controls = defaultdict(lambda: {"exports": set(), "constructors": set()})
        self.public_symbols = defaultdict(set)
        self.control_sources = defaultdict(dict)
        self.constructor_sources = set()
        self.definition_controls = {}
        self.opaque = set()
        self.unresolved = set()
        for doc in docs:
            for item_id in doc.index.keys() & doc.paths.keys():
                summary = doc.paths[item_id]
                if summary["crate_id"] == 0:
                    key = doc.path(item_id), summary["kind"]
                    previous = self.definitions.setdefault(key, (doc, item_id))
                    if previous != (doc, item_id):
                        raise ValueError(f"Ambiguous rustdoc definition: {key}")

    def definition(self, doc, item_id):
        if str(item_id) in doc.index:
            return doc, str(item_id)
        summary = doc.paths.get(str(item_id))
        key = (doc.path(item_id), summary["kind"]) if summary else None
        return self.definitions.get(key, (doc, str(item_id)))

    def resolved(self, doc, reference, seen=frozenset()):
        path = (reference or {}).get("resolved_path")
        if not path:
            return None
        doc, item_id = self.definition(doc, path["id"])
        key = doc.crate, item_id
        if key in seen:
            raise ValueError(f"Cyclic type alias: {doc.path(item_id)}")
        item = doc.index.get(item_id)
        if item and (alias := item["inner"].get("type_alias")):
            return self.resolved(doc, alias["type"], seen | {key})
        return doc, item_id

    def is_element(self, doc, reference):
        target = self.resolved(doc, reference)
        return target is not None and target[0].path(target[1]) == ELEMENT

    def is_control(self, doc, item_id, item):
        for impl_id in next(iter(item["inner"].values())).get("impls", []):
            impl = doc.index[str(impl_id)]["inner"]["impl"]
            trait = impl["trait"]
            if not trait or impl["is_negative"]:
                continue
            args = (trait["args"] or {}).get("angle_bracketed", {}).get("args", [])
            source = self.resolved(doc, args[0].get("type")) if args else None
            if doc.path(trait["id"]) == WIDGET:
                return True
            if (doc.path(trait["id"]) == ("core", "convert", "From")
                    and source == (doc, item_id) and self.is_element(doc, impl["for"])):
                return True
        return False

    def add(self, export, doc, item_id, glob, ancestors):
        doc, item_id = self.definition(doc, item_id)
        path = doc.path(item_id)
        if "::".join(path) in SUPPORT_EXPORTS:
            return
        item = doc.index.get(item_id)
        if item is None:
            if glob or (path and doc.paths[item_id]["kind"] in
                        {"module", "struct", "enum", "type_alias", "function"}):
                self.unresolved.add(("::".join(export), "::".join(path)))
            return
        kind, body = next(iter(item["inner"].items()))
        if kind == "module":
            key = doc.crate, item_id
            if key not in ancestors:
                for entry in doc.exports(body["items"], export, ancestors | {key}):
                    self.add(*entry)
            return
        self.public_symbols[doc, item_id].add("::".join(export))
        if kind == "function":
            output = body["sig"]["output"]
            if self.is_element(doc, output) or (output and "impl_trait" in output):
                canonical = FACTORIES.get("::".join(path))
                if canonical is None:
                    self.opaque.add(("::".join(export), "::".join(path)))
                else:
                    self.add_constructor(canonical, export, doc, item_id)
                return
            reference = output
        elif kind in {"struct", "enum", "type_alias"}:
            reference = {"resolved_path": {"id": item_id}}
        else:
            return
        resolved = self.resolved(doc, reference)
        if resolved is None:
            return
        target_doc, target_id = resolved
        target = target_doc.index.get(target_id)
        canonical = "::".join(target_doc.path(target_id))
        if canonical in COMPOSITES or (target and self.is_control(target_doc, target_id, target)):
            if not canonical:
                raise ValueError(f"Missing canonical path for {export}")
            canonical = BUILDERS.get(canonical, canonical)
            source = target_doc, target_id
            self.control_sources[canonical][source] = "type"
            self.definition_controls[source] = canonical
            if kind == "function":
                self.add_constructor(canonical, export, doc, item_id)
            else:
                self.controls[canonical]["exports"].add("::".join(export))

    def add_constructor(self, canonical, export, doc, item_id):
        self.controls[canonical]["constructors"].add("::".join(export))
        self.control_sources[canonical][doc, item_id] = "constructor"
        self.constructor_sources.add((doc, item_id))


def features(metadata, docs):
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    pending = [metadata["resolve"]["root"]]
    visited = set()
    candidates = defaultdict(list)
    versions = {"libcosmic" if doc.crate == "cosmic" else doc.crate: doc.version for doc in docs}
    while pending:
        package_id = pending.pop()
        if package_id in visited:
            continue
        visited.add(package_id)
        package = packages[package_id]
        if versions.get(package["name"]) == package["version"]:
            candidates[package["name"]].append(package)
        pending.extend(nodes[package_id]["dependencies"])
    found = {}
    for name, version in versions.items():
        matches = candidates[name]
        local = [p for p in matches if p["source"] is None]
        matches = local or matches
        if len(matches) != 1:
            raise ValueError(f"Expected one resolved package for {name} {version}")
        found[name] = {"version": version, "features": sorted(nodes[matches[0]["id"]]["features"])}
    return dict(sorted(found.items()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--metadata", type=Path, required=True)
    parser.add_argument("--profile", required=True)
    parser.add_argument("--target", required=True)
    parser.add_argument("--check-manifest", action="store_true")
    parser.add_argument("rustdoc", type=Path, nargs="+")
    args = parser.parse_args()
    docs = [Rustdoc(path) for path in args.rustdoc]
    if len({doc.crate for doc in docs}) != len(docs):
        parser.error("supply one JSON file per crate")
    cosmic = next(doc for doc in docs if doc.crate == "cosmic")
    inventory = Inventory(docs)
    widget_id = next(item_id for item_id in cosmic.index[cosmic.root]["inner"]["module"]["items"]
                     if cosmic.path(item_id) == ("cosmic", "widget"))
    inventory.add(("cosmic", "widget"), cosmic, str(widget_id), False, frozenset())
    manifest = read(ROOT / "contracts/control-manifest.json")
    reviewed = set(manifest["upstream_constructors"].values())
    reviewed_types = {path for paths in manifest["upstream_types"].values() for path in paths}
    constructors = set().union(*(group["constructors"] for group in inventory.controls.values()))
    missing = sorted(reviewed - constructors)
    missing_types = sorted(reviewed_types - inventory.controls.keys())
    if args.check_manifest and (missing or missing_types):
        parser.error(f'{args.profile} is missing reviewed paths {", ".join(missing + missing_types)}')
    covered = sorted(canonical for canonical, group in inventory.controls.items()
                     if canonical in reviewed_types or reviewed.intersection(group["constructors"]))
    capabilities, capability_groups = capability_report(inventory)
    print(json.dumps({
        "profile": args.profile,
        "target": args.target,
        "libcosmic_revision": manifest["libcosmic_revision"],
        "iced_revision": manifest["iced_revision"],
        "packages": features(read(args.metadata), docs),
        "control_count": len(inventory.controls),
        "managed_coverage": {
            "canonical_count": len(covered),
            "uncovered": sorted(inventory.controls.keys() - set(covered)),
            "missing_types": missing_types,
        },
        "missing_managed_constructors": missing,
        "controls": [
            {"canonical": canonical, "capabilities": capabilities[canonical],
             **{kind: sorted(paths) for kind, paths in group.items()}}
            for canonical, group in sorted(inventory.controls.items())
        ],
        "capabilities": capability_groups,
        "opaque_factories": sorted(inventory.opaque),
        "unresolved_exports": sorted(inventory.unresolved),
    }, indent=2))


if __name__ == "__main__":
    main()
