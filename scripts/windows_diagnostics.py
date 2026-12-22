"""Surface startup error dialogs from the test process on an unattended runner."""
import ctypes as ct
from ctypes import wintypes as wt


def startup_error(hwnd):
    api = ct.WinDLL("user32", use_last_error=True)
    api.GetClassNameW.argtypes = (wt.HWND, wt.LPWSTR, ct.c_int)
    name = ct.create_unicode_buffer(128)
    api.GetClassNameW(hwnd, name, len(name))
    if name.value != "#32770":
        return None
    # Read only static text on a dialog owned by the process under test.
    callback = ct.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
    api.EnumChildWindows.argtypes = (wt.HWND, callback, wt.LPARAM)
    api.SendMessageTimeoutW.argtypes = (
        wt.HWND, wt.UINT, wt.WPARAM, wt.LPWSTR, wt.UINT, wt.UINT, ct.POINTER(ct.c_size_t))
    details = []

    @callback
    def collect(control, _):
        api.GetClassNameW(control, name, len(name))
        if name.value.lower() == "static":
            buf = ct.create_unicode_buffer(1024)
            length = ct.c_size_t()
            if api.SendMessageTimeoutW(control, 13, len(buf), buf, 2, 500, ct.byref(length)) and length.value:
                details.append(" ".join(buf.value.split()))
        return True

    api.EnumChildWindows(hwnd, collect, 0)
    return " ".join(details) or "Vale displayed an unexpected dialog"
