# Window Warden

English | [繁體中文](README.zh-TW.md)

A small Windows utility for gamers and anyone who switches between applications: it keeps the cursor inside an application while that application is in front, and mutes an application while it is in the background.

**Platform:** Windows 10/11 x64, portable (no installation).

Window Warden runs without administrator rights, including when the configured application runs as administrator. The interface is available in English and Traditional Chinese and follows the Windows display language by default.

<a href="https://slint.dev"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-dark.svg"><img alt="#MadeWithSlint" src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg" height="60"></picture></a>

## Download

Download `window-warden.exe` from the [latest release](https://github.com/zoosewu/LockMeWindow/releases/latest) and run it; it needs no installation. To verify it, compare the output below with `window-warden.exe.sha256` from the same release:

```powershell
(Get-FileHash .\window-warden.exe -Algorithm SHA256).Hash
```

## Use

1. Launch `window-warden.exe`.
2. On the **Applications** tab, select **Add…** and pick a running application, or enter its path or executable name. Running applications are listed by product name with their icon and executable; type in the search box to filter them by name or file, use the arrow keys to move through the matches and press Enter to take the first one. Picking an application fills in its product name as the display name unless you have typed your own. Then choose what Window Warden does for it — one, both or neither:
   - **Lock cursor** keeps the cursor inside the **Application window** or on the **Monitor showing the application** while it is in the foreground; **Don't lock** leaves it free.
   - **Mute in background** mutes the application whenever another window is in the foreground, and restores its sound when it comes back. A mute you set yourself in the volume mixer is left as it is.

   Then select **Save**. Use **Refresh** to rescan running applications.

   If you would rather point at the window, hold **Drag to pick**, drag onto it and let go. WindowWarden moves behind the other windows while you drag, and the window under the pointer is outlined. Press Esc or right-click to cancel.
3. Select an entry to **Edit…** or **Remove** it, or double-click it to edit. Both ask for confirmation.
4. On the **Settings** tab:
   - Enable **Start with Windows** to launch Window Warden in the tray when you sign in.
   - Choose **Language** to follow the system or always use English or Traditional Chinese.
   - Select **Change…** to keep settings in another folder, or **Reset to default** to return to `%APPDATA%\WindowWarden`. If the chosen folder already contains settings, you can load them or overwrite them with the current settings.
   - Select **Export…** to save all settings to a JSON file, or **Import…** to replace all settings with one.

Settings are saved immediately to `settings.json` in the config folder. The tray icon remains visible while Window Warden is running. Minimize or close the window to hide it; left-click the tray icon to restore it, or right-click and choose **Exit** to unlock the cursor and quit.

Window Warden looks for a newer release a minute after it starts and then once a day. A new minor or major version is offered in a banner floating at the bottom right of the window: **Release notes**, **Skip this version** (no banner again until the next minor version), **Update** or **Later**. A patch version is only shown on the **About** tab, which also has **Check for updates**, **Check for updates automatically**, links to the release notes, the source code and the issue tracker, and the author's other projects. **Update** downloads the new `window-warden.exe` with its progress, verifies its signature and SHA-256 checksum, and swaps it in when you select **Restart now** or quit. Settings are kept. Nothing pops up, and a failed automatic check is simply retried later. A check reads one file from GitHub and sends no data about you.

Only one instance can run at a time. Launching it again restores the existing window from the tray.

If Window Warden stops unexpectedly while it has muted an application, it restores that application's sound the next time it starts.

## Build

```powershell
cargo build --release
```

The executable is written to `target\release\window-warden.exe`.

Interface strings are marked with `@tr` in `ui/*.slint`. Traditional Chinese translations live in `lang/zh-TW/LC_MESSAGES/window-warden.po` and are bundled into the executable. To list the strings, run:

```powershell
slint-tr-extractor --no-default-translation-context -o window-warden.pot ui/app.slint ui/about.slint ui/tray.slint
```

## License

Licensed under the [MIT License](LICENSE). Window Warden is a fork of [TKHuang/LockMeWindow](https://github.com/TKHuang/LockMeWindow) and a Rust reimplementation of [AutoCursorLock](https://github.com/James-LG/AutoCursorLock), both used under their MIT licenses.
