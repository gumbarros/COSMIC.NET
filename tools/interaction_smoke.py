#!/usr/bin/env python3
"""Exercise the managed TextInput sample on an actual COSMIC Wayland session.

Requires Python GObject/Gio, wl-copy/wl-paste, Fcitx5 with Pinyin, cosmic-randr,
and the COSMIC capture/virtual-keyboard protocols. No packages are installed.
Changes to theme, output scale, accessibility status, IME group and text clipboard are restored.
Use a disposable desktop session: the test briefly changes its display settings.
"""
import argparse
import collections
import hashlib
import json
import math
import os
from pathlib import Path
import queue
import re
import subprocess
import struct
import threading
import time
import zlib

from wayland_interactions import Desktop

ROOT = Path(__file__).resolve().parents[1]
TITLE = 'Cosmic.Net — TextBox'


def run(*args, **kwargs):
    if args[0] == 'wl-copy':
        # Its background selection owner inherits stdout/stderr. Capturing those
        # pipes would keep communicate() waiting until ownership is lost.
        return subprocess.run(args, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              timeout=15, **kwargs)
    return subprocess.run(args, check=True, capture_output=True, timeout=15, **kwargs)


class Sample:
    def __init__(self, artifacts):
        self.events = []
        self.queue = queue.Queue()
        self.log = (artifacts / 'wayland.log').open('w')
        self.process = subprocess.Popen(
            ['dotnet', str(ROOT / 'samples/TextInput/bin/Debug/net11.0/TextInput.dll'), '--interaction-smoke'],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log,
            text=True, bufsize=1, env={**os.environ, 'WAYLAND_DEBUG': 'client'})
        def read():
            for line in self.process.stdout:
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                self.events.append(event)
                self.queue.put(event)
        self.reader = threading.Thread(target=read, daemon=True)
        self.reader.start()
        try:
            self.wait('ready', timeout=15)
        except Exception:
            self.process.terminate()
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill(); self.process.wait()
            self.reader.join(timeout=1)
            self.log.close()
            raise

    def wait(self, kind, data=None, timeout=5):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            try:
                event = self.queue.get(timeout=max(0.01, deadline - time.monotonic()))
            except queue.Empty:
                break
            if event['kind'] == kind and (data is None or event['data'] == data):
                return event['data']
        raise AssertionError(f'Missing event {kind}: {data!r}; recent={self.events[-5:]}')

    def command(self, command):
        self.process.stdin.write(command + '\n')
        self.process.stdin.flush()
        self.wait('command', command)

    def snapshot(self):
        self.process.stdin.write('snapshot\n'); self.process.stdin.flush()
        result = self.wait('snapshot')
        self.wait('command', 'snapshot')
        return result

    def close(self, artifacts):
        stop_error = None
        try:
            if self.process.poll() is None:
                self.command('stop')
        except Exception as error:
            stop_error = error
        try:
            self.process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.process.kill(); self.process.wait()
        self.reader.join(timeout=1)
        self.log.close()
        (artifacts / 'events.json').write_text(json.dumps(self.events, ensure_ascii=False, indent=2) + '\n')
        if self.process.returncode:
            raise RuntimeError(f'Sample exit {self.process.returncode}')
        if stop_error:
            raise stop_error


def dbus_helpers():
    from gi.repository import Gio, GLib
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    def fcitx(method, signature=None, args=()):
        params = GLib.Variant(signature, args) if signature else None
        return bus.call_sync('org.fcitx.Fcitx5', '/controller', 'org.fcitx.Fcitx.Controller1', method,
                             params, None, Gio.DBusCallFlags.NONE, 5000, None).unpack()
    return fcitx, bus


def poll_until(probe, message):
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        result = probe()
        if result:
            return result
        time.sleep(0.1)
    raise AssertionError(message)


class AccessiblePilot:
    BUS = 'org.a11y.Bus'
    BUS_PATH = '/org/a11y/bus'
    ACCESSIBLE = 'org.a11y.atspi.Accessible'
    VALUE = 'org.a11y.atspi.Value'
    PROPERTIES = 'org.freedesktop.DBus.Properties'
    # Stable AT-SPI role IDs and bit positions in GetState's low word.
    CHECK_BOX, SLIDER, TOGGLE_BUTTON = 7, 51, 62
    CHECKED, FOCUSABLE, FOCUSED, PRESSED = 1 << 4, 1 << 11, 1 << 12, 1 << 20

    def __init__(self, bus, restore):
        from gi.repository import Gio, GLib
        self.Gio, self.GLib = Gio, GLib
        self.address = self.call(bus, (self.BUS, self.BUS_PATH), self.BUS, 'GetAddress')[0]
        self.bus = Gio.DBusConnection.new_for_address_sync(
            self.address, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT
            | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)
        restore.append(lambda: self.bus.close_sync(None))
        status = 'org.a11y.Status'
        prop = 'ScreenReaderEnabled'
        target = (self.BUS, self.BUS_PATH)
        previous = self.call(bus, target, self.PROPERTIES, 'Get', '(ss)', (status, prop))[0]

        def set_status(enabled):
            self.call(bus, target, self.PROPERTIES, 'Set', '(ssv)',
                      (status, prop, GLib.Variant('b', enabled)))

        if not previous:
            restore.append(lambda: set_status(previous))
            set_status(True)

    def call(self, bus, ref, interface, method, signature=None, args=()):
        params = self.GLib.Variant(signature, args) if signature else None
        return bus.call_sync(*ref, interface, method, params, None,
                             self.Gio.DBusCallFlags.NONE, 2000, None).unpack()

    def get(self, ref, interface, prop):
        return self.call(self.bus, ref, self.PROPERTIES, 'Get', '(ss)', (interface, prop))[0]

    def accessible(self, ref, method):
        return self.call(self.bus, ref, self.ACCESSIBLE, method)[0]

    def controls(self, pid):
        registry = ('org.a11y.atspi.Registry', '/org/a11y/atspi/accessible/root')
        dbus = ('org.freedesktop.DBus', '/org/freedesktop/DBus')
        for app in self.accessible(registry, 'GetChildren'):
            try:
                owner = self.call(self.bus, dbus, dbus[0], 'GetConnectionUnixProcessID', '(s)', (app[0],))[0]
            except self.GLib.Error:
                continue  # Another application can exit while its registry entry is read.
            if owner != pid:
                continue
            pending = [app]
            visited = set()
            found = {}
            while pending:
                ref = tuple(pending.pop())
                if ref in visited:
                    continue
                visited.add(ref)
                role = self.accessible(ref, 'GetRole')
                if role in (self.CHECK_BOX, self.TOGGLE_BUTTON, self.SLIDER):
                    found[(role, self.get(ref, self.ACCESSIBLE, 'Name'))] = ref
                pending.extend(self.accessible(ref, 'GetChildren'))
            return found
        return {}

    def exercise(self, sample):
        keys = [(self.CHECK_BOX, 'Interaction check'), (self.TOGGLE_BUTTON, 'Interaction toggle'),
                (self.SLIDER, '')]

        def lookup():
            controls = self.controls(sample.process.pid)
            return [controls[key] for key in keys] if all(key in controls for key in keys) else None

        check, toggle, slider = poll_until(lookup, 'AT-SPI pilot roles and names unavailable')

        def state(ref, flag):
            return bool(self.accessible(ref, 'GetState')[0] & flag)

        assert all(state(ref, self.FOCUSABLE) for ref in (check, toggle, slider))
        focus = self.call(self.bus, check, 'org.a11y.atspi.Component', 'GrabFocus')
        assert focus == (True,), focus
        poll_until(lambda: state(check, self.FOCUSED), 'AT-SPI checkbox focus was not published')
        for ref, kind, flag in [(check, 'check', self.CHECKED), (toggle, 'toggle', self.PRESSED)]:
            checked = state(ref, flag)
            assert self.call(self.bus, ref, 'org.a11y.atspi.Action', 'DoAction', '(i)', (0,)) == (True,)
            sample.wait(kind, not checked)
            poll_until(lambda: state(ref, flag) != checked, f'{kind} AT-SPI state did not update')
        assert self.get(slider, self.VALUE, 'MinimumValue') == 0
        assert self.get(slider, self.VALUE, 'MaximumValue') == 1
        assert math.isclose(self.get(slider, self.VALUE, 'MinimumIncrement'), 0.01)
        assert self.get(slider, self.VALUE, 'CurrentValue') == 0.5
        self.call(self.bus, slider, self.PROPERTIES, 'Set', '(ssv)',
                  (self.VALUE, 'CurrentValue', self.GLib.Variant('d', 0.75)))
        sample.wait('slider', 0.75)
        poll_until(lambda: self.get(slider, self.VALUE, 'CurrentValue') == 0.75,
                  'AT-SPI slider current value did not update')
        assert not any(event['kind'] == 'reorder-button' for event in sample.events), (
            'An AT-SPI action activated the unrelated reorder button')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--artifacts', type=Path, required=True)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument('--input-only', action='store_true', help='Run keyboard, clipboard and IME gates')
    modes.add_argument('--visual-only', action='store_true', help='Run theme, scale and AT-SPI probes without keyboard/IME injection')
    modes.add_argument('--accessibility-only', action='store_true', help='Run the live AT-SPI probe')
    modes.add_argument('--scale-focus-only', action='store_true', help='Verify TextBox focus across output rescaling')
    parser.add_argument('--output', help='Output connector to test at 125%%; defaults to the sole enabled output')
    args = parser.parse_args()
    input_checks = not (args.visual_only or args.accessibility_only or args.scale_focus_only)
    visual_checks = not (args.input_only or args.accessibility_only or args.scale_focus_only)
    accessibility_check = not (args.input_only or args.scale_focus_only)
    scale_check = visual_checks or args.scale_focus_only
    requested = []
    if input_checks:
        requested.extend(['keyboard_focus', 'pilot_keyboard', 'clipboard', 'ime'])
    if visual_checks:
        requested.append('theme')
    if scale_check:
        requested.append('scale')
        if not args.visual_only:
            requested.append('scale_focus')
    if accessibility_check:
        requested.append('accessibility')
    args.artifacts.mkdir(parents=True, exist_ok=False)
    results = {}
    def record(name, status, detail):
        results[name] = dict(status=status, detail=detail)
        print(f'{name}: {status}: {detail}', flush=True)
    desktop = sample = None
    restore = []
    try:
        fcitx, bus = dbus_helpers()
        if accessibility_check:
            accessibility = AccessiblePilot(bus, restore)
        desktop = Desktop()
        sample = Sample(args.artifacts)
        time.sleep(0.5)
        desktop.activate(TITLE)
        if input_checks:
            # Header controls precede the two inputs on the reference COSMIC build.
            for _ in range(4): desktop.key(15)
            desktop.key(30, 4)  # Ctrl+A
            desktop.key(30)
            sample.wait('first', 'a')
            desktop.key(15); desktop.key(48)
            sample.wait('second', 'COSMICb')
            desktop.key(15, 1); desktop.key(107); desktop.key(105); desktop.key(48)
            sample.wait('first', 'ba')
            sample.command('swap')
            desktop.key(46)
            sample.wait('first', 'bca')
            record('keyboard_focus', 'pass', 'Tab, Shift+Tab, Ctrl+A, End/Left, insertion and stable focus after managed reorder reached the expected field/value')

            # After the reorder the first field precedes the button and pilot controls.
            desktop.key(15); desktop.key(15); desktop.key(57)
            sample.wait('check', True)
            desktop.key(15); desktop.key(28)
            sample.wait('toggle', True)
            desktop.key(15); desktop.key(106)
            assert math.isclose(sample.wait('slider'), 0.51, abs_tol=1e-6)
            desktop.key(105)
            sample.wait('slider', 0.5)
            for _ in range(4):
                desktop.key(15, 1)
            record('pilot_keyboard', 'pass', 'Tab reached CheckBox, Toggler and Slider; Space, Enter and arrows delivered managed edits')

            # Save text clipboard privately, never place its contents in artifacts.
            selection = subprocess.run(['wl-paste', '--list-types'], capture_output=True, timeout=5)
            if selection.returncode and b'Nothing is copied' not in selection.stderr:
                raise RuntimeError(f'Cannot inspect clipboard: {selection.stderr.decode()}')
            types = selection.stdout.decode().splitlines()
            if types and not any(t.startswith('text/plain') for t in types):
                record('clipboard', 'blocked', 'Non-text clipboard present; refusing to overwrite it')
            else:
                previous = run('wl-paste', '--no-newline').stdout if types else None
                restore.append(lambda: run('wl-copy', input=previous) if previous is not None else run('wl-copy', '--clear'))
                run('wl-copy', input='ação 日本'.encode())
                desktop.key(30, 4); desktop.key(47, 4)
                sample.wait('first', 'ação 日本')
                desktop.key(30, 4); desktop.key(46, 4)
                copied = run('wl-paste', '--no-newline').stdout.decode()
                assert copied == 'ação 日本', 'Copy differs from selected field'
                desktop.key(45, 4); sample.wait('first', '')
                assert run('wl-paste', '--no-newline').stdout.decode() == 'ação 日本'
                desktop.key(47, 4); sample.wait('first', 'ação 日本')
                record('clipboard', 'pass', 'External wl-copy → native Ctrl+V → managed UTF-8 edit; Ctrl+C and Ctrl+X read back by wl-paste; paste after cut')

            desktop.key(30, 4)
            group = fcitx('CurrentInputMethodGroup')[0]
            im = fcitx('CurrentInputMethod')[0]
            temporary = f'CosmicNetSmoke-{os.getpid()}'
            fcitx('AddInputMethodGroup', '(s)', (temporary,))
            restore.append(lambda: fcitx('RemoveInputMethodGroup', '(s)', (temporary,)))
            def restore_ime():
                fcitx('SwitchInputMethodGroup', '(s)', (group,))
                fcitx('SetCurrentIM', '(s)', (im,))
            restore.append(restore_ime)
            fcitx('SetInputMethodGroupInfo', '(ssa(ss))', (temporary, 'us', [('keyboard-us', ''), ('pinyin', '')]))
            fcitx('SwitchInputMethodGroup', '(s)', (temporary,))
            fcitx('SetCurrentIM', '(s)', ('pinyin',))
            time.sleep(0.3)
            before = len(sample.events)
            for code in [49, 23, 35, 30, 24]: desktop.key(code)  # nihao
            time.sleep(0.3)
            assert not any(e['kind'] == 'first' for e in sample.events[before:]), 'Preedit leaked as a committed managed edit'
            sample.command('patch')
            desktop.key(57)
            sample.wait('first', '你好')
            trace = (args.artifacts / 'wayland.log').read_text()
            assert re.search(r'zwp_text_input_v3.*preedit_string\(', trace), 'Missing compositor preedit'
            assert re.search(r'zwp_text_input_v3.*commit_string\(', trace), 'Missing compositor commit'
            record('ime', 'pass', 'Fcitx5 Pinyin nihao preedit emitted no managed edit; Space committed 你好 over selection after unrelated managed patch; text-input-v3 preedit/commit recorded')
            restore_ime()

        if scale_check:
            def capture(name):
                width, height, rgb = desktop.capture(TITLE)
                def chunk(kind, data):
                    return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
                scanlines = b''.join(b'\0' + rgb[y * width * 3:(y + 1) * width * 3] for y in range(height))
                png = (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0))
                       + chunk(b'IDAT', zlib.compress(scanlines)) + chunk(b'IEND', b''))
                (args.artifacts / f'{name}.png').write_bytes(png)
                # Dominant color is robust against cursor blinking, focus rings and glyphs.
                color, count = collections.Counter(zip(rgb[0::3], rgb[1::3], rgb[2::3])).most_common(1)[0]
                return dict(width=width, height=height, background=list(color), pixels=count, sha256=hashlib.sha256(rgb).hexdigest())

            if visual_checks:
                config = Path(os.environ.get('XDG_CONFIG_HOME', str(Path.home() / '.config'))) / 'cosmic/com.system76.CosmicTheme.Mode/v1/is_dark'
                old_mode = config.read_bytes() if config.exists() else None
                config.parent.mkdir(parents=True, exist_ok=True)
                def restore_theme():
                    if old_mode is None: config.unlink(missing_ok=True)
                    else: config.write_bytes(old_mode)
                restore.append(restore_theme)
                config.write_text('false'); time.sleep(1)
                light = capture('light-100')
                config.write_text('true')
                def dark_capture():
                    dark = capture('dark-100')
                    return dark if sum(light['background']) > sum(dark['background']) + 100 else None
                dark = poll_until(dark_capture, 'Window did not switch from light to dark')
                record('theme', 'pass', dict(light=light, dark=dark))
                restore_theme()

            output_text = re.sub(r'\x1b\[[0-9;]*m', '', run('cosmic-randr', 'list').stdout.decode())
            enabled = re.findall(r'(?m)^(\S+) \(enabled\)', output_text)
            output = args.output or (enabled[0] if len(enabled) == 1 else None)
            assert output in enabled, 'Specify --output for a session with multiple enabled outputs'
            section = re.split(r'(?m)^\S+ \((?:enabled|disabled)\)', output_text.split(output + ' (enabled)', 1)[1])[0]
            mode = re.search(r'(\d+)x(\d+)\s+@\s+([\d.]+) Hz \(current\)', section)
            scale = re.search(r'Scale:\s+([\d.]+)%', section)
            assert mode and scale, 'Cannot save original display configuration'
            width, height, refresh = mode.groups()
            original_scale = str(float(scale[1]) / 100)
            def set_scale(value):
                run('cosmic-randr', 'mode', output, width, height, '--refresh', refresh, '--scale', str(value))
                time.sleep(1)
            restore.append(lambda: set_scale(original_scale))
            def type_in_first(text, code):
                desktop.roundtrip()
                reactivated = 2 not in desktop.toplevels[desktop.target].get('states', ())
                if reactivated:
                    desktop.activate(TITLE)
                desktop.key(30, 4)
                desktop.key(code)
                sample.wait('first', text)
                return reactivated

            if args.scale_focus_only:
                for _ in range(4):
                    desktop.key(15)
            set_scale(1)
            before_scale = None if args.visual_only else type_in_first('x', 45)
            normal = capture('scale-100')
            set_scale(1.25)
            fractional = capture('scale-125')
            # COSMIC toplevel capture normalizes to logical size. Verify the physical
            # buffers submitted by our native process rather than the capture size.
            trace = (args.artifacts / 'wayland.log').read_text()
            assert re.search(r'wp_fractional_scale_v1.*preferred_scale\(150\)', trace)
            physical = [math.ceil(normal['width'] * 1.25), math.ceil(normal['height'] * 1.25)]
            assert re.search(rf'create_buffer\(new id wl_buffer#\d+, 0, {physical[0]}, {physical[1]}, {physical[0] * 4},', trace)
            assert (normal['width'], normal['height']) == (fractional['width'], fractional['height'])
            record('scale', 'pass', dict(normal=normal, fractional=fractional,
                                        physical_buffers=[[normal['width'], normal['height']], physical]))
            if not args.visual_only:
                after_scale = type_in_first('y', 21)
                record('scale_focus', 'pass', dict(field='first', before='x', after='y',
                                                  reactivated_at_100=before_scale,
                                                  reactivated_at_125=after_scale))
            set_scale(original_scale)

        if accessibility_check:
            desktop.activate(TITLE)
            accessibility.exercise(sample)
            record('accessibility', 'pass', 'Live AT-SPI roles, names, focus, toggle state/actions and slider value write verified through managed callbacks')
    except Exception as error:
        record('execution', 'fail', f'{type(error).__name__}: {error}')
    finally:
        for action in reversed(restore):
            try: action()
            except Exception as error: record('restore', 'fail', str(error))
        if desktop:
            try: desktop.close()
            except Exception as error: record('restore', 'fail', str(error))
        if sample:
            try: sample.close(args.artifacts)
            except Exception as error: record('shutdown', 'fail', str(error))
        for name in ['keyboard_focus', 'pilot_keyboard', 'clipboard', 'ime', 'theme', 'scale', 'scale_focus', 'accessibility']:
            if name in requested:
                results.setdefault(name, dict(status='not_run', detail='Earlier step failed'))
            else:
                results.setdefault(name, dict(status='skipped', detail='Outside selected probe'))
        (args.artifacts / 'results.json').write_text(json.dumps(results, ensure_ascii=False, indent=2) + '\n')
    errors = any(results.get(name, {}).get('status') == 'fail' for name in ['execution', 'restore', 'shutdown'])
    return 0 if not errors and all(results[name]['status'] == 'pass' for name in requested) else 1


if __name__ == '__main__':
    raise SystemExit(main())
