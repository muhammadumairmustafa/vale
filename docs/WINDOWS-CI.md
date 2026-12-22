# Windows validation and performance

The workflow in `.github/workflows/windows.yml` builds a release with the MSVC toolchain on a GitHub-hosted Windows Server 2025 x64 runner. A push, pull request or manual dispatch starts it. No user credentials or secrets are needed by the tests. Read access to repository contents is sufficient for the job. Publishing the workflow itself requires repository and workflow write permission.

## Where to find the evidence

Open **Actions → Vale Windows tests and benchmarks → a run**. The job summary contains the measured medians. The **Vale-Windows-report** artifact contains `benchmark.md`, `launches.csv`, `machine.json` and UI screenshots. Each launch is flushed to disk separately so failed runs can still provide partial evidence. Use the commit and executable SHA-256 to match results to a build. **Vale-Windows-x64** is uploaded only when every step succeeds. The Windows-built MSVC executable uses a static loader. The separate Linux cross-build uses the GNU target and an external loader DLL.

## What runs

- Rust tests and linting, followed by release packaging and inspection of the x64 PE resources and byte-for-byte payload verification.
- Benchmarks on the packaged executable without browser debugging, a test renderer, or real external websites. The native WebView2 tests run before the paired executable measurements. Separate test steps run after a benchmark failure to aid diagnosis.
- A native WebView2 test that installs a local MV3 content script, toggles it, checks its page effect, removes it and checks its absence. A second hostname on the loopback server records actual script requests. The test checks seven navigations, including global blocking off, a site exception, removal of the exception and removal of the custom domain rule. A cookie test verifies domain-specific deletion. The built-in domain list is covered by Rust policy tests. This does not measure live ad coverage.
- Native portable and installed launches using temporary profiles. Setup cancellation, first-run cancellation, local JavaScript page titles and private history are checked through the Windows host. On a disposable runner, a native driver opens setup, cancels it, then opens it again and installs with launch unchecked. The harness checks locked-file failures, silent upgrade, uninstall and preservation of unrelated files. A second install selects the desktop shortcut, leaves automatic launch on and waits for the welcome window from the installed executable. Removal must clean up both shortcuts.
- Local UI tests using the Rust state bridge, onboarding checks and the sample extension's DOM checks. These do not replace native WebView2 tests.

## Benchmark protocol

The benchmark launches the **real application** 16 times. It uses the new tab and a local HTML page, each with three fresh profiles and five restarts of the last profile. A fresh profile only has the welcome flag set. It excludes first-run setup. The runner's OS page cache remains in use. These samples cannot establish startup after an OS reboot.

Timing starts just before process creation. The toolbar measurement waits until a visible Vale window signals that the trusted shell has rendered its first state, waited two animation frames and sent a message to the host. It measures readiness at that signal, without claiming the exact time a monitor displayed pixels. The separate local page result requires its JavaScript title following two animation frames. Window polling requests a 5 ms interval. Windows scheduling can increase that interval.

For each launch, the harness waits three seconds after readiness, then samples five times 250 ms apart. Reported memory is the median of those samples. Vale's host working set and the working sets of its WebView2 descendants are shown separately. The total can count shared pages more than once. Private commit is also shown separately and can include nonresident pages. The harness rejects missing WebView2 processes and waits for the preceding instance's processes to exit. No tab-heavy workloads or live websites are used in this startup benchmark.

The runner is a shared server VM. Run the same protocol on representative Windows 10 or 11 hardware before drawing conclusions about laptop battery life, dedicated GPU use or end-user launch latency. Use Python 3.12 with psutil installed.

```powershell
python -m pip install psutil==7.0.0
python scripts/benchmark.py dist/Vale/Vale.exe --out reports
```

`tests/test_benchmark.py` uses synthetic process records only to verify aggregation, missing-worker handling and grouping. Its fixture values must never be used as browser performance results.

## Comparing 0.3 with 0.2.3

The workflow builds commit ad111a90896ff0720f1d8dfbfac14a048971414e from the same repository with the same Rust toolchain. Each of the 16 measurements alternates which executable runs first. Both versions use their own profile roots and the same server, without sharing caches on disk between profiles. See `baseline.csv`, `launches.csv` and `machine.json` for the samples and hashes. A second checkout is unnecessary for a single-version local measurement.

The separate Windows-only `native_typed_navigation` test uses a real WebView2 with a loopback page. It times command submission until a title change after two animation frames, including controller creation for the unprepared case. It first runs one untimed-for-comparison warmup, then five trials per condition. Preparation happens before the timer, as it would during typing. This test compares two paths in the same debug test binary. It does not measure external networks, real sites or completion of remote searches. Timings are in the native test log.
