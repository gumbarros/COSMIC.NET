#!/usr/bin/env python3
"""Generate/check Cosmic wire v0.5 fixtures; specification helper, not runtime."""
import argparse
import json
from pathlib import Path
import struct

OUT = Path(__file__).resolve().parents[1] / "contracts" / "vectors.json"
def record(op, body=b""):
    return struct.pack("<HHI", op, 0, len(body)) + body
def frame(kind, seq, rev, payload):
    return struct.pack("<4sHHHHIQQ", b"CSUI", 0, 5, kind, 0, len(payload), seq, rev) + payload
def create(id_, kind):
    return record(1, struct.pack("<QH", id_, kind))
def string(s):
    b = s.encode("utf-8")
    return struct.pack("<I", len(b)) + b
def set_(id_, prop, typ, val):
    return record(2, struct.pack("<QHH", id_, prop, typ) + val)
def selection(selected_id, items):
    return struct.pack("<QI", selected_id, len(items)) + b"".join(
        struct.pack("<Q", item_id) + string(text) for item_id, text in items
    )
def menu(items):
    return struct.pack("<H", len(items)) + b"".join(
        struct.pack("<QQBB", item_id, parent_id, kind, enabled) + string(label)
        for item_id, parent_id, kind, enabled, label in items
    )
def table(selected_id, columns, rows):
    return (struct.pack("<QHH", selected_id, len(columns), len(rows))
            + b"".join(struct.pack("<Qf", column_id, width) + string(title)
                       for column_id, width, title in columns)
            + b"".join(struct.pack("<Q", row_id) + b"".join(string(cell) for cell in cells)
                       for row_id, cells in rows))
def insert(parent, child, index):
    return record(3, struct.pack("<QQI", parent, child, index))
def ev(op, seq, rev, body=b""):
    return frame(2, seq, rev, record(op, body))
def vectors():
    initial = frame(1, 1, 0, b"".join([
        create(1, 1), create(2, 2), create(3, 3), create(4, 4),
        set_(1, 1, 1, string("Minha aplicação")),
        set_(2, 6, 3, struct.pack("<f", 12)),
        set_(3, 4, 1, string("Olá, COSMIC!")),
        set_(4, 4, 1, string("Salvar")),
        insert(1, 2, 0), insert(2, 3, 0), insert(2, 4, 1),
        record(5, struct.pack("<Q", 1))
    ]))
    patch = frame(1, 2, 1, set_(3, 4, 1, string("Salvo!")))
    cases = [
        ("initial", True, initial, "base revision 0; 12 records"),
        ("initial_ack", True, ev(0x101, 1, 1, struct.pack("<Q", 1)), "commits initial tree"),
        ("ready", True, ev(0x100, 2, 1), "native startup complete"),
        ("click", True, ev(0x103, 3, 1, struct.pack("<Q", 4)), "button id 4"),
        ("patch", True, patch, "update TextBlock id 3"),
        ("patch_ack", True, ev(0x101, 4, 2, struct.pack("<Q", 2)), "commits patch"),
        ("wake", True, ev(0x104, 5, 2), "dispatcher wake"),
        ("close_requested", True, ev(0x105, 6, 2), "informational close request"),
        ("closed", True, ev(0x106, 7, 2), "last callback"),
        ("reject", True, ev(0x102, 4, 1, struct.pack("<Qi", 2, -5) + string("Invalid patch")), "unchanged revision"),
        ("fatal", True, ev(0x107, 5, 1, struct.pack("<i", -6) + string("")), "empty diagnostic is valid"),
        ("move_and_delete", True, frame(1, 3, 2, b"".join([
            record(6, struct.pack("<QI", 4, 0)),
            record(4, struct.pack("<Q", 3)),
            set_(4, 5, 2, b"\0"),
            set_(2, 8, 4, struct.pack("<H", 1)),
        ])), "move, delete, bool and enum"),
        ("textbox_initial", True, frame(1, 1, 0, b"".join([
            create(1, 1), create(2, 5),
            set_(2, 10, 1, string("Olá")), set_(2, 11, 1, string("Seu nome")),
            insert(1, 2, 0), record(5, struct.pack("<Q", 1))
        ])), "TextBox initial value and placeholder"),
        ("text_changed", True, ev(0x108, 3, 1, struct.pack("<Q", 2) + string("日本")), "committed input"),
        ("text_cleared", True, ev(0x108, 4, 1, struct.pack("<Q", 2) + string("")), "empty input"),
        ("text_changed_zero_id", False, ev(0x108, 3, 1, struct.pack("<Q", 0) + string("a")), "requires a widget ID"),
        ("text_changed_multiline", False, ev(0x108, 3, 1, struct.pack("<Q", 2) + string("a\nb")), "single line"),
        ("text_changed_embedded_nul", False, ev(0x108, 3, 1, struct.pack("<Q", 2) + string("a\0")), "NUL is reserved"),
        ("textbox_multiline_placeholder", False, frame(1, 2, 1, set_(2, 11, 1, string("a\rb"))), "single line"),
        ("control_pilot", True, frame(1, 1, 0, b"".join([
            create(1, 1), create(2, 8), create(3, 2), create(4, 6), create(5, 7),
            set_(2, 3, 3, struct.pack("<f", 160)), set_(4, 4, 1, string("Check")),
            set_(4, 12, 2, b"\1"), set_(5, 12, 2, b"\0"),
            insert(1, 2, 0), insert(2, 3, 0), insert(3, 4, 0), insert(3, 5, 1),
            record(5, struct.pack("<Q", 1)),
        ])), "CheckBox, Toggler and vertical ScrollView"),
        ("static_display", True, frame(1, 1, 0, b"".join([
            create(1, 1), create(2, 2), create(3, 9), create(4, 10), create(5, 11),
            set_(3, 13, 3, struct.pack("<f", 0.75)), set_(3, 2, 3, struct.pack("<f", 250)),
            set_(4, 14, 1, string("folder-symbolic")), set_(4, 3, 3, struct.pack("<f", 24)),
            set_(5, 15, 1, string("Café.png")),
            insert(1, 2, 0), insert(2, 3, 0), insert(2, 4, 1), insert(2, 5, 2),
            record(5, struct.pack("<Q", 1)),
        ])), "ProgressBar, XDG Icon and local Image"),
        ("progress_above_one", False, frame(1, 2, 1, set_(3, 13, 3, struct.pack("<f", 1.25))), "unit interval"),
        ("progress_below_zero", False, frame(1, 2, 1, set_(3, 13, 3, struct.pack("<f", -0.25))), "unit interval"),
        ("image_source_wrong_type", False, frame(1, 2, 1, set_(5, 15, 2, b"\1")), "requires a path string"),
        ("slider_initial", True, frame(1, 1, 0, b"".join([
            create(1, 1), create(2, 12), set_(2, 16, 3, struct.pack("<f", 0.25)),
            insert(1, 2, 0), record(5, struct.pack("<Q", 1)),
        ])), "Slider value in the unit interval"),
        ("slider_changed", True, ev(0x10A, 3, 1, struct.pack("<Qf", 2, 0.75)), "native user edit"),
        ("slider_changed_invalid_value", False, ev(0x10A, 3, 1, struct.pack("<Qf", 2, float("nan"))), "finite fraction"),
        ("slider_changed_zero_id", False, ev(0x10A, 3, 1, struct.pack("<Qf", 0, 0.75)), "requires a widget ID"),
        ("slider_changed_outside_range", False, ev(0x10A, 3, 1, struct.pack("<Qf", 2, 1.25)), "unit interval"),
        ("checked_changed", True, ev(0x109, 4, 1, struct.pack("<QB", 4, 1)), "native user toggle"),
        ("checked_changed_invalid_bool", False, ev(0x109, 4, 1, struct.pack("<QB", 4, 2)), "bool is 0 or 1"),
        ("checked_changed_zero_id", False, ev(0x109, 4, 1, struct.pack("<QB", 0, 1)), "requires a widget ID"),
        ("is_checked_wrong_type", False, frame(1, 2, 1, set_(4, 12, 1, string("true"))), "requires bool"),
        ("dropdown_initial", True, frame(1, 1, 0, b"".join([
            create(1, 1), create(2, 25),
            set_(2, 18, 5, selection(20, [(10, "Água"), (20, "Café"), (30, "Café")])),
            insert(1, 2, 0), record(5, struct.pack("<Q", 1)),
        ])), "stable item identity, including duplicate labels"),
        ("dropdown_clear", True, frame(1, 2, 1, set_(2, 18, 5, selection(0, []))), "empty list and no selection"),
        ("selection_changed", True, ev(0x10B, 3, 1, struct.pack("<QQ", 2, 30)), "native selection reports item identity"),
        ("selection_changed_zero_item", False, ev(0x10B, 3, 1, struct.pack("<QQ", 2, 0)), "native selection names an item"),
        ("selection_missing_item", False, frame(1, 2, 1, set_(2, 18, 5, selection(20, [(10, "A")]))), "selected item must be listed"),
        ("selection_duplicate_ids", False, frame(1, 2, 1, set_(2, 18, 5, selection(0, [(10, "A"), (10, "B")]))), "item IDs must be unique"),
        ("selection_zero_item_id", False, frame(1, 2, 1, set_(2, 18, 5, selection(0, [(0, "A")]))), "item IDs must be nonzero"),
        ("selection_multiline_label", False, frame(1, 2, 1, set_(2, 18, 5, selection(0, [(10, "A\nB")]))), "labels are single line"),
        ("selection_unbounded_count", False, frame(1, 2, 1, set_(2, 18, 5, struct.pack("<QI", 0, 0xFFFFFFFF))), "bounded decoding"),
        ("aspect_ratio_zero", False, frame(1, 2, 1, set_(2, 17, 3, struct.pack("<f", 0))), "aspect ratio must be positive"),
        ("layout_properties", True, frame(1, 2, 1, b"".join([
            create(2, 29), set_(2, 19, 4, struct.pack("<H", 3)),
            create(3, 16), set_(3, 17, 3, struct.pack("<f", 1.5)),
        ])), "grid columns and positive aspect ratio"),
        ("grid_columns_zero", False, frame(1, 2, 1, set_(2, 19, 4, struct.pack("<H", 0))), "grid requires at least one column"),
        ("grid_columns_limit", False, frame(1, 2, 1, set_(2, 19, 4, struct.pack("<H", 10001))), "grid column limit"),
        ("vertical_slider", True, frame(1, 2, 1, b"".join([
            create(2, 18), set_(2, 3, 3, struct.pack("<f", 100)),
            set_(2, 16, 3, struct.pack("<f", 0.25)),
        ])), "vertical slider shares the scalar value contract"),
        ("canvas_shapes", True, frame(1, 2, 1, set_(2, 20, 6, b"".join([
            struct.pack("<H", 3),
            struct.pack("<B4B4f", 1, 255, 0, 0, 255, 0, 0, 20, 12),
            struct.pack("<B4B3f", 2, 0, 255, 0, 128, 12, 10, 5),
            struct.pack("<B4B5f", 3, 0, 0, 255, 255, 1, 2, 18, 9, 2),
        ]))), "ordered native drawing primitives"),
        ("canvas_invalid_radius", False, frame(1, 2, 1, set_(2, 20, 6,
            struct.pack("<HB4B3f", 1, 2, 255, 0, 0, 255, 0, 0, 0))), "positive finite radius"),
        ("canvas_oversized_count", False, frame(1, 2, 1, set_(2, 20, 6,
            struct.pack("<H", 257))), "drawing count is bounded before allocation"),
        ("layout_bounds", True, frame(1, 2, 1, b"".join([
            set_(2, 21, 4, struct.pack("<H", 2)),
            set_(3, 22, 3, struct.pack("<f", 600)),
            set_(4, 23, 3, struct.pack("<f", 400)),
            set_(4, 24, 3, struct.pack("<f", 300)),
        ])), "theme layer, responsive breakpoint, and autosize limits"),
        ("unknown_theme_layer", False, frame(1, 2, 1, set_(2, 21, 4,
            struct.pack("<H", 3))), "layer enum is closed"),
        ("calendar_leap_date", True, frame(1, 2, 1, set_(2, 25, 7,
            struct.pack("<HBB", 2028, 2, 29))), "valid Gregorian leap date"),
        ("calendar_date_changed", True, ev(0x10C, 3, 1,
            struct.pack("<QHBB", 2, 2028, 2, 29)), "native date selection"),
        ("calendar_invalid_date", False, frame(1, 2, 1, set_(2, 25, 7,
            struct.pack("<HBB", 2027, 2, 29))), "invalid Gregorian date"),
        ("calendar_year_limit", False, ev(0x10C, 3, 1,
            struct.pack("<QHBB", 2, 9999, 1, 1)), "native calendar year is bounded"),
        ("modal_actions", True, frame(1, 2, 1, b"".join([
            set_(2, 29, 2, b"\x01"), set_(3, 30, 4, struct.pack("<H", 3)),
        ])), "modal popover and two dialog action slots"),
        ("unknown_dialog_slot", False, frame(1, 2, 1, set_(2, 30, 4,
            struct.pack("<H", 4))), "unknown flag in dialog slots"),
        ("grouped_dropdown", True, frame(1, 2, 1, b"".join([
            create(2, 51),
            set_(2, 18, 5, selection(20, [(10, "Água"), (20, "Café")])),
            set_(2, 31, 8, struct.pack("<HH", 2, 1) + string("Cold")
                 + struct.pack("<H", 1) + string("Hot")),
        ])), "ordered native dropdown groups"),
        ("dropdown_group_empty", False, frame(1, 2, 1, set_(2, 31, 8,
            struct.pack("<HH", 1, 0) + string("Empty"))), "a group must contain options"),
        ("menu_initial", True, frame(1, 1, 0, b"".join([
            create(1, 1), create(2, 52), set_(2, 32, 9, menu([
                (10, 0, 2, 1, "Arquivo"), (11, 10, 1, 1, "Abrir"),
                (12, 10, 3, 0, ""), (13, 10, 2, 1, "Recentes"),
                (14, 13, 1, 0, "Abrir"),
            ])), insert(1, 2, 0), record(5, struct.pack("<Q", 1)),
        ])), "nested menu with stable IDs, separator and disabled command"),
        ("responsive_menu_initial", True, frame(1, 1, 0, create(2, 54) + set_(2, 32, 9,
            menu([(1, 0, 2, 1, "File"), (2, 1, 1, 1, "Open")]))),
            "responsive menu shares the menu value"),
        ("menu_invoked", True, ev(0x10D, 3, 1, struct.pack("<QQ", 2, 11)), "native menu command"),
        ("menu_invoked_zero_command", False, ev(0x10D, 3, 1, struct.pack("<QQ", 2, 0)), "requires a command ID"),
        ("menu_duplicate_id", False, frame(1, 2, 1, set_(2, 32, 9, menu([
            (1, 0, 2, 1, "Folder"), (1, 1, 1, 1, "Command"),
        ]))), "item IDs are unique"),
        ("menu_wrong_parent_kind", False, frame(1, 2, 1, set_(2, 32, 9, menu([
            (1, 0, 1, 1, "Command"), (2, 1, 1, 1, "Child"),
        ]))), "only folders host children"),
        ("menu_noncontiguous_subtree", False, frame(1, 2, 1, set_(2, 32, 9, menu([
            (1, 0, 2, 1, "Folder"), (2, 1, 1, 1, "Child"),
            (3, 0, 1, 1, "Root"), (4, 1, 1, 1, "Late child"),
        ]))), "folder subtrees are contiguous"),
        ("menu_empty_folder", False, frame(1, 2, 1, set_(2, 32, 9, menu([
            (1, 0, 2, 1, "Empty"),
        ]))), "folders require a child"),
        ("editor_initial", True, frame(1, 2, 1, create(2, 56) + set_(2, 33, 1,
            string("First line\nSegunda linha"))), "native editor text supports line breaks"),
        ("editor_text_changed", True, ev(0x10E, 3, 1, struct.pack("<Q", 2)
            + string("Hello\nCOSMIC")), "native document edit"),
        ("editor_text_nul", False, ev(0x10E, 3, 1, struct.pack("<Q", 2)
            + string("a\x00b")), "NUL is forbidden in multiline text too"),
        ("owned_composition", True, frame(1, 2, 1, create(2, 63) + create(3, 69)), "native Lazy and RcElementWrapper IDs"),
        ("color_set", True, frame(1, 2, 1, set_(2, 36, 12, bytes([0, 128, 255]))), "set picker RGB"),
        ("color_truncated", False, frame(1, 2, 1, set_(2, 36, 12, bytes([0, 128]))), "RGB requires three components"),
        ("color_changed", True, ev(0x110, 3, 1, struct.pack("<QBBB", 2, 0, 128, 255)), "applied native color"),
        ("color_changed_zero_id", False, ev(0x110, 3, 1, struct.pack("<QBBB", 0, 0, 128, 255)), "color event needs a widget ID"),
        ("toast_show", True, frame(1, 2, 1, set_(2, 35, 11,
            struct.pack("<Q", 17) + string("Saved"))), "show native toast with stable ID"),
        ("toast_clear", True, frame(1, 2, 1, set_(2, 35, 11,
            struct.pack("<Q", 0) + string(""))), "clear current toast"),
        ("toast_missing_id", False, frame(1, 2, 1, set_(2, 35, 11,
            struct.pack("<Q", 0) + string("Missing ID"))), "nonempty text requires a toast ID"),
        ("toast_expired", True, ev(0x10F, 3, 1, struct.pack("<QQ", 2, 17)), "dismiss or expire active toast"),
        ("drag_text", True, frame(1, 2, 1, create(4, 66) + set_(4, 46, 1,
            string("Café\nCOSMIC"))), "native drag supports multiline UTF-8 text"),
        ("drag_started", True, ev(0x11A, 3, 1, struct.pack("<QH", 4, 1)), "native drag source phase"),
        ("drag_unknown_phase", False, ev(0x11A, 3, 1, struct.pack("<QH", 4, 4)), "drag phase enum is closed"),
        ("drop_text", True, ev(0x11B, 3, 1, struct.pack("<Q", 5)
            + string("Olá")), "native copy drop completed"),
        ("drop_invalid_utf8", False, ev(0x11B, 3, 1, struct.pack("<QI", 5, 1)
            + b"\xff"), "drop is strict UTF-8"),
        ("reorder_request", True, ev(0x11C, 3, 1, struct.pack("<QHQQQ", 6, 3, 8, 9, 7)),
            "proposed order preserves child IDs"),
        ("reorder_duplicates", False, ev(0x11C, 3, 1, struct.pack("<QHQQ", 6, 2, 7, 7)),
            "duplicate reorder child IDs"),
        ("reorder_zero_child", False, ev(0x11C, 3, 1, struct.pack("<QHQQ", 6, 2, 7, 0)),
            "reorder cannot name a zero ID"),
        ("reorder_exceeds_limit", False, ev(0x11C, 3, 1, struct.pack("<QH", 6, 10001)),
            "reorder count is bounded"),
        ("reorder_truncated", False, ev(0x11C, 3, 1, struct.pack("<QHQ", 6, 2, 7)),
            "a reorder count must match its ID array"),
        ("previous_wire_version", False, patch[:6] + b"\x04\x00" + patch[8:], "exact version match"),
        ("table_initial", True, frame(1, 1, 0, create(2, 57) + set_(2, 34, 10, table(
            20, [(1, 120, "Nome"), (2, 0, "Status")],
            [(10, ["Café", "Ready"]), (20, ["Café", "Ready"])],
        ))), "ordered columns and two separately identified rows with identical text"),
        ("compact_table_empty", True, frame(1, 1, 0,
            create(2, 58) + set_(2, 34, 10, table(0, [], []))), "empty compact table"),
        ("table_duplicate_row_id", False, frame(1, 2, 1, set_(2, 34, 10, table(
            0, [(1, 0, "Name")], [(10, ["A"]), (10, ["B"])],
        ))), "row IDs must be unique"),
        ("table_stale_selection", False, frame(1, 2, 1, set_(2, 34, 10, table(
            99, [(1, 0, "Name")], [(10, ["A"])],
        ))), "selected row must be present"),
        ("table_column_width_nan", False, frame(1, 2, 1, set_(2, 34, 10,
            table(0, [(1, float("nan"), "Name")], []))), "column width must be finite"),
        ("table_truncated_row", False, frame(1, 2, 1, set_(2, 34, 10,
            table(0, [(1, 0, "Name"), (2, 0, "State")], [(10, ["A"])]))), "cell count must match columns"),
        ("pane_grid_and_rectangle_tracker", True, frame(1, 2, 1,
            create(2, 64) + create(3, 65) + set_(2, 38, 3, struct.pack("<f", 0.25))),
            "pane grid uses a bounded ratio and tracker renders native container bounds"),
        ("pane_ratio_invalid", False, frame(1, 2, 1, set_(2, 38, 3, struct.pack("<f", -0.25))),
            "pane ratio must be a unit fraction"),
        ("pane_resized", True, ev(0x114, 3, 1, struct.pack("<Qf", 2, 0.75)), "native divider resize"),
        ("pane_resized_nan", False, ev(0x114, 3, 1, struct.pack("<Qf", 2, float("nan"))),
            "native divider ratio must be finite"),
        ("rectangle_changed", True, ev(0x115, 3, 1, struct.pack("<Qffff", 3, -2, 12, 50, 0)),
            "tracked origins may be negative and dimensions may be zero"),
        ("rectangle_negative_width", False, ev(0x115, 3, 1, struct.pack("<Qffff", 3, 2, 12, -1, 20)),
            "tracked dimensions must be nonnegative"),
        ("rectangle_nonfinite_origin", False, ev(0x115, 3, 1, struct.pack("<Qffff", 3, 2, float("inf"), 50, 20)),
            "tracked origins must be finite"),
        ("bad_magic", False, b"BAD!" + patch[4:], "reject header"),
        ("truncated", False, patch[:-1], "reject frame size"),
        ("unknown_opcode", False, frame(1, 2, 1, record(999)), "reject record"),
        ("invalid_utf8", False, frame(1, 2, 1, set_(3, 4, 1, b"\x01\0\0\0\xff")), "reject string"),
        ("nonfinite_spacing", False, frame(1, 2, 1, set_(2, 6, 3, struct.pack("<f", float("nan")))), "reject value"),
        ("zero_sequence", False, frame(1, 0, 1, patch[32:]), "sequences start at one"),
        ("frame_flags", False, patch[:10] + b"\x01" + patch[11:], "reserved header flags"),
        ("record_flags", False, patch[:34] + b"\x01" + patch[35:], "reserved TLV flags"),
        ("truncated_record", False, frame(1, 2, 1, patch[32:-1]), "valid frame length, truncated TLV"),
        ("wrong_value_type", False, frame(1, 2, 1, set_(4, 5, 1, string("true"))), "property expects a bool"),
        ("invalid_bool", False, frame(1, 2, 1, set_(4, 5, 2, b"\x02")), "bool must be zero or one"),
        ("reserved_orientation", False, frame(1, 2, 1, set_(2, 8, 4, b"\x02\0")), "unknown enum value"),
        ("embedded_nul", False, frame(1, 2, 1, set_(3, 4, 1, string("Olá\0"))), "NUL is reserved"),
        ("invalid_width", False, frame(1, 2, 1, set_(1, 2, 3, struct.pack("<f", 0))), "width must be positive"),
        ("positive_reject_status", False, ev(0x102, 4, 1, struct.pack("<Qi", 2, 5) + string("")), "reject status must be negative"),
        ("multiple_events", False, frame(2, 5, 2, record(0x104) + record(0x105)), "event frame has exactly one record"),
    ]
    return {"protocol": "0.5", "fixtures": [
        {"name": n, "valid": ok, "hex": b.hex(), "note": note} for n,ok,b,note in cases
    ]}
def main():
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--format", choices=["tsv"], help="emit checked-in fixtures for test runners")
    args = parser.parse_args()
    if args.format == "tsv":
        for fixture in json.loads(OUT.read_text(encoding="utf-8"))["fixtures"]:
            print(f"{fixture['name']}\t{int(fixture['valid'])}\t{fixture['hex']}")
        return
    suite = vectors()
    s = json.dumps(suite, ensure_ascii=False, indent=2) + "\n"
    if args.check:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != s:
            raise SystemExit("Fixtures mismatch: regenerate only with intentional contract change.")
        print(f"Protocol fixtures match ({len(suite['fixtures'])} cases).")
    else:
        OUT.write_text(s, encoding="utf-8")
        print(OUT)
if __name__ == "__main__":
    main()
