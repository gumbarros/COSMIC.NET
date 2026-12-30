"""Regression coverage for control normalization and capability evidence."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from control_capabilities import capability_report
from control_inventory import Inventory, Rustdoc


def item(name, kind, body):
    return {"name": name, "visibility": "public", "inner": {kind: body}}


def path(crate_id, kind, *components):
    return {"crate_id": crate_id, "kind": kind, "path": components}


def reference(item_id):
    return {"resolved_path": {"id": item_id, "path": "Id", "args": None}}


class InventoryTest(unittest.TestCase):
    def test_resolves_both_module_and_constructor_for_a_shared_path(self):
        iced = {
            "root": 0, "crate_version": "1",
            "index": {
                0: item("iced_widget", "module", {"items": [1, 2]}),
                1: item("row", "module", {"items": [3]}),
                2: item("row", "function", {"sig": {"inputs": [], "output": reference(3)}}),
                3: item("Row", "struct", {"impls": [4, 10]}),
                4: item(None, "impl", {
                    "trait": {"id": 5, "args": None}, "is_negative": False, "items": [6],
                }),
                6: {
                    **item("set_id", "function", {"sig": {
                        "inputs": [["id", reference(7)]], "output": None,
                    }}),
                    "visibility": "default",
                },
                10: item(None, "impl", {"trait": None, "is_negative": False, "items": [11, 12, 13]}),
                11: item("window_id", "function", {"sig": {
                    "inputs": [["id", reference(8)]], "output": None,
                }}),
                12: {
                    **item("focus", "function", {"sig": {"inputs": [], "output": None}}),
                    "visibility": "crate",
                },
                13: item("on_selected", "function", {
                    "sig": {"inputs": [["f", {"generic": "F"}]], "output": None},
                    "generics": {"where_predicates": [{"bound_predicate": {
                        "type": {"generic": "F"},
                        "bounds": [{"trait_bound": {"trait": {
                            "id": 9, "path": "Fn",
                            "args": {"parenthesized": {"inputs": [{"primitive": "usize"}], "output": None}},
                        }}}],
                    }}]},
                }),
            },
            "paths": {
                1: path(0, "module", "iced_widget", "row"),
                2: path(0, "function", "iced_widget", "row"),
                3: path(0, "struct", "iced_widget", "row", "Row"),
                5: path(1, "trait", "iced_core", "widget", "Widget"),
                7: path(1, "struct", "iced_core", "id", "Id"),
                8: path(1, "struct", "iced_core", "window", "id", "Id"),
                9: path(1, "trait", "core", "ops", "function", "Fn"),
            },
        }
        cosmic = {
            "root": 0, "crate_version": "1",
            "index": {
                0: item("cosmic", "module", {"items": [1]}),
                1: item("widget", "module", {"items": [2, 3, 4]}),
                2: item(None, "use", {"name": "row", "id": 5, "is_glob": False}),
                3: item(None, "use", {"name": "row", "id": 6, "is_glob": False}),
                4: item("RowAlias", "type_alias", {"type": reference(7)}),
            },
            "paths": {
                1: path(0, "module", "cosmic", "widget"),
                4: path(0, "type_alias", "cosmic", "widget", "RowAlias"),
                5: path(1, "module", "iced_widget", "row"),
                6: path(1, "function", "iced_widget", "row"),
                7: path(1, "struct", "iced_widget", "row", "Row"),
            },
        }
        with TemporaryDirectory() as directory:
            docs = []
            for name, data in [("cosmic", cosmic), ("iced_widget", iced)]:
                filename = Path(directory) / (name + ".json")
                filename.write_text(json.dumps(data), encoding="utf-8")
                docs.append(Rustdoc(filename))
        inventory = Inventory(docs)
        inventory.add(("cosmic", "widget"), docs[0], "1", False, frozenset())
        self.assertEqual(inventory.controls, {
            "iced_widget::row::Row": {
                "exports": {"cosmic::widget::row::Row", "cosmic::widget::RowAlias"},
                "constructors": {"cosmic::widget::row"},
            },
        })
        self.assertFalse(inventory.unresolved)
        direct, report = capability_report(inventory)
        row = "iced_widget::row::Row"
        self.assertEqual(
            [(batch["category"], batch["role"], batch["controls"]) for batch in report["batches"]],
            [("identity", "widget_id", [row]), ("identity", "window_id", [row]),
             ("selection", "callback", [row])],
        )
        self.assertEqual(
            [entry["source"] for entry in direct[row]], ["trait_impl", "method", "method"]
        )
        self.assertEqual(
            report["batches"][2]["parameter_types"][0]["type"], "impl Fn(usize)"
        )


if __name__ == "__main__":
    unittest.main()
