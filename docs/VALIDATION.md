# Validation and remaining work

## Windows Server 2025

[Run 50962392317](https://github.com/muhammadumairmustafa/vale/actions/runs/50962392317) on e52fdf7 exercised the native install window, cancellation, install, locked files, upgrade, installed and portable launches, first-run cancellation, page titles, private history and removal. The cookie test failed on that revision. [Run 51069647559](https://github.com/muhammadumairmustafa/vale/actions/runs/51069647559) on 7c406b3 passed the full workflow after the cookie fix. Independent native tests verified that removing one cookie domain preserved the other, that the MV3 script changed the page title only while enabled, and that the blocker stopped three out of seven requests in the loopback fixture. These are deterministic checks of specific settings, not a live-site blocking rate.

The same run measured 16 launches with WebView2 158.0.4370.61. The median toolbar time for a new tab on a reused profile was 561 ms. Median total working set was 369 MiB, including 25 MiB for the host. The first launch on a fresh profile took 7.26 s. Summing working sets can count shared memory more than once. Use each build's own benchmark artifact to compare builds. See [the protocol](WINDOWS-CI.md).

## Observed in the Linux build environment

- Rust 1.100.1, x86_64 host, reported AMD EPYC 7763 CPU on a shared virtual machine. Cross-compiled for x86_64-pc-windows-gnu.
- Fourteen Rust integration tests cover manifest changes, onboarding, request matching and custom rules, renderer failure handling, address parsing and blocked schemes, tab lifecycle, reordering, restore with 100 site tabs, private history suppression, history bounds, bookmark import and 10,000 mixed model operations.
- The UI integration test runs the **embedded shell** in headless Chromium, with an IPC adapter talking to the Rust model. It checks widths of 720, 900, 1280, 1440 and 1920 logical pixels, local assets, no HTTP(S) requests, preferences, themes, custom shortcuts, markup escaping, open/close/reopen, search URL generation, bookmarking, filtering, tab grouping and collapse, pinning, profiles menu, keyboard suggestion selection, the extension review flow, per-domain cookie controls, tab recovery and ad-blocking options. The test adapter supplies simulated extension operations, cookie lists and the blocked count. It does not navigate the native website surface. The previews are captures of this test.
- PE resource verification checks the installer architecture, application manifest, artwork, payload bytes and embedded x64 uninstaller. The external WebView2 loader matched the corresponding 1.0.3800.47 NuGet file.

## Setup under Wine 11

The cross-built 64-bit installer opened in an isolated Wine profile without WebView2. A Win32 test driver cancelled one launch and installed on the next with automatic launch unchecked. The installed files matched the packaged files. A separate open handle denying write and delete made both setup and uninstall return code 2. Silent upgrade succeeded after the handle closed. Removal kept an unrelated file. A separate launch with both options checked created Start menu and desktop shortcuts and opened a visible missing-runtime error from the installed browser. Removal cleared the shortcuts. The setup screenshot shows this native window under Wine.

Wine cannot establish compatibility with Windows or supply WebView2 performance measurements. The Windows workflow tests the MSVC build separately.

## Rust model benchmark

The 0.2.0 model-only measurements.csv records per-column medians of five process runs. Each run constructs the stated number of tab records, performs 100,000 next-tab actions, and JSON-encodes 1,000 session snapshots. The switch column is the average per action within each run, in nanoseconds. The session timing includes cloning tab links. Very short operations on a shared VM are sensitive to scheduling and may vary widely. Reproduce with the measure example, using release size optimization and setting CARGO_PROFILE_RELEASE_LTO=false and CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 for the benchmark build only.

These timings exclude Chromium, rendering, host UI, WebView2 startup, network and disk. They cannot establish perceived tab latency or a comparison to Chrome. Use the Windows report for whole-browser results.

## Required Windows validation

The hosted runner exercises a subset of the following checks. Use an isolated account for installer and association tests.

1. Test both packages on Windows 10 and 11 with current Evergreen WebView2. Verify the window appears, menus stay visible over web pages, keyboard focus transfers correctly, and navigation works with script and redirects. Run scripts/windows-smoke.py to test page titles and profile history.
2. Exercise offline navigation, slow connections, renderer failures, HTTP certificate errors and private storage isolation for cookies, sessions and site storage. Check that ordinary pages cannot call application commands.
3. Verify downloads, print, PDF, YouTube playback, uploads, popups, microphone and camera permission prompts, and JavaScript-heavy pages. Exercise a live form and an active call before and after suspension.
4. Compare 100%, 125%, 150%, 175% and 200% DPI on mixed displays, dark and high-contrast themes, reduced motion, accessibility tools, resizing and native window controls.
5. Collect cold and warm launch times to first interactive toolbar, working sets, idle CPU and frame times at 1, 10, 25, 50 and 100 real tabs. Include shared engine processes and record OS, runtime version and workload. Check battery behavior on a laptop.
6. Verify install, upgrade and uninstall, HTTP(S) registration, Start menu launch and data retention. Review third-party terms, sign binaries and complete a security review before wider distribution.

7. Run the Windows-only native_extensions_and_filter and native_cookie_removal tests. They use separate temporary environments, an MV3 content script, two cookie domains and loopback sockets. Check that removing one domain preserves the other, that extension enablement and removal work, and that the test resource is suppressed. Verify blocking on and off on real sites and check permission resets.
8. Exercise the interactive installer with each shortcut and launch combination. Test cancellation, upgrade, an existing profile, a missing runtime, and a locked executable. The disposable Windows workflow also covers unattended install, upgrade, browser launch and uninstall.

## 0.2.2 status

- [x] Cross-build a Windows x64 executable and run Rust tests on Linux.
- [x] Exercise the local browser interface in Chromium. Test the onboarding choices at three viewport sizes. The captures show the actual UI documents rendered on Linux with test data.
- [x] Exercise the sample manifest and its reading-time DOM script independently. The managed Chromium installation rejects loading unpacked extensions by policy. Loading the sample as an actual extension remains unverified.
- [x] Cross-link the Windows test executable without executing it. Parse the PowerShell scripts and all workflow command blocks with PowerShell 7.4.13. Lint the GitHub Actions workflow with actionlint 1.7.7 and run the three Python benchmark accounting tests. These tests use fixture data.
- [x] Add native Windows extension, cookie, filtering, startup, navigation, private history and installer checks to the source package.
- [x] Execute the Windows checks on Windows Server 2025. See the run linked above for failures. For the Windows test matrix and measurement protocol see [WINDOWS-CI.md](WINDOWS-CI.md).
- [ ] Validate real-site compatibility, browser performance, power use, accessibility, security and code signing before public distribution.

## Limitations and design choices

- The UI uses HTML/CSS and JavaScript in a dedicated WebView2 profile. It initializes the shared engine at launch. Only content controllers are lazy.
- Unpacked Manifest V3 folders are supported by the implementation. Compatibility with particular extensions, toolbar actions and store installation is unverified or absent. Never load an untrusted folder.
- The compact local domain filter has a limited rule set. It has no cosmetic rules, remote subscriptions, automatic updates or guarantee of blocking first-party ads. It skips all document requests including subframes. Blocking and allowlisting use hostnames. Cookies are grouped by exact cookie domain. A separate third-party cookie switch and secure DNS selection are absent. Tracking prevention and system DNS settings remain available.
- Renderer failure recovery offers a new controller for the last URL. Whole-browser crash reconstruction, unsaved forms and navigation back stacks cannot be restored. Main-window session URLs are saved only if restore is enabled. The memory threshold is advisory. Shared processes prevent reliable per-tab RAM reporting.
- There is no cross-window drag, live thumbnail preview, browser sync, remote autocomplete, translation manager or key rebinding. Settings are a searchable English panel. OS integration, runtime permission dialogs, download management and media depend on Windows and WebView2.

## 0.2.2 cross-build measurements

| Windows x64 artifact | Bytes |
| --- | ---: |
| Vale.exe, stripped release | 1,988,096 |
| Vale-Setup-x64.exe, native installer | 3,586,048 |

Both sizes exclude the separately installed Evergreen runtime, profile data and caches. The installer includes the WebView2 loader, notices and documentation. Its unpacked payload was checked against the distribution folder. These are unsigned test builds.
