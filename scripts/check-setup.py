"""Check native x64 GUI headers and the exact PE resources installed by Vale."""
from pathlib import Path
from struct import unpack_from


def gui_header(data):
    assert data[:2] == b"MZ"
    pe = unpack_from("<I", data, 60)[0]
    assert data[pe:pe+6] == b"PE\0\0\x64\x86", "Expected x64 machine"
    optional = pe + 24
    assert unpack_from("<H", data, optional)[0] == 0x20B
    assert unpack_from("<H", data, optional+68)[0] == 2, "Expected GUI subsystem"
    return pe


def resources(data):
    pe = gui_header(data)
    sections = unpack_from("<H", data, pe+6)[0]
    table = pe+24+unpack_from("<H", data, pe+20)[0]

    def offset(rva):
        for i in range(sections):
            start, length, raw = unpack_from("<III", data, table+i*40+12)
            if start <= rva < start+length:
                return raw+rva-start
        raise ValueError("Invalid PE resource address")

    base = offset(unpack_from("<I", data, pe+24+112+16)[0])

    def entries(relative):
        directory = base + (relative & 0x7FFFFFFF)
        count = sum(unpack_from("<HH", data, directory+12))
        return dict(unpack_from("<II", data, directory+16+i*8) for i in range(count))

    def blob(directory):
        entry, = entries(directory).values()
        rva, length = unpack_from("<II", data, base+entry)
        start = offset(rva)
        assert length and start+length <= len(data)
        return data[start:start+length]

    tree = entries(0)
    assert b'asInvoker' in blob(entries(tree[24])[1])
    assert blob(entries(tree[2])[102]), "Missing installer artwork"
    return {key: blob(child) for key, child in entries(tree[10]).items()}


dist = Path(__file__).resolve().parents[1] / "dist"
payload = dist / "Vale"
items = resources((dist / "Vale-Setup-x64.exe").read_bytes())
expected = [payload / name for name in ("Vale.exe", "NOTICE.md", "README.md")]
if (payload / "WebView2Loader.dll").exists():
    expected.append(payload / "WebView2Loader.dll")
expected.extend(sorted((payload / "licenses").glob("*.txt")))
gui_header(expected[0].read_bytes())
for index, path in enumerate(expected, 200):
    assert items.pop(index) == path.read_bytes(), path
gui_header(items.pop(200+len(expected)))
assert not items, "Unexpected installer resources"
print(f"Verified x64 setup, artwork, {len(expected)} payload files and x64 uninstaller")
