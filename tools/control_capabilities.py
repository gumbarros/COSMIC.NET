"""Extract reviewable capability signals from public Rust APIs and trait implementations."""
from collections import defaultdict
import re

WIDGET = ("iced_core", "widget", "Widget")
FOCUS_MODULE = ("iced_core", "widget", "operation", "focusable")
FOCUSABLE = (*FOCUS_MODULE, "Focusable")
WIDGET_ID = ("iced_core", "id", "Id")
WINDOW_ID = ("iced_core", "window", "id", "Id")
ITEM_IDS = {
    ("cosmic", "widget", "segmented_button", "model", "Entity"),
    ("cosmic", "widget", "table", "model", "Entity"),
}


def type_name(node):
    """Render the common signature forms without carrying rustdoc-local IDs."""
    if node is None:
        return "()"
    kind, value = next(iter(node.items()))
    if kind in {"primitive", "generic"}:
        return value
    if kind == "borrowed_ref":
        prefix = "&mut " if value["is_mutable"] else "&"
        return prefix + type_name(value["type"])
    if kind == "slice":
        return f"[{type_name(value)}]"
    if kind == "tuple":
        return "(" + ", ".join(map(type_name, value)) + ")"
    if kind == "impl_trait":
        bounds = [bound["trait_bound"]["trait"] for bound in value if "trait_bound" in bound]
        return "impl " + " + ".join(type_name({"resolved_path": bound}) for bound in bounds)
    if kind == "resolved_path":
        name = value["path"]
        args = value["args"] or {}
        if bracketed := args.get("angle_bracketed"):
            types = [type_name(arg["type"]) for arg in bracketed["args"] if "type" in arg]
            if types:
                name += "<" + ", ".join(types) + ">"
        if parenthesized := args.get("parenthesized"):
            name += "(" + ", ".join(map(type_name, parenthesized["inputs"])) + ")"
            if parenthesized["output"] is not None:
                name += " -> " + type_name(parenthesized["output"])
        return name
    return "…"


def signal_roles(name):
    if re.search(r"(?:^|_)(?:focus(?:ed|able)?|unfocus(?:ed)?)(?:_|$)", name):
        yield "focus", "callback" if name.startswith("on_") else "focus_api"

    if re.search(r"(?:^|_)(?:select(?:ed|ion|ions)?|deselect(?:ed)?|options)(?:_|$)", name):
        role = "value"
        if name.startswith("on_"):
            role = "callback"
        elif name in {"options", "selections"}:
            role = "choices"
        elif "_on_focus" in name or "_delimiter" in name:
            role = "policy"
        elif name in {"select", "deselect"} or name.startswith(("select_", "deselect_", "clear_", "delete_")):
            role = "operation"
        yield "selection", role


def referenced_paths(doc, node):
    if isinstance(node, dict):
        if "resolved_path" in node:
            yield doc.path(node["resolved_path"]["id"])
        for value in node.values():
            yield from referenced_paths(doc, value)
    elif isinstance(node, list):
        for value in node:
            yield from referenced_paths(doc, value)


def identity_role(doc, name, node):
    paths = set(referenced_paths(doc, node))
    if WIDGET_ID in paths:
        return "widget_id"
    if WINDOW_ID in paths:
        return "window_id"
    if ITEM_IDS & paths:
        return "item_id"
    if (name in {"id", "set_id", "key", "keys", "item_key"} or
            re.search(r"(?:^|_)ids?(?:_|$)", name)):
        return "identifier_candidate"
    return None


def evidence(doc, item_id, symbol, source, exports=()):
    item = doc.index[item_id]
    if "function" not in item["inner"]:
        return None
    function = item["inner"]["function"]
    signature = function["sig"]
    callable_bounds = {}
    for predicate in function.get("generics", {}).get("where_predicates", []):
        bound = predicate.get("bound_predicate", {})
        generic = bound.get("type", {}).get("generic")
        if generic and any(
            constraint.get("trait_bound", {}).get("trait", {}).get("path", "").split("::")[-1]
            in {"Fn", "FnMut", "FnOnce"} for constraint in bound["bounds"]
        ):
            callable_bounds[generic] = {"impl_trait": bound["bounds"]}
    inputs = [
        (name, callable_bounds.get(node.get("generic"), node))
        for name, node in signature["inputs"] if name != "self"
    ]
    matches = defaultdict(set)
    for name in {item["name"], *(name for name, _ in inputs)}:
        for category, role in signal_roles(name):
            matches[category, role].add(name)
            if role == "callback" and name == item["name"] and len(inputs) == 1:
                matches[category, role].add(inputs[0][0])
    typed_identity = False
    for name, node in [*inputs, ("return", signature["output"])]:
        if role := identity_role(doc, name, node):
            matches["identity", role].add(name)
            typed_identity |= role != "identifier_candidate"
            if role == "item_id" and name.startswith("on_"):
                matches["selection", "item_activation_candidate"].add(name)
    if not typed_identity and (role := identity_role(doc, item["name"], None)):
        matches["identity", role].add(item["name"])
    if not matches:
        return None
    return {
        "symbol": symbol,
        "source": source,
        "exports": sorted(exports),
        "parameters": [
            {"name": name, "type": type_name(node), "resolved_types": sorted(
                {"::".join(path) for path in referenced_paths(doc, node) if path}
            )}
            for name, node in inputs
        ],
        "returns": type_name(signature["output"]),
        "signals": [
            {"category": category, "role": role, "matched": sorted(names)}
            for (category, role), names in sorted(matches.items())
        ],
    }


def methods(doc, item_id):
    item = doc.index[item_id]
    for impl_id in next(iter(item["inner"].values())).get("impls", []):
        impl = doc.index[str(impl_id)]["inner"]["impl"]
        trait = doc.path(impl["trait"]["id"]) if impl["trait"] else ()
        if trait and trait not in {WIDGET, FOCUSABLE}:
            continue
        for member_id in map(str, impl["items"]):
            member = doc.index[member_id]
            name = member["name"]
            if trait == WIDGET and name not in {"id", "set_id"}:
                continue
            if not trait and member["visibility"] != "public":
                continue
            symbol = "::".join(doc.path(item_id))
            source = "trait_impl" if trait else "method"
            path = f'<{symbol} as {"::".join(trait)}>::{name}' if trait else f"{symbol}::{name}"
            yield member_id, path, source


def capability_report(inventory):
    per_control = {}
    controls_by_signature = defaultdict(set)
    for canonical in sorted(inventory.controls):
        direct = []
        for (doc, item_id), source in inventory.control_sources[canonical].items():
            path = "::".join(doc.path(item_id))
            candidates = (
                [(item_id, path, source)] if source == "constructor" else methods(doc, item_id)
            )
            for member, symbol, origin in candidates:
                function = doc.index[member]["inner"].get("function")
                if function is None:
                    continue
                for _, node in function["sig"]["inputs"]:
                    for parameter_path in referenced_paths(doc, node):
                        if parameter_path:
                            controls_by_signature[parameter_path].add(canonical)
                exports = inventory.public_symbols.get((doc, member), ())
                if match := evidence(doc, member, symbol, origin, exports):
                    direct.append(match)
        per_control[canonical] = sorted(direct, key=evidence_key)

    controls_by_module = defaultdict(set)
    for (doc, item_id), canonical in inventory.definition_controls.items():
        controls_by_module[doc.path(item_id)[:-1]].add(canonical)

    related = []
    for (doc, item_id), exports in inventory.public_symbols.items():
        path = "::".join(doc.path(item_id))
        if not path:
            continue
        if (doc, item_id) in inventory.constructor_sources:
            continue
        item = doc.index[item_id]["inner"]
        if "struct" in item or "enum" in item:
            canonical = inventory.definition_controls.get((doc, item_id))
            if canonical is None:
                for member, symbol, source in methods(doc, item_id):
                    if match := evidence(doc, member, symbol, source):
                        match["same_module_controls"] = sorted(controls_by_module[doc.path(item_id)[:-1]])
                        match["used_as_parameter_by"] = sorted(controls_by_signature[doc.path(item_id)])
                        related.append(match)
        elif match := evidence(doc, item_id, path, "free_function", exports):
            match["same_module_controls"] = sorted(controls_by_module[doc.path(item_id)[:-1]])
            match["used_as_parameter_by"] = []
            related.append(match)

    focus_module = inventory.definitions.get((FOCUS_MODULE, "module"))
    if focus_module:
        doc, item_id = focus_module
        module = doc.index[item_id]["inner"]["module"]
        for export, _, child, _, _ in doc.exports(module["items"], FOCUS_MODULE):
            symbol = "::".join(export)
            if match := evidence(doc, child, symbol, "framework_operation", [symbol]):
                match["same_module_controls"] = []
                match["used_as_parameter_by"] = []
                related.append(match)

    groups = defaultdict(set)
    parameter_groups = defaultdict(lambda: defaultdict(set))
    for canonical, matches in per_control.items():
        for match in matches:
            for signal in match["signals"]:
                group = signal["category"], signal["role"]
                groups[group].add(canonical)
                for parameter in match["parameters"]:
                    if parameter["name"] in signal["matched"]:
                        shape = parameter["type"], tuple(parameter["resolved_types"])
                        parameter_groups[group][shape].add(canonical)

    return per_control, {
        "batches": [
            {
                "category": category,
                "role": role,
                "controls": sorted(controls),
                "parameter_types": [
                    {"type": name, "resolved_types": resolved, "controls": sorted(candidates)}
                    for (name, resolved), candidates in sorted(parameter_groups[category, role].items())
                ],
            }
            for (category, role), controls in sorted(groups.items())
        ],
        "supporting_api": sorted(related, key=evidence_key),
    }


def evidence_key(match):
    return (match["symbol"], match["source"], tuple(
        (arg["name"], arg["type"], tuple(arg["resolved_types"])) for arg in match["parameters"]
    ), match["returns"])
