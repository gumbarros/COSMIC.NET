#!/usr/bin/env python3
"""Generate/check Cosmic wire v0.4 fixtures; specification helper, not runtime."""
import argparse
import json
from pathlib import Path
import struct

OUT = Path(__file__).resolve().parents[1] / "contracts" / "vectors.json"
def record(op, body=b""):
    return struct.pack("<HHI", op, 0, len(body)) + body
def frame(kind, seq, rev, payload):
    return struct.pack("<4sHHHHIQQ", b"CSUI", 0, 4, kind, 0, len(payload), seq, rev) + payload
def create(id_, kind):
    return record(1, struct.pack("<QH", id_, kind))
def string(s):
    b = s.encode("utf-8")
    return struct.pack("<I", len(b)) + b
def set_(id_, prop, typ, val):
    return record(2, struct.pack("<QHH", id_, prop, typ) + val)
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
        ("previous_wire_version", False, patch[:6] + b"\x03\x00" + patch[8:], "exact version match"),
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
    return {"protocol": "0.4", "fixtures": [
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
