"""Verify the solid NSIS LZMA payload before publishing. No Windows execution."""
from pathlib import Path
import lzma
import struct
import zlib

root = Path(__file__).resolve().parents[1] / "dist"
installer = (root / "Vale-Setup-x64.exe").read_bytes()
offset = installer.index(b"\xef\xbe\xad\xdeNullsoftInst") - 4
assert zlib.crc32(installer[512:-4]) == struct.unpack("<I", installer[-4:])[0]
assert struct.unpack_from("<I", installer, offset+24)[0] == len(installer)-offset
encoded=installer[offset+28:-4]
lc=encoded[0]%9
lp=encoded[0]//9%5
pb=encoded[0]//45
decoded=lzma.decompress(encoded[5:],format=lzma.FORMAT_RAW,filters=[{
    "id":lzma.FILTER_LZMA1, "dict_size":int.from_bytes(encoded[1:5],"little"),
    "lc":lc, "lp":lp, "pb":pb}])
count=0
for entry in (root/"Vale").rglob("*"):
    if entry.is_file():
        assert entry.read_bytes() in decoded,entry
        count+=1
print(f"NSIS checksum and {count} installed files verified")
