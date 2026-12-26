# LiteBrowser

[繁體中文](README.zh-TW.md)

LiteBrowser is a lightweight tabbed browser for Windows systems with limited memory, including virtual desktops (VDI).
The interface uses Rust and [Slint](https://slint.dev). Microsoft Edge WebView2, included with Windows, renders web pages.

To save memory, LiteBrowser **keeps only a few tabs active at a time**. It freezes or discards the rest.

## Install and run

To install with [Scoop](https://scoop.sh), run

```powershell
scoop bucket add linzeyan https://github.com/linzeyan/homebrew-tools
scoop install linzeyan/litebrowser
```

LiteBrowser's built-in updater bypasses Scoop. If you installed with Scoop, set `auto_update = false` in `config.toml` and run `scoop update litebrowser` to upgrade.

To download manually, follow these steps.

1. Download `LiteBrowser-windows-x64.zip`.
   - For a stable build, go to [Releases](https://github.com/linzeyan/LiteBrowser/releases) on GitHub.
   - For a test build, go to [Actions](https://github.com/linzeyan/LiteBrowser/actions), open the latest **Build** run and scroll down to **Artifacts**.
2. Extract the archive and run `LiteBrowser.exe`. It's a single executable that requires no installation.
3. LiteBrowser requires the **Microsoft Edge WebView2 Runtime**. Windows 11 includes it, and Windows 10 usually has it installed with Edge.
   If LiteBrowser reports that WebView2 is missing at startup, [install the runtime](https://go.microsoft.com/fwlink/p/?LinkId=2124703).

## Interface language

Open **⋮ → Settings** (Настройки / 設定). In the first row, choose **English**, **Русский** or **繁體中文**. Close the window and reopen LiteBrowser to apply the change. New profiles start in English. Existing profiles without a language setting keep Traditional Chinese.

For the multilingual build, use the Windows artifact from [this fork's Build workflow](https://github.com/zyec32/LiteBrowser/actions/workflows/build.yml). The Scoop package and upstream downloads above are the original builds. This fork checks only its own releases for updates and ignores pending upstream downloads.

## Tab states

Check the icon to the left of the tab title.

| Icon | State | Memory use |
|---|---|---|
| Site icon | Running or frozen. After 30 seconds in the background, the tab freezes without changing its appearance. | Normal or reduced |
| Blue spinner | Loading | Normal |
| Faded icon and gray title | Discarded after 15 minutes in the background or when a limit is exceeded | Nearly zero. Selecting the tab reloads it. |

- By default, up to **2 tabs** keep their pages loaded, including the current tab. When you exceed this limit, LiteBrowser discards the least recently used tab.
- If total memory use exceeds the budget (500 MB by default), LiteBrowser also discards the background tab **using the most memory**.
- For 5 minutes after you view them, the two most recently viewed background tabs can freeze but won't be discarded. This avoids repeated reloads when you switch back and forth.
- **Right-click a tab and choose Pin** to keep it loaded. Pinned tabs can freeze but won't be discarded automatically. This is useful for email, ClickUp and other pages you want to keep open.
- Like Chrome, LiteBrowser protects tabs with **unsubmitted text in form fields** when you switch away. They can freeze, but automatic discarding resumes only after you submit or clear the text.
- Tabs **playing audio** can freeze but won't be discarded, so background music keeps playing. Muting a tab makes it eligible for discarding again.
- Right-click a tab and choose **Discard tab** to discard it immediately. The menu shows how much memory the tab currently uses.
- Middle-click a tab to close it. Ctrl-click or middle-click a link to open it in a discarded background tab. The page uses no memory until you select the tab and it loads.
- The status bar at the bottom right shows actual memory use for the entire browser, including all WebView2 processes.

> **Warning.** Reloading a discarded tab loses any unsubmitted form data. LiteBrowser can't detect typing in editors inside iframes, such as Google Docs.
> The manual **Discard tab** command also skips this check. Pin the tab before entering important information.

- Closing the **last tab** closes the browser, as in Chrome. **The next session starts with a blank tab.** To keep your tabs for next time, close the window with the X in the upper-right corner.
- Right-click a tab to pin, duplicate, reload, mute, discard, move left or right, close, close other tabs, close tabs to the right or reopen a closed tab.
- Pinned tabs shrink to just their icons and stay at the far left.
- A speaker appears to the right of the title when a tab plays audio. Click it to mute or unmute. On pinned tabs, the speaker replaces the site icon. Use the right-click menu to mute those tabs.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+T / Ctrl+N | Open a new tab |
| Ctrl+W / Ctrl+F4 | Close the current tab |
| Ctrl+Shift+T | Reopen the last closed tab |
| Ctrl+Shift+N | Open an incognito tab (no retained cookies, history or cache) |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous tab |
| Ctrl+1 … Ctrl+8 / Ctrl+9 | Switch to the numbered tab / last tab |
| Ctrl+L / Alt+D / F6 | Focus the address bar |
| Ctrl+D | Add or remove a bookmark |
| Ctrl+H | History |
| Ctrl+Shift+O | Bookmarks |
| Ctrl+J | Downloads |
| F12 / Ctrl+Shift+I | Developer tools (docked on the left, bottom or right) |
| F11 | Toggle full screen (Esc to exit) |
| F5 / Ctrl+R | Reload |
| Alt+← / Alt+→ | Back / forward |
| Ctrl+F | Find in page (built into WebView2) |
| Ctrl+＋ / Ctrl+－ / Ctrl+0 | Zoom in / out / reset to 100% (saved per site) |

## Features

- **Layout.** Like Chrome, LiteBrowser puts tabs at the top. Below them are Back, Forward, Reload, the address bar, Extensions (the puzzle piece) and the ⋮ menu.
  The menu includes New tab, New incognito tab, History, Downloads, Bookmarks, Show bookmarks bar, Reopen closed tab, Full screen, Developer tools, Extensions, Import from another browser, Settings and Exit.
- **Address bar.** Outside edit mode, the bar hides `https://`. The icon on the left indicates connection security and shows “Not secure” for `http://`. The star on the right adds or removes a bookmark. Right-click for Undo, Cut, Copy, Paste and Select all.
- **Suggestions.** If your text matches an open tab, choose “Switch to this tab” to avoid opening a duplicate and using more memory.
- **Zoom.** Hold Ctrl and press the plus or minus key, or hold Ctrl and scroll the mouse wheel. All tabs on the same site share the zoom level, even after a discarded page reloads. Incognito tabs apply zoom settings without saving changes.
- **New tabs.** The new tab page shows frequently visited sites, or bookmarks if you have no history yet. Clicking the central search box focuses the address bar. Its prompt names the search engine from `search_url` (“Search Google or type a URL”). For an unknown engine it says “Search or type a URL”.
- **Built-in pages.** Bookmarks, History, Extensions, Settings and Import each have **their own tab**, like Chrome's `chrome://` pages. Opening one again switches to the existing tab. Otherwise, it always opens a new tab, leaving even a blank current tab intact.
- **Tab order.** Drag tabs to rearrange them. Pinned tabs move only within the pinned area. As in Chrome, pressing down on a tab selects it immediately.
- **Dark mode.** Choose **Appearance** at the top of Settings. The interface and sites that support dark themes switch together.
- **Bookmarks and history.** Address bar suggestions combine bookmarks, history and search results. The bookmarks bar displays site icons (favicons) and names, or just icons for unnamed bookmarks. Edit names and URLs directly. Right-click a bookmark on the bar to open it, open it in a new tab, edit it or delete it. Imports also bring over favicons saved by the original browser.
- **Bookmark folders.** Click a folder on the bar to open a menu with site icons and browse nested folders. Edit the **Folder** field on the Bookmarks page to organize bookmarks. Separate levels with `/` or leave the field blank to put a bookmark directly on the bar. Imports preserve folders. As in Chrome, **Other bookmarks** stays at the far right. The » menu on the right holds bookmarks that don't fit.
- **Downloads.** Press Ctrl+J or choose **⋮ → Downloads** for WebView2's built-in download list.
- **Password and form autofill.** WebView2 offers to save credentials the first time you sign in.
- **Saved passwords.** Open **⋮ → Passwords** or **Settings → Data → Passwords** to search sites and accounts. Click the eye to reveal a password or the copy icon to copy it without adding it to Windows clipboard history (Win+V). You can currently view passwords here, but you can't edit or delete them.
- **Ad and tracker blocking.** Supplement the small built-in list of blocked domains in `blocklist.txt`. Choose **Settings → Edit list** to open it in Notepad.
- **Extensions.** Paste a Chrome Web Store or Microsoft Edge Add-ons URL to install an extension, or add an unpacked folder manually (see below).
- **Incognito tabs.** Use Ctrl+Shift+N, the ⋮ menu or a tab's right-click menu. A mask marks each incognito tab. Selecting one turns the entire interface dark, like Chrome's incognito window. Closing it leaves no cookies, history, cache or favicons. Incognito tabs are excluded from session restore.
- **Default browser.** Choose **Set as default** at the top of Settings. LiteBrowser registers with Windows and opens **Default apps** so you can select it. Windows requires you to make this choice yourself. Links from other programs then open in a new LiteBrowser tab and bring the window to the foreground even if minimized.
- **Session restore.** Closing the window saves tabs, including blank tabs and excluding incognito tabs. They reopen in the discarded state on the next launch, so the pages take up no memory.
- **Window controls.** Tabs sit at the very top of the window without a system title bar. Drag an empty area of the tab strip to move the window or double-click to maximize. Minimize, maximize and close controls are at the top right.
- **Docked developer tools.** F12 opens the tools **to the left, below or to the right** of the page in the same window. Drag the divider to resize. The title bar has three docking buttons and an X to close. You can also set **Developer tools position** in Settings. The tools always open on the Network tab with **Preserve log** and **Disable cache** checked and the welcome page hidden.
- **Automatic saving.** Settings save as you change them. Numeric fields save one second after you stop typing.
- **Full screen.** When a site such as YouTube requests full screen for video, all toolbars disappear and the page fills the screen. Press F11 to toggle full screen manually or Esc to exit.

## Automatic updates

At startup, LiteBrowser checks GitHub for a new version. If one is available, it downloads in the background. A “New version downloaded” message and a **Restart now** button appear at the top.
Under **Updates** in Settings, you can turn off automatic updates or choose **Check for updates** to check immediately. A manual check also downloads any available update.

Choose **Restart now** to save your tabs, close LiteBrowser, replace the executable and reopen the browser. If you wait, LiteBrowser replaces the executable before opening a window on the next launch and restarts automatically.

Windows lets a running program rename its executable but prevents overwriting it. LiteBrowser renames the old file, puts the new one in its place and restarts. On the next launch, it deletes the renamed file. If the replacement fails, LiteBrowser restores the old file so the browser can still start.

To disable automatic updates, turn off **Automatic updates** in Settings or set `auto_update` to `false`.

## Control LiteBrowser with an LLM over MCP

Under **MCP service** in Settings, turn on **Enable MCP service** and restart LiteBrowser. This opens an MCP endpoint for clients such as Claude.
Clients can list and open tabs, navigate to URLs, go back or forward, reload pages, read page text or HTML, run JavaScript (for example, to click buttons or fill forms) and take screenshots. Screenshots capture only the visible tab. Switch to a background tab first to capture it.

- The endpoint URL looks like `http://127.0.0.1:<port>/mcp/<token>`. Choose **Copy URL** in Settings or open `mcp-url.txt` in the data folder.
- By default, the service **accepts local connections only** (`127.0.0.1`). A fresh token in the URL on each launch helps prevent unwanted connections from other programs.
- You can change the address and port in Settings. To allow other computers to connect, set the address to `0.0.0.0`, replace `127.0.0.1` in the URL with this computer's IP address and choose **Allow** when Windows Firewall prompts you on first launch.
  **Use this only on a trusted network.** The service uses unencrypted HTTP. Anyone with the URL can control the browser, including sites where you're signed in.
- The service is off by default.

## Import from another browser

Choose **⋮ → Import from another browser…** or go to **Data** in Settings.

- **Bookmarks and history.** LiteBrowser detects Chrome, Edge, Brave and Firefox profiles automatically. Select the profiles to import. **Close the source browser before importing.**
- **Passwords.** For security, LiteBrowser uses a CSV file you export yourself and avoids reading other browsers' password databases directly.
  1. In the source browser's password settings, choose **Export passwords**, verify your identity and save the CSV file.
  2. On the Import page, choose **Select password CSV file**.
  3. **Restart LiteBrowser** once to save the passwords and enable autofill.

  This also works with app-bound encryption in newer Chrome versions, where direct reads would fail.
- Sign-in cookies don't transfer. After importing passwords, use autofill the first time you sign in to each site.

## Extensions

### Install from the Chrome Web Store or Microsoft Edge Add-ons

1. Click the puzzle piece on the toolbar to open Extensions.
2. Paste the store listing URL into the input field and click **Install**.

   For example, use `https://chromewebstore.google.com/detail/read-frog-translate-learn/modkelfkcfjpgbfmnbnllalkiogfofhb`
   or `https://microsoftedge.microsoft.com/addons/detail/ublock-origin/odfafepnkmbhccpbejgmiehpchacaeak`.

   You can also paste just the extension ID. LiteBrowser checks the Chrome Web Store first, then Edge Add-ons.
3. Installation happens automatically after the download. Reload the page to activate the extension.

LiteBrowser requests the `.crx` file from the store, extracts it to `extensions\<extension ID>` and asks WebView2 to load it.
Subsequent launches reuse the folder without downloading the extension again.

### Add an unpacked extension manually

For extensions unavailable in the stores or versions you've modified yourself, follow these steps.

1. On the Extensions page, choose **Open extensions folder**.
2. Place the unpacked extension folder containing `manifest.json` there. An extra outer folder created by **Extract All** is fine.
3. Click **Reload**. You don't need to open a web page first.

For example, to install uBlock Origin Lite, download `uBOLite_x.x.x.chromium.zip` from <https://github.com/uBlockOrigin/uBOL-home/releases>, extract it to a folder and place that folder in the extensions directory.

**Limitation.** WebView2 doesn't display extension toolbar buttons. Extensions that require clicking one, such as a password manager's popup, won't work.

## Data location

The default folder is `%LOCALAPPDATA%\LiteBrowser`.

| File or folder | Contents |
|---|---|
| `config.toml` | Settings, also available under **⋮ → Settings** |
| `bookmarks.json`, `history.json`, `session.json` | Bookmarks, history and tabs from the previous session |
| `zoom.json` | Zoom levels by site |
| `blocklist.txt` | Custom blocked domains, one per line |
| `favicons\` | Site icon cache |
| `extensions\` | Extension folders |
| `webview2\` | Cookies, cache and saved passwords |
| `pending-import.json` | List of password CSV files queued for import on the next launch |
| `litebrowser.log` | Current log (see [Logging](#logging) below). Attach it when reporting issues. |
| `litebrowser.old.log` | Previous log, retained when the current log exceeds 4 MB |

### Logging

Each line includes local time to the millisecond, a log level and the source location that wrote it (such as `app.rs:1713`), making it easier to trace reported issues.
Under **Settings → Data**, choose one of three **Log detail** levels. Click **Open log file** next to it to view the log.

| Level | What gets logged |
|---|---|
| Normal (default) | LiteBrowser, Windows and WebView2 versions, settings, tab creation, freezing, discarding and closing, load failures, web process crashes, window state changes and updates |
| Detailed | Also records each action (what you clicked and which tab you selected), navigation starts and completions, page errors (uncaught exceptions, `console.error` and failed requests with file names and line numbers), requests blocked by the ad blocker and MCP calls |
| Most detailed | Also records all events (including entered URLs), memory use and individual tab states every 2 seconds, window messages (activation, focus and size) and layout coordinates |

Normally only the domain of a URL is logged. Page errors include the file path without query parameters after `?`. Only the most detailed level records URLs you type. Incognito tabs never log URLs or collect page errors. Detailed and more verbose logs grow quickly, so return to Normal after troubleshooting.

**Portable mode.** Create `portable.txt` or a `data` folder next to `LiteBrowser.exe` to store data in `data\` beside the executable.
If your VDI clears `%LOCALAPPDATA%` when you sign out, use portable mode and keep the executable on a persistent drive, such as a personal network drive.
You can also specify a folder with the `LITEBROWSER_DATA` environment variable.

## Settings (config.toml)

| Setting | Default | Description |
|---|---|---|
| `language` | `"en"` | Interface language (`"en"`, `"ru"` or `"zh-TW"`). Restart to apply. |
| `max_live_tabs` | 2 | Number of tabs that keep their pages loaded, including the current tab |
| `suspend_after_secs` | 30 | Seconds in the background before a tab freezes |
| `discard_after_mins` | 15 | Minutes in the background before a tab is discarded |
| `memory_budget_mb` | 500 | Memory limit in MB |
| `adblock` | true | Block advertising and tracking domains (requires restart) |
| `disable_gpu` | false | Disabling the GPU doesn't save memory. In tests with 10 sites, opening tabs actually used more peak memory because SwiftShader rendered in software inside the GPU process. Some sites also require WebGL for bot checks, so the GPU stays enabled by default (requires restart). |
| `restore_session` | true | Restore the previous session's tabs on startup |
| `show_bookmarks_bar` | true | Show the bookmarks bar |
| `dark_mode` | false | Use dark mode (takes effect immediately) |
| `search_url` | Google | Search URL with `{}` replaced by the search text |
| `discard_grace_mins` | 5 | Minutes during which the tab limit and memory budget spare the two most recently viewed background tabs to avoid repeated reloads |
| `low_memory_free_mb` | 250 | Immediately discard background tabs when available system memory drops below this many MB |
| `devtools_dock` | "bottom" | Dock developer tools at `"left"`, `"bottom"` or `"right"` |
| `auto_update` | true | Check GitHub at startup and download any available update |
| `mcp_enabled` | false | Enable the MCP service for LLM control (requires restart) |
| `mcp_host` | 127.0.0.1 | IP address to listen on for MCP. `0.0.0.0` allows connections from other computers (requires restart). |
| `mcp_port` | 0 | MCP port. Set to 0 to select an available port automatically. |
| `extra_browser_args` | empty | Additional Chromium arguments (advanced) |
| `log_level` | info | Log detail level, one of `info`, `debug` or `trace` (takes effect immediately) |

## Development

```sh
cargo test                     # Run core logic unit tests on any platform
cargo build --release          # Build the executable on Windows only
```

### Project structure

| File | Purpose |
|---|---|
| `ui/app.slint` | Entire user interface |
| `src/app.rs` | Tab management, event handling and UI state updates |
| `src/webview.rs` | WebView2 wrapper for creation, events, freezing, extensions and blocking |
| `src/crx.rs` | Download and unpack `.crx` files from the Chrome Web Store or Microsoft Edge Add-ons |
| `src/tabs.rs` | Freeze and discard policies (pure logic with tests) |
| `src/memory.rs` | Memory accounting for the entire browser process tree |
| `src/win.rs` | Win32 integration between the Slint window and WebView2 child windows |
| Other files | Settings, bookmarks, history, URL detection, keyboard shortcuts and blocklist |

### Releases

On every push, GitHub Actions builds on Windows and saves the executable as an artifact you can download for testing.
Once you've verified the build, create and push a tag to publish a release automatically.

```sh
git tag v0.2.0
git push origin v0.2.0
```

## License

GPL-3.0-only (see [LICENSE](LICENSE)). The interface uses Slint under its GPL-3.0 license.

## Support development

Donations are entirely voluntary and unlock no features. In addition to Ko-fi, you can donate [USDT or BTC](https://linzeyan.github.io/zh-tw/support/).

<a href="https://ko-fi.com/C7A32D2NFU"><img height="36" src="https://storage.ko-fi.com/cdn/kofi6.png?v=6" alt="Buy Me a Coffee at ko-fi.com"></a>
