#!/usr/bin/env python3
"""Small stdlib-only Wayland test client; never injects before target activation.

Uses registry v1, seat v1, COSMIC toplevel info/management v1 and virtual
keyboard v1. These are compositor integration tests, not a headless substitute.
"""
import array
import ctypes
import os
import mmap
import select
import socket
import struct
import time


def uints(*values):
    return struct.pack('<' + 'I' * len(values), *values)


def string(value):
    data = value.encode() + b'\0'
    return uints(len(data)) + data + b'\0' * (-len(data) % 4)


def read_string(data):
    length, = struct.unpack_from('<I', data)
    return data[4:4 + length - 1].decode()


class Desktop:
    def __init__(self):
        self.socket = socket.socket(socket.AF_UNIX)
        display = os.environ.get('WAYLAND_DISPLAY', 'wayland-0')
        path = display if display.startswith('/') else os.path.join(os.environ['XDG_RUNTIME_DIR'], display)
        self.socket.connect(path)
        self.next_id = 2
        self.pending = b''
        self.handlers = {}
        self.globals = {}
        self.toplevels = {}
        self.registry = self.new_id(self.registry_event)
        self.send(1, 1, uints(self.registry))
        self.roundtrip()
        self.seat = self.bind('wl_seat')
        self.info = self.bind('zcosmic_toplevel_info_v1', self.info_event)
        self.manager = self.bind('zcosmic_toplevel_manager_v1')
        self.vk_manager = self.bind('zwp_virtual_keyboard_manager_v1')
        self.keyboard = self.new_id()
        self.send(self.vk_manager, 0, uints(self.seat, self.keyboard))
        self.set_keymap()
        self.roundtrip()

    def new_id(self, handler=None):
        result = self.next_id
        self.next_id += 1
        if handler:
            self.handlers[result] = handler
        return result

    def send(self, obj, opcode, data=b'', fd=None):
        payload = uints(obj, ((8 + len(data)) << 16) | opcode) + data
        if fd is None:
            self.socket.sendall(payload)
        else:
            sent = self.socket.sendmsg([payload], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array('i', [fd]))])
            if sent != len(payload):
                raise RuntimeError('Short Wayland sendmsg')

    def pump(self, timeout=0.1):
        if not select.select([self.socket], [], [], timeout)[0]:
            return
        # Seat keymaps may carry FDs; always close descriptors received by this observer.
        data, anc, _, _ = self.socket.recvmsg(65536, socket.CMSG_SPACE(64))
        for level, kind, payload in anc:
            if level == socket.SOL_SOCKET and kind == socket.SCM_RIGHTS:
                fds = array.array('i'); fds.frombytes(payload[:len(payload) // fds.itemsize * fds.itemsize])
                for fd in fds:
                    os.close(fd)
        if not data:
            raise RuntimeError('Wayland disconnected')
        self.pending += data
        while len(self.pending) >= 8:
            obj, word = struct.unpack_from('<II', self.pending)
            size, opcode = word >> 16, word & 65535
            if size < 8:
                raise RuntimeError('Invalid Wayland event size')
            if len(self.pending) < size:
                break
            body, self.pending = self.pending[8:size], self.pending[size:]
            if obj == 1 and opcode == 0:
                raise RuntimeError(f'Wayland protocol error: {body!r}')
            if obj in self.handlers:
                self.handlers[obj](opcode, body)

    def roundtrip(self):
        done = []
        callback = self.new_id(lambda op, body: done.append(True))
        self.send(1, 0, uints(callback))
        deadline = time.monotonic() + 5
        while not done:
            if time.monotonic() > deadline:
                raise TimeoutError('Wayland sync')
            self.pump()
        self.handlers.pop(callback)

    def registry_event(self, opcode, body):
        if opcode == 0:
            name, length = struct.unpack_from('<II', body)
            interface = body[8:8 + length - 1].decode()
            version, = struct.unpack_from('<I', body, 8 + (length + 3) // 4 * 4)
            self.globals[interface] = (name, version)

    def bind(self, interface, handler=None, version=1):
        name, _ = self.globals[interface]
        obj = self.new_id(handler)
        self.send(self.registry, 0, uints(name) + string(interface) + uints(version, obj))
        return obj

    def info_event(self, opcode, body):
        if opcode == 0:
            handle, = struct.unpack('<I', body)
            self.toplevels[handle] = {}
            self.handlers[handle] = lambda op, data: self.toplevel_event(handle, op, data)

    def toplevel_event(self, handle, opcode, body):
        if opcode == 0:
            self.toplevels.pop(handle, None)
        elif opcode in [2, 3]:
            self.toplevels[handle]['title' if opcode == 2 else 'app_id'] = read_string(body)
        elif opcode == 8:
            length, = struct.unpack_from('<I', body)
            self.toplevels[handle]['states'] = struct.unpack_from('<' + 'I' * (length // 4), body, 4)

    def activate(self, title):
        self.roundtrip()
        matches = [h for h, info in self.toplevels.items() if info.get('title') == title]
        if len(matches) != 1:
            raise RuntimeError(f'Expected one target window titled {title!r}; found {len(matches)}')
        self.target = matches[0]
        self.send(self.manager, 2, uints(self.target, self.seat))
        self.roundtrip()
        deadline = time.monotonic() + 5
        while 2 not in self.toplevels[self.target].get('states', ()):
            if time.monotonic() > deadline:
                raise TimeoutError('Target did not become activated')
            self.pump()

    def set_keymap(self):
        xkb = ctypes.CDLL('libxkbcommon.so.0')
        xkb.xkb_context_new.argtypes = [ctypes.c_int]; xkb.xkb_context_new.restype = ctypes.c_void_p
        xkb.xkb_keymap_new_from_names.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int]
        xkb.xkb_keymap_new_from_names.restype = ctypes.c_void_p
        xkb.xkb_keymap_get_as_string.argtypes = [ctypes.c_void_p, ctypes.c_int]
        xkb.xkb_keymap_get_as_string.restype = ctypes.c_void_p
        xkb.xkb_keymap_unref.argtypes = [ctypes.c_void_p]
        xkb.xkb_context_unref.argtypes = [ctypes.c_void_p]
        context = xkb.xkb_context_new(0)
        keymap = xkb.xkb_keymap_new_from_names(context, None, 0)
        ptr = xkb.xkb_keymap_get_as_string(keymap, 1)
        data = ctypes.string_at(ptr) + b'\0'
        libc = ctypes.CDLL(None); libc.free.argtypes = [ctypes.c_void_p]; libc.free(ptr)
        xkb.xkb_keymap_unref(keymap); xkb.xkb_context_unref(context)
        fd = os.memfd_create('cosmic-net-test-keymap')
        try:
            os.write(fd, data)
            self.send(self.keyboard, 0, uints(1, len(data)), fd)
        finally:
            os.close(fd)

    def key(self, code, modifiers=0):
        self.roundtrip()
        if 2 not in self.toplevels[self.target].get('states', ()):
            raise RuntimeError('Target lost activation; refusing to type')
        self.send(self.keyboard, 2, uints(modifiers, 0, 0, 0))
        self.roundtrip()
        time.sleep(0.04)
        timestamp = int(time.monotonic() * 1000) & 0xffffffff
        self.send(self.keyboard, 1, uints(timestamp, code, 1))
        self.send(self.keyboard, 1, uints(timestamp + 1, code, 0))
        self.roundtrip()
        time.sleep(0.04)
        self.send(self.keyboard, 2, uints(0, 0, 0, 0))
        self.roundtrip()
        time.sleep(0.08)

    def close(self):
        try:
            self.send(self.keyboard, 2, uints(0, 0, 0, 0))
            self.send(self.keyboard, 3)
        finally:
            self.socket.close()

    def capture(self, title):
        """Capture only the named test toplevel, using ext image-copy-capture v1."""
        handles = {}
        def listed(opcode, body):
            if opcode == 0:
                handle, = struct.unpack('<I', body)
                handles[handle] = None
                def event(op, data):
                    if op == 2:
                        handles[handle] = read_string(data)
                self.handlers[handle] = event
        listing = self.bind('ext_foreign_toplevel_list_v1', listed)
        self.roundtrip()
        matches = [h for h, name in handles.items() if name == title]
        if len(matches) != 1:
            raise RuntimeError('Capture target is not unique')
        source_manager = self.bind('ext_foreign_toplevel_image_capture_source_manager_v1')
        manager = self.bind('ext_image_copy_capture_manager_v1')
        shm = self.bind('wl_shm')
        source = self.new_id()
        self.send(source_manager, 0, uints(source, matches[0]))
        constraints = {'formats': []}
        def session_event(op, data):
            if op == 0:
                constraints['size'] = struct.unpack('<II', data)
            elif op == 1:
                constraints['formats'].append(struct.unpack('<I', data)[0])
            elif op == 4:
                constraints['done'] = True
            elif op == 5 and not constraints.get('closing'):
                raise RuntimeError('Capture session stopped')
        session = self.new_id(session_event)
        self.send(manager, 0, uints(session, source, 0))
        deadline = time.monotonic() + 5
        while not constraints.get('done'):
            if time.monotonic() > deadline:
                raise TimeoutError('Capture constraints')
            self.pump()
        width, height = constraints['size']
        fmt = next((f for f in [1, 0] if f in constraints['formats']), None)
        if fmt is None:
            raise RuntimeError('No supported ARGB/XRGB shm capture format')
        size = width * height * 4
        fd = os.memfd_create('cosmic-net-test-capture')
        os.ftruncate(fd, size)
        pixels = mmap.mmap(fd, size)
        pool, buffer, frame = self.new_id(), self.new_id(), self.new_id()
        self.send(shm, 0, uints(pool, size), fd)
        self.send(pool, 0, uints(buffer, 0, width, height, width * 4, fmt))
        status = []
        def frame_event(op, data):
            if op == 3:
                status.append('ready')
            elif op == 4:
                raise RuntimeError(f'Capture failed: {struct.unpack("<I", data)[0]}')
        self.handlers[frame] = frame_event
        try:
            self.send(session, 0, uints(frame))
            self.send(frame, 1, uints(buffer))
            self.send(frame, 2, uints(0, 0, width, height))
            self.send(frame, 3)
            deadline = time.monotonic() + 5
            while not status:
                if time.monotonic() > deadline:
                    raise TimeoutError('Capture frame')
                self.pump()
            data = bytes(pixels)
        finally:
            constraints['closing'] = True
            pixels.close(); os.close(fd)
            self.send(frame, 0)
            self.send(buffer, 0)
            self.send(pool, 1)
            self.send(session, 1)
            self.send(source, 0)
            self.send(source_manager, 1)
            self.send(manager, 2)
            self.send(listing, 0)
            for handle in handles:
                self.send(handle, 0)
            self.send(listing, 1)
            self.roundtrip()
        rgb = bytearray(width * height * 3)
        rgb[0::3], rgb[1::3], rgb[2::3] = data[2::4], data[1::4], data[0::4]
        return width, height, bytes(rgb)
