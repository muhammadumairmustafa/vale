# Vale Browser 0.4.0

A Windows x64 desktop browser with a Rust application core, a Chrome-style tab strip, and Microsoft Edge WebView2 for web pages. This is a development preview. The Windows workflow builds the x64 executable and installer with MSVC. Review the validation notes before using this preview for sensitive work.

## New in 0.4

- Click the RAM badge beside Extensions for a short usage graph, separate Vale and WebView2 totals, tab states and a sleep control. The badge uses decimal MB and GB. Windows working sets include shared pages and may count them multiple times. Other windows sharing WebView2 processes can affect the estimate. Unreadable processes are excluded and flagged. Vale retains up to 45 samples in this window only. It samples every eight seconds while visible and skips process queries when minimized.
- Open **Quick find** from the new tab page, the menu or Ctrl+K. Search open tabs, saved spaces, browser actions, bookmarks and history locally. Use ↑ and ↓ to choose a result, Enter to open it or Esc to cancel. Select the last result to navigate or search the web.
- **Spaces** saves a named snapshot of the unique web pages in this window, up to 16 spaces with 40 pages each. Choose a space to reuse matching open tabs and load missing background pages on demand. Open its three-dot menu to view individual links or remove the snapshot. Spaces stay in the local profile and are unavailable in private windows.
- Choose a specific tab from Recently closed in Spaces or reopen the last one with Ctrl+Shift+T. This list holds up to 20 entries in memory for this window. Clearing history empties the list.

## Introduced in 0.3

- Floating tabs, a compact toolbar option, redesigned settings, and coordinated setup and welcome artwork.
- Choose Alpine Lake, Rose Valley, Blue Hour, a plain background or your own picture. Click the landscape name to switch. The clock and date can be hidden in Customize Vale.
- When you open a link from Windows, the active page can start alongside the toolbar. Vale installs the site filtering policy before navigating.
- Typing on a new tab in an ordinary window prepares one empty WebView2 controller. No address or search text goes into this preparation request. The controller is reused on submission or released after 12 seconds. Private windows skip this optimization.
- The benchmark workflow builds 0.2.3 on the same runner and alternates the two versions. See docs/WINDOWS-CI.md for what is measured.

## Run

Use 64-bit Windows 10 or 11 and the current [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). The runtime is usually preinstalled on Windows 11.

- **Portable** — Extract the entire ZIP and launch Vale.exe. Keep WebView2Loader.dll beside Vale.exe in the GNU package. “Portable” refers to the app binaries. Profiles stay under the Windows user account.
- **Setup** — Close open Vale windows, then run Vale-Setup-x64.exe to install for the current user. The custom setup screen offers a desktop shortcut and launch after installation. Setup opens independently of WebView2. The browser needs the Evergreen Runtime. On first launch without a URL, choose your search provider, appearance, ad blocking, memory saver and session preferences, or skip the walkthrough. It places Vale in the Start menu and registers it as an HTTP/HTTPS handler. Windows Settings controls the default browser. Uninstall through Installed apps. Uninstalling preserves personal browsing data.
- **Command line** — Vale.exe accepts an HTTP(S) URL, `--private`, `--new-window` and `--profile=Work` or `--profile=Personal`.

The binaries are unsigned. Windows may display a publisher warning. The source package contains the build recipe and tests.

### If setup closes immediately

Use the 0.4.0 x64 installer. Version 0.2.1 launched a temporary browser before it could show the install screen. Setup now uses Windows controls. Version 0.2.3 fixed a WebView2 navigation check that could keep the browser from showing the welcome screen or toolbar. Close existing Vale windows before updating. If the browser itself fails after installation, install or repair the [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) and reopen Vale from Start. These development builds are unsigned. If Windows blocks execution, review the warning and verify the source and checksum. The portable ZIP is a separate option. Extract the entire folder before launching Vale.exe.

## Using Vale

Type a URL or search in either field on a new tab. The address bar uses local bookmark and history suggestions. Naked domains use HTTPS, and localhost and loopback addresses use HTTP by default. Click the star to toggle a bookmark. Right-click a bookmark to assign a folder. The All bookmarks menu imports standard bookmarks HTML and exports a flat list to **Vale bookmarks.html** in the profile directory. Export replaces the previous export.

Right-click a tab to duplicate, pin, mute, group by color, or close it. Drag tabs to reorder. Click a colored group counter to hide the inactive members or show them again. Middle-click closes a tab or opens a shortcut in a new tab. Shift-click a shortcut to open a new window. Select the profile button for Default, Work, Personal, and private windows.

Choose **Customize Vale** for theme, wallpaper, search provider, startup and memory preferences. Enable **Continue where you left off** to save tab URLs. Only the selected restored site loads at startup. After a tab renderer exits, choose Reload page to reopen its last URL with a fresh controller. Entering credentials or submitting forms again may be necessary after a restart.

Open **Menu → Performance** for a working-set snapshot and manual suspension. The onboarding memory saver uses a 15-minute idle timer when selected. Battery mode can independently sleep eligible tabs after five minutes unplugged. Both can be disabled in settings. Set an idle time or a memory threshold in settings. A threshold triggers a sleep attempt on the next minute check. It is a soft limit. No tab is destroyed to meet it. Active, pinned, loading, audible, and download or permission-requesting tabs are skipped. A suspended page may wake on its own. Shared processes make precise per-tab memory attribution unreliable.

## Extensions and ad blocking

- Click the puzzle icon and choose **Load unpacked**. Select a folder containing a Manifest V3 manifest.json file, inspect the name, folder and requested permissions, then confirm. Reload open pages. Use the same menu to disable, enable or remove an extension. The folder must remain in place.
- For a small example, extract Vale-Reading-Time.zip or use examples/reading-time from the source. Select the folder directly containing manifest.json. Open an English Wikipedia article or an English MDN documentation page to see a dismissible reading-time estimate. The example makes no network requests.
- Only load code you trust. An extension can access sensitive data on the pages it matches. The review summarizes declarations and cannot establish that code is safe. Changes to files in the folder can change extension behavior. Extensions are disabled in private windows. WebView2 provides a subset of Chromium extension support. There is no Chrome Web Store integration, automatic extension updater or toolbar popup host.
- Click the shield to view requests blocked since the page controller opened. Toggle protection globally, allow the current host, or add up to 64 extra domains. Reload to apply changes to already loaded content. Vale checks 58 built-in domain rules and their subdomains locally. The list ships with the browser. The filter skips document requests and resources from the same matched domain. Embedded frames, in-page promotions and video ads can remain. This is independent of WebView2 tracking prevention.
- In **Settings → Privacy and security → Site permissions**, reset saved permission decisions so sites can ask again. **Manage cookies by site** lists domains and counts. Search by domain, select Remove and confirm to clear its cookies. You may need to sign in again.

## Keyboard

| Shortcut | Action |
| --- | --- |
| Ctrl+T / Ctrl+W / Ctrl+Shift+T | New, close, reopen tab |
| Ctrl+N / Ctrl+Shift+N | Window / private window |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous tab |
| Ctrl+1 through 8 / Ctrl+9 | Indexed tab / last tab |
| Ctrl+L | Select address |
| Ctrl+K | Quick find |
| Alt+Left / Alt+Right | Back / forward |
| Ctrl+R / F5 / Ctrl+Shift+R | Reload / reload / bypass cache |
| Ctrl+D / Ctrl+Shift+B / Ctrl+Shift+O | Bookmark / toggle bar / manager |
| Ctrl+H / Ctrl+J / Ctrl+Shift+A | History / downloads / search tabs |
| Ctrl+F / Ctrl+S | WebView2 find and save with web content focused |
| Ctrl+P / F12 | Print / developer tools |
| Ctrl+Plus / Ctrl+Minus / Ctrl+0 | Zoom in / out / reset |
| F11 / Escape | Toggle full screen / dismiss |

## Data and privacy

The main profile uses `%LOCALAPPDATA%\Vale`. Additional profiles have their own directories under `Profiles`. Browser preferences, history (up to 500 distinct URLs), visit counts, shortcuts, bookmarks, and optional session addresses are stored in local JSON without application-level encryption. Website data lives in the WebView2 user-data folder. Use **Settings → Privacy and security** to clear Vale history and engine data separately. Clearing history leaves bookmarks and open tabs in place.

Private windows request InPrivate controllers and skip writes to Vale's profile file. They can read existing bookmarks and settings. Downloaded files and explicit exports remain. Private browsing does not hide traffic from network operators. Vale adds no analytics. Runtime-managed network activity, such as Microsoft security services, is governed by WebView2.

## Build from source

Use stable Rust 1.89 or later with the x64 MSVC target, Visual Studio C++ Build Tools, Windows SDK including rc.exe, and a current WebView2 runtime. Run inside an x64 Developer PowerShell.

```powershell
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --bin vale-browser native_ -- --ignored --test-threads=1
cargo build --release --locked
.\target\release\vale-browser.exe
```

For packaging, use Python 3.11+ in an x64 Visual Studio 2022 Developer PowerShell with the Windows SDK and run `./scripts/package.ps1`. For a native smoke test with Python 3.11+, run `python scripts/windows-smoke.py target/release/vale-browser.exe`. The smoke test uses a temporary profile and a loopback HTTP server. It checks closing the welcome screen, normal browsing and private history.

On Linux the state engine and embedded interface can be tested independently with `cargo test --locked`, `cargo build --example bridge`, then `python tests/ui.py`, `python tests/welcome.py` and `python tests/extension.py` with Python Playwright and Chromium installed. An optional output directory argument saves screenshots. Run `cargo run --release --example measure` for model timings. See docs in the source bundle for architecture, evidence and limitations.

## Windows performance and automated testing

The Windows workflow checks the packaged browser, installer, WebView2 extensions, cookie deletion and local request filtering. It records startup to the rendered toolbar and a local page, plus host and engine memory over 16 launches. See docs/WINDOWS-CI.md in the source package for methodology, report files and limitations. Each completed benchmark includes individual timings and medians in the Vale-Windows-report artifact. The results apply to the specific runner and binary tested.

## Preview limits

Media, downloads, live browsing, OS integration, DPI, accessibility and private storage isolation still require testing on real Windows 10 and 11 desktops. Several browser functions use WebView2 dialogs, including downloads, print and website permissions. Chrome account sync, an independent DNS resolver, live cross-window tab dragging and signed updates remain outside this preview. This preview has a smaller settings surface than Chrome. See NOTICE.md for external assets.
