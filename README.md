<div align="center">

<img src="./assets/vale.svg" width="88" height="88" alt="Vale logo">

# Vale

### Browse lighter.

A lightweight browser for Windows, built in Rust and powered by Microsoft Edge WebView2.<br>
Save a workspace, find a tab in seconds, and see where your memory goes.

[![Windows tests](https://github.com/muhammadumairmustafa/vale/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/muhammadumairmustafa/vale/actions/workflows/windows.yml)
![Version](https://img.shields.io/badge/preview-0.4.0-2459DA?style=flat-square)
![Platform](https://img.shields.io/badge/Windows_10_%26_11-x64-1674C5?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-1.89%2B-B74B26?style=flat-square)

**[Download for Windows](https://muhammadumairmustafa.github.io/vale/downloads/Vale-Setup-x64.exe)** &nbsp; · &nbsp; [Portable ZIP](https://muhammadumairmustafa.github.io/vale/downloads/Vale-Portable-x64.zip) &nbsp; · &nbsp; [Visit the website](https://muhammadumairmustafa.github.io/vale/) &nbsp; · &nbsp; [Build from source](#build-from-source)

<a href="https://muhammadumairmustafa.github.io/vale/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://muhammadumairmustafa.github.io/vale/assets/Night.png">
    <img src="https://muhammadumairmustafa.github.io/vale/assets/Vale.png" alt="Vale's new tab page with a mountain lake, a centered search box, shortcuts, and the memory badge beside Extensions" width="100%">
  </picture>
</a>

[Alpine Lake](https://muhammadumairmustafa.github.io/vale/assets/Vale.png) &nbsp; · &nbsp; [Rose Valley](https://muhammadumairmustafa.github.io/vale/assets/Rose.png) &nbsp; · &nbsp; [Blue Hour](https://muhammadumairmustafa.github.io/vale/assets/Night.png)

</div>

## Get Vale

Choose a package for **Windows 10 or 11 on x64**. Both use the shared [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), which is usually already installed on Windows 11.

| Package | Size | Getting started |
| :--- | ---: | :--- |
| **[Windows installer](https://muhammadumairmustafa.github.io/vale/downloads/Vale-Setup-x64.exe)** | 2.6 MB | Close Vale, run setup, then launch it from the Start menu. |
| **[Portable ZIP](https://muhammadumairmustafa.github.io/vale/downloads/Vale-Portable-x64.zip)** | 503 KiB | Extract the entire folder and open `Vale.exe`. Profiles stay on the PC. |

> [!IMPORTANT]
> Vale 0.4.0 is an **unsigned development preview**. Windows SmartScreen may show a publisher warning. Review the [Windows build](https://github.com/muhammadumairmustafa/vale/actions/runs/51101623886) and [published checksums](https://muhammadumairmustafa.github.io/vale/downloads/SHA256SUMS.txt) before running it. Back up your profile before upgrading.

<details>
<summary><strong>Verify a download or troubleshoot startup</strong></summary>

Open PowerShell in your download folder and run the command for your package.

```powershell
Get-FileHash .\Vale-Setup-x64.exe -Algorithm SHA256
Get-FileHash .\Vale-Portable-x64.zip -Algorithm SHA256
```

Compare the result with the [SHA-256 list](https://muhammadumairmustafa.github.io/vale/downloads/SHA256SUMS.txt). If the values differ, discard the download.

If setup finishes but the browser closes immediately, install or repair the [WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) and reopen Vale. If setup itself fails, try the portable ZIP and [report the issue](https://github.com/muhammadumairmustafa/vale/issues).

</details>

## A first look

<table>
<tr>
<td width="50%" valign="top">

**Spaces**

Save the pages for a project under one name. Reopen the space and Vale reuses matching tabs. Missing background pages wait until you select them.

[![A saved Reading list space in Vale](https://muhammadumairmustafa.github.io/vale/assets/Spaces.png)](https://muhammadumairmustafa.github.io/vale/assets/Spaces.png)

</td>
<td width="50%" valign="top">

**Quick find**

Press <kbd>Ctrl</kbd> + <kbd>K</kbd> to search tabs, spaces, bookmarks, history and browser actions. Type `sleep` to find the command for idle tabs.

[![Quick find results with tabs, spaces and actions](https://muhammadumairmustafa.github.io/vale/assets/Quick-find.png)](https://muhammadumairmustafa.github.io/vale/assets/Quick-find.png)

</td>
</tr>
</table>

### See what’s using memory

Click the **RAM badge** beside Extensions to open [Performance](https://muhammadumairmustafa.github.io/vale/assets/Performance.png). The graph tracks total memory over time, with separate readings for Vale and WebView2 below it. Select a tab to switch to it, or choose **Sleep eligible tabs** to suspend idle pages.

Vale samples memory every eight seconds while visible and skips process queries when minimized. Active, pinned, loading and audible tabs stay awake. You can set an idle timer or a soft memory threshold in Settings.

### Make it yours

- **New tab** — Pick a landscape or use your own photo. Edit shortcuts, hide the clock or switch to a compact toolbar.
- **Tab groups** — Right-click a tab to assign a color. Select the group counter to collapse inactive tabs.
- **Recently closed** — Recover a specific tab from the last 20 closed in this window, or press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>T</kbd> to reopen the latest.
- **Profiles** — Keep work and personal browsing separate. Choose a profile from the toolbar or launch with `--profile=Work`.

<details>
<summary><strong>Keyboard shortcuts</strong></summary>

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + K` / `Ctrl + L` | Open Quick find / focus the address bar |
| `Ctrl + T` / `Ctrl + W` | Open / close a tab |
| `Ctrl + Shift + T` | Reopen the last closed tab |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Next / previous tab |
| `Ctrl + Shift + A` | Search open tabs |
| `Ctrl + N` / `Ctrl + Shift + N` | New window / private window |
| `Ctrl + D` / `Ctrl + Shift + O` | Bookmark a page / open bookmarks |
| `Ctrl + H` / `Ctrl + J` | History / downloads |
| `Ctrl + R` / `Ctrl + Shift + R` | Reload / reload without cache |
| `F11` / `F12` | Full screen / developer tools |

</details>

<details>
<summary><strong>Site controls and extensions</strong></summary>

Use the shield to inspect blocked requests, allow a site or add a domain to the local filter. Reload the page after changing rules. The filter covers selected domains. Embedded promotions and video ads can still appear.

To try a local Manifest V3 extension, open **Extensions → Load unpacked** and select a folder containing `manifest.json`. Review the permissions, confirm and reload the page. Keep the folder in place. The [reading-time example](./examples/reading-time) works on English Wikipedia articles and English MDN documentation pages.

Only load code you trust. WebView2 supports a subset of Chromium extension features. Vale 0.4 has no Chrome Web Store integration, automatic extension updates or toolbar popups. Private windows disable extensions.

</details>

<details>
<summary><strong>Profiles, private windows and local data</strong></summary>

Vale stores its default profile in `%LOCALAPPDATA%\Vale`. Additional profiles live under `Profiles`. Preferences, bookmarks, spaces, history and optional session URLs are stored in local JSON without application-level encryption. WebView2 manages website data separately.

Private windows use InPrivate controllers and skip writes to Vale’s profile file. They can read existing settings and bookmarks. Downloads and exports remain on disk, and network operators can still see traffic.

Use **Settings → Privacy and security** to clear history, manage cookies by site or reset saved permissions. Vale adds no analytics. WebView2 manages its own runtime services.

</details>

## Performance

The [Windows test run](https://github.com/muhammadumairmustafa/vale/actions/runs/51101623886) alternated Vale 0.4.0 and 0.2.3 on the same Windows Server 2025 runner. Each column shows the median of five launches per workload with a reused profile.

| Measurement | 0.2.3 | **0.4.0** |
| :--- | ---: | ---: |
| Launch to toolbar on a new tab | 950 ms | **536 ms** |
| Launch to local test page ready | 1,107 ms | **616 ms** |
| New tab RAM, including WebView2 | 368 MiB | **317 MiB** |
| Local test page RAM, including WebView2 | 422 MiB | **369 MiB** |

The local page runs on a loopback server. Internet load times depend on the site and network. RAM sums process working sets, so shared pages can count more than once. Screenshots use sample readings.

**[Explore the measurements](https://muhammadumairmustafa.github.io/vale/benchmark.html)** · [Test methodology](./docs/WINDOWS-CI.md) · [Validation notes](./docs/VALIDATION.md)

## Build from source

Use **Rust 1.89 or later** with the x64 MSVC target, Visual Studio 2022 C++ Build Tools, the Windows SDK including `rc.exe`, and the WebView2 Evergreen Runtime.

Open an **x64 Developer PowerShell** in the repository root.

```powershell
cargo build --release --locked
.\target\release\vale-browser.exe
```

<details>
<summary><strong>Run checks, native tests and packaging</strong></summary>

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --bin vale-browser native_ -- --ignored --test-threads=1
```

With Python 3.11 or later installed, smoke-test the release build and create the Windows packages.

```powershell
python scripts/windows-smoke.py target/release/vale-browser.exe
.\scripts\package.ps1
```

The [Windows workflow](./.github/workflows/windows.yml) also exercises setup, upgrades, removal, onboarding, browser controls and memory accounting.

</details>

### Repository guide

| Path | What lives here |
| :--- | :--- |
| [src/lib.rs](./src/lib.rs) | Rust state model for tabs, navigation, spaces and profiles |
| [src/desktop](./src/desktop) | Windows integration, WebView2 controllers and page lifecycle |
| [ui](./ui) | Browser interface, onboarding, themes and artwork |
| [installer](./installer) | Native Windows setup and removal |
| [tests](./tests) · [scripts](./scripts) | Automated checks, packaging and benchmarks |
| [gh-pages branch](https://github.com/muhammadumairmustafa/vale/tree/gh-pages) | Download website and published Windows packages |

Found a bug? [Open an issue](https://github.com/muhammadumairmustafa/vale/issues) with your Windows version, Vale version, steps to reproduce and what you expected. Remove personal information from screenshots and logs.

---

<div align="center">

**[Website](https://muhammadumairmustafa.github.io/vale/)** &nbsp; · &nbsp; [Architecture](./docs/ARCHITECTURE.md) &nbsp; · &nbsp; [Windows builds](https://github.com/muhammadumairmustafa/vale/actions/workflows/windows.yml) &nbsp; · &nbsp; [Third-party notices](./NOTICE.md)

</div>
