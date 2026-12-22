"""Measure a real Vale release and its WebView2 descendants on Windows.

Usage: python scripts/benchmark.py dist/Vale/Vale.exe --out reports
Only the temporary profiles below are used. No remote websites are required.
"""
import argparse
import csv
import ctypes
from ctypes import wintypes as wt
import hashlib
import http.server
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import sys
import tempfile
import threading
import time

import psutil
from windows_diagnostics import startup_error


class Fixture(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"""<!doctype html><title>Preparing</title><main>Local test document</main>
        <script>requestAnimationFrame(()=>requestAnimationFrame(()=>{
          document.title='Vale local ready'
        }))</script>"""
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


class Windows:
    def __init__(self):
        self.api = api = ctypes.WinDLL("user32", use_last_error=True)
        self.callback = ctypes.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
        api.EnumWindows.argtypes = (self.callback, wt.LPARAM)
        api.IsWindowVisible.argtypes = (wt.HWND,)
        api.GetWindowThreadProcessId.argtypes = (wt.HWND, ctypes.POINTER(wt.DWORD))
        api.GetPropW.argtypes = (wt.HWND, wt.LPCWSTR)
        api.GetPropW.restype = wt.HANDLE
        api.GetWindowTextW.argtypes = (wt.HWND, wt.LPWSTR, ctypes.c_int)
        api.PostMessageW.argtypes = (wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM)

    def ready(self, child, start, site):
        hwnd = None
        toolbar_ms = None
        page_ms = None
        errors = []

        @self.callback
        def observe(window, _):
            nonlocal hwnd, toolbar_ms, page_ms
            pid = wt.DWORD()
            self.api.GetWindowThreadProcessId(window, ctypes.byref(pid))
            if pid.value != child.pid or not self.api.IsWindowVisible(window):
                return True
            if not self.api.GetPropW(window, "Vale.ToolbarReady"):
                error = startup_error(window)
                if error:
                    errors.append(error)
                    return False
                return True
            hwnd = window
            elapsed = round((time.perf_counter() - start) * 1000, 2)
            if toolbar_ms is None:
                toolbar_ms = elapsed
            if site:
                title = ctypes.create_unicode_buffer(128)
                self.api.GetWindowTextW(window, title, len(title))
                if title.value.startswith("Vale local ready"):
                    page_ms = elapsed
            return False

        while time.perf_counter() - start < 45 and child.poll() is None:
            self.api.EnumWindows(observe, 0)
            if errors:
                raise RuntimeError(errors[0])
            if hwnd and (not site or page_ms is not None):
                return hwnd, toolbar_ms, page_ms
            time.sleep(.005)
        raise RuntimeError(f"Readiness failed. Exit={child.poll()}, toolbar={toolbar_ms}, page={page_ms}")


def snapshot(host):
    # RSS is working set on Windows. Keep private commit separate from physical RAM.
    host_mem = host.memory_info()
    workers = []
    runtime = None
    ws = private = 0
    for process in host.children(recursive=True):
        try:
            if process.name().lower() != "msedgewebview2.exe":
                continue
            info = process.memory_info()
            if runtime is None:
                runtime = Path(process.exe()).parent.name
            ws += info.rss
            private += info.private
            workers.append(process)
        except psutil.NoSuchProcess:
            continue
    if not workers:
        raise RuntimeError("No WebView2 processes found. Refusing to report a host-only total.")
    return {
        "host_ws_mib": host_mem.rss / 2**20,
        "engine_ws_mib": ws / 2**20,
        "total_ws_mib": (host_mem.rss + ws) / 2**20,
        "private_commit_mib": (host_mem.private + private) / 2**20,
        "webview2_processes": len(workers),
    }, workers, runtime


def trial(win, exe, root, url):
    args = [str(exe)] + ([url] if url else [])
    env = dict(os.environ, LOCALAPPDATA=str(root))
    start = time.perf_counter()
    child = subprocess.Popen(args, env=env)
    try:
        hwnd, toolbar, page = win.ready(child, start, bool(url))
        host = psutil.Process(child.pid)
        time.sleep(3)
        samples = []
        for i in range(5):
            if i:
                time.sleep(.25)
            sample, workers, runtime = snapshot(host)
            samples.append(sample)
        if not win.api.PostMessageW(hwnd, 0x0010, 0, 0) or child.wait(timeout=15) != 0:
            raise RuntimeError("Browser did not shut down cleanly")
        _, alive = psutil.wait_procs(workers, timeout=15)
        if alive:
            raise RuntimeError("WebView2 still running between trials")
        return {
            "toolbar_ms": toolbar, "page_ms": page, "runtime": runtime,
            **{key: round(median(s[key] for s in samples), 2) for key in samples[0]},
        }
    finally:
        if child.poll() is None:
            child.terminate()
            child.wait(timeout=10)


def report(rows, metadata):
    lines = ["## Vale Windows benchmark", "",
             f"{metadata['os']} · WebView2 {rows[0]['runtime']} · {metadata['cpu_count']} logical CPUs",
             "", "Medians across successful launches. RAM is summed working set in MiB.",
             "", "| Workload | Profile | Runs | Toolbar ms | Page ms | Host MiB | WebView2 MiB | Total MiB | Private commit MiB |",
             "|---|---|---:|---:|---:|---:|---:|---:|---:|"]
    for workload, profile in dict.fromkeys((r["workload"], r["profile"]) for r in rows):
        group = [r for r in rows if (r["workload"], r["profile"]) == (workload, profile)]
        cells = [workload, profile, str(len(group))]
        for field in ["toolbar_ms", "page_ms", "host_ws_mib", "engine_ws_mib",
                      "total_ws_mib", "private_commit_mib"]:
            data = [r[field] for r in group if r[field] is not None]
            cells.append(f"{median(data):.2f}" if data else "—")
        lines.append("| " + " | ".join(cells) + " |")
    lines += ["", "Toolbar timing ends after two animation frames and a host acknowledgement. "
              "Page timing includes loopback navigation and JavaScript. Fresh profiles do not clear the OS file cache. "
              "Shared pages can appear in multiple working sets. Private commit is an allocation metric.",
              "", f"Executable SHA-256 `{metadata['sha256']}`", ""]
    return "\n".join(lines)


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("--baseline", type=Path, help="Optional Vale 0.2.3 binary for matched trials")
    parser.add_argument("--out", default=Path("reports"), type=Path)
    args = parser.parse_args()
    if sys.platform != "win32":
        parser.error("Requires Windows and the WebView2 runtime")
    exe = args.exe.resolve(strict=True)
    args.out.mkdir(parents=True, exist_ok=True)
    metadata = {"os": platform.platform(), "cpu_count": os.cpu_count(),
                "cpu": platform.processor(), "ram_bytes": psutil.virtual_memory().total,
                "sha256": hashlib.sha256(exe.read_bytes()).hexdigest(),
                "commit": os.environ.get("GITHUB_SHA"), "image": os.environ.get("ImageVersion")}
    binaries = {"current": exe}
    if args.baseline:
        binaries["baseline"] = args.baseline.resolve(strict=True)
        metadata["baseline_sha256"] = hashlib.sha256(binaries["baseline"].read_bytes()).hexdigest()
    (args.out/"machine.json").write_text(json.dumps(metadata, indent=2), encoding="utf8")
    win = Windows()
    from contextlib import ExitStack
    rows = {key: [] for key in binaries}
    writers = {}
    with ExitStack() as stack:
        tmp = stack.enter_context(tempfile.TemporaryDirectory(ignore_cleanup_errors=True))
        server = stack.enter_context(http.server.ThreadingHTTPServer(("127.0.0.1", 0), Fixture))
        files = {key: stack.enter_context((args.out / filename).open("w", newline="", encoding="utf8"))
                 for key, filename in [("current", "launches.csv"), ("baseline", "baseline.csv")]
                 if key in binaries}
        threading.Thread(target=server.serve_forever, daemon=True).start()
        stack.callback(server.shutdown)
        for workload, url in [("New tab", None), ("Local page", f"http://127.0.0.1:{server.server_port}/")]:
            for i in range(8):
                # Alternate the launch order and never share a profile between versions.
                order = list(binaries)
                if i % 2:
                    order.reverse()
                for key in order:
                    root = Path(tmp, key, workload, str(min(2, i)))
                    if i < 3:
                        (root/"Vale").mkdir(parents=True)
                        (root/"Vale/profile.json").write_text('{"welcomed":true}', encoding="utf8")
                    row = dict(workload=workload, profile="Fresh" if i < 3 else "Reused", run=i+1,
                               **trial(win, binaries[key], root, url))
                    if not rows[key]:
                        writers[key] = csv.DictWriter(files[key], fieldnames=list(row))
                        writers[key].writeheader()
                    writers[key].writerow(row)
                    files[key].flush()
                    print(key, row, flush=True)
                    rows[key].append(row)
    summary = report(rows["current"], metadata)
    if args.baseline:
        baseline = report(rows["baseline"], dict(metadata, sha256=metadata["baseline_sha256"]))
        summary += "\n" + baseline.replace("## Vale Windows benchmark", "## Vale 0.2.3 on the same runner")
    (args.out/"benchmark.md").write_text(summary, encoding="utf8")
    if "GITHUB_STEP_SUMMARY" in os.environ:
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf8") as output:
            output.write(summary)


if __name__ == "__main__":
    run()
