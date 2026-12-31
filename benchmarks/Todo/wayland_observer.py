"""Read-only ext-foreign-toplevel-list v1 observer using the standard Wayland wire format.

Connects only to the user's local compositor, binds registry/list v1, and never
activates windows or creates input devices. No Wayland request here carries FDs.
"""
import os
import select
import socket
import struct
import time


def uints(*values):
    return struct.pack('<' + 'I' * len(values), *values)


def wire_string(value):
    encoded = value.encode('utf-8') + b'\0'
    return uints(len(encoded)) + encoded + b'\0' * (-len(encoded) % 4)


def read_string(body, offset=0):
    length, = struct.unpack_from('<I', body, offset)
    if length < 1 or offset + 4 + length > len(body) or body[offset + 3 + length] != 0:
        raise ValueError('Invalid Wayland string')
    return body[offset + 4:offset + 3 + length].decode('utf-8')


class ToplevelObserver:
    def __init__(self, title):
        self.title = title
        self.mapped_at = None
        self.pending = b''
        self.next_id = 2
        self.globals = {}
        self.handlers = {1: self.display_event}
        self.socket = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        display = os.environ.get('WAYLAND_DISPLAY', 'wayland-0')
        self.socket.connect(display if os.path.isabs(display) else os.path.join(os.environ['XDG_RUNTIME_DIR'], display))
        self.registry = self.new_id(self.registry_event)
        self.send(1, 1, uints(self.registry))  # wl_display.get_registry
        self.roundtrip()
        if 'ext_foreign_toplevel_list_v1' not in self.globals:
            self.close()
            raise RuntimeError('Compositor does not expose ext_foreign_toplevel_list_v1')
        listing = self.new_id(self.list_event)
        self.send(self.registry, 0, uints(self.globals['ext_foreign_toplevel_list_v1'])
                  + wire_string('ext_foreign_toplevel_list_v1') + uints(1, listing))
        self.roundtrip()
        if self.mapped_at is not None:
            self.close()
            raise RuntimeError(f'Close the existing benchmark window first: {title}')

    def new_id(self, handler):
        result = self.next_id; self.next_id += 1
        self.handlers[result] = handler
        return result

    def send(self, obj, opcode, body=b''):
        self.socket.sendall(uints(obj, ((len(body) + 8) << 16) | opcode) + body)

    def pump(self):
        data = self.socket.recv(65536)
        if not data: raise RuntimeError('Compositor disconnected')
        self.pending += data
        while len(self.pending) >= 8:
            obj, word = struct.unpack_from('<II', self.pending)
            size, opcode = word >> 16, word & 65535
            if size < 8 or size % 4: raise ValueError('Invalid Wayland frame')
            if len(self.pending) < size: break
            body, self.pending = self.pending[8:size], self.pending[size:]
            if obj in self.handlers: self.handlers[obj](opcode, body)

    def roundtrip(self):
        done = []
        callback = self.new_id(lambda opcode, body: done.append(True))
        self.send(1, 0, uints(callback))  # wl_display.sync
        deadline = time.perf_counter() + 10
        while not done:
            remaining = deadline - time.perf_counter()
            if remaining <= 0 or not select.select([self.socket], [], [], remaining)[0]:
                raise TimeoutError('Wayland roundtrip timed out')
            self.pump()
        self.handlers.pop(callback, None)

    def display_event(self, opcode, body):
        if opcode == 0: raise RuntimeError('Wayland protocol error from compositor')

    def registry_event(self, opcode, body):
        if opcode == 0:
            name, = struct.unpack_from('<I', body)
            self.globals[read_string(body, 4)] = name

    def list_event(self, opcode, body):
        if opcode == 0:
            handle, = struct.unpack_from('<I', body)
            matches = []
            def event(op, payload):
                if op == 2: matches[:] = [read_string(payload) == self.title]
                if op == 1 and matches == [True] and self.mapped_at is None:
                    self.mapped_at = time.perf_counter()
                if op == 0: self.handlers.pop(handle, None)
            self.handlers[handle] = event

    def close(self):
        self.socket.close()
