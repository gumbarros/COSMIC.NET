"""Capture a Gallery page through COSMIC's toplevel capture protocol."""
import argparse
from pathlib import Path
import struct
import subprocess
import sys
import time
import zlib

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools'))
from wayland_interactions import Desktop


def chunk(kind, data):
    return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument('--page', default='Overview')
    modes.add_argument('--autosize', action='store_true')
    args = parser.parse_args()

    title = 'Cosmic.Net Autosize Preview' if args.autosize else 'Cosmic.Net Gallery'
    options = ['--autosize'] if args.autosize else ['--page', args.page]
    project = Path(__file__).resolve().parent
    assembly = project / 'bin' / 'Debug' / 'net11.0' / 'Gallery.dll'
    with subprocess.Popen(['dotnet', str(assembly), *options]) as app:
        desktop = None
        try:
            desktop = Desktop()
            deadline = time.monotonic() + 12
            while not any(info.get('title') == title for info in desktop.toplevels.values()):
                if app.poll() is not None or time.monotonic() >= deadline:
                    raise RuntimeError(f'{title} did not map')
                desktop.pump()
            time.sleep(0.8)
            width, height, pixels = desktop.capture(title)
        finally:
            if desktop is not None:
                desktop.close()
            app.terminate()

    stride = width * 3
    scanlines = b''.join(b'\0' + pixels[i:i + stride] for i in range(0, len(pixels), stride))
    header = struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)
    png = (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header)
           + chunk(b'IDAT', zlib.compress(scanlines, 9)) + chunk(b'IEND', b''))
    args.output.write_bytes(png)
    print(f'{title} · {width} × {height}')


if __name__ == '__main__':
    main()
