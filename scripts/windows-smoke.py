"""End-to-end smoke check using a real WebView2 and an isolated profile on Windows."""
import ctypes
from ctypes import wintypes
import http.server
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

assert sys.platform == "win32"
user = ctypes.WinDLL("user32", use_last_error=True)
user.IsWindowVisible.argtypes = (wintypes.HWND,)
user.GetWindowTextW.argtypes = (wintypes.HWND, wintypes.LPWSTR, ctypes.c_int)
user.GetWindowThreadProcessId.argtypes = (wintypes.HWND, ctypes.POINTER(wintypes.DWORD))
user.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)
enum_callback = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
class Fixture(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.end_headers()
        self.wfile.write(b"<title>Loading</title><script>document.title='Vale fixture loaded'</script>")

def check(exe, root, url=None, private=False, expected="Vale fixture loaded"):
    args = [exe] + ([url] if url else []) + (["--private"] if private else [])
    start = time.perf_counter()
    child = subprocess.Popen(args, env=dict(os.environ, LOCALAPPDATA=root))
    found = []
    @enum_callback
    def check_title(hwnd, _):
        proc = wintypes.DWORD()
        user.GetWindowThreadProcessId(hwnd, ctypes.byref(proc))
        if proc.value == child.pid:
            title = ctypes.create_unicode_buffer(1024)
            user.GetWindowTextW(hwnd, title, len(title))
            if title.value.startswith(expected) and user.IsWindowVisible(hwnd):
                found.append(hwnd)
        return True
    try:
        while not found and time.perf_counter() - start < 45 and child.poll() is None:
            user.EnumWindows(check_title, 0)
            time.sleep(.05)
        assert found, f"Timed out waiting for {expected}"
        print("Launch to",expected, round(time.perf_counter()-start,3), "seconds")
        time.sleep(1)
        user.PostMessageW(found[0], 0x0010, 0, 0)
        assert child.wait(timeout=12) == 0
    finally:
        if child.poll() is None:
            child.terminate()
            child.wait(timeout=10)

with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as root:
    tmp = Path(root,"frontend")
    tmp.mkdir()
    exe = Path(sys.argv[1]).resolve()
    for asset in [exe, exe.with_name("WebView2Loader.dll")]:
        if asset.is_file():
            shutil.copy2(asset, tmp)
    # Both titles are set by the Windows host only after the local UI sends
    # its ready message. Closing either screen must leave the profile untouched.
    check(tmp/exe.name,root,"--setup",expected="Install Vale")
    check(exe,root,expected="Welcome to Vale")
    assert not Path(root,"Vale","profile.json").exists()
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Fixture) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            url = f"http://127.0.0.1:{server.server_port}/"
            check(sys.argv[1],root,url,False)
            profile = Path(root,"Vale","profile.json")
            assert url in profile.read_text("utf-8")
            check(sys.argv[1],root,url+"private-only",True)
            assert "private-only" not in profile.read_text("utf-8")
        finally:
            server.shutdown()
