# BC Portrait

Shows your Bondage Club character on the desktop as a live overlay: borderless, transparent, draggable, and controlled from the menu bar / tray (no dock or taskbar icon).

```
BC page ── Tampermonkey userscript ──ws://127.0.0.1:47321──► Tauri app ──► overlay window
```

| Package | What |
|---|---|
| `apps/desktop` | Tauri 2 app: WebSocket server, tray menu, overlay window |
| `packages/userscript` | Userscript (TS, rolldown, vitest): hooks `CharacterAppearanceBuildCanvas`, sends the player's canvas as PNG |

## Installation

You need the desktop app and the userscript, both on the same computer.

### 1. Desktop app

Download from the [latest release](https://github.com/speculariso-o/BC-Portrait/releases/latest). The app is not code-signed, so your OS warns you the first time.

- **macOS** (`.dmg`, Apple Silicon and Intel): open it and drag **BC Portrait** to Applications. If macOS says the app is damaged or can't be verified, run this once, then open it again:

  ```sh
  xattr -cr "/Applications/BC Portrait.app"
  ```

- **Windows** (`-setup.exe`): run the installer. If SmartScreen appears, click **More info → Run anyway**.

The app has no dock or taskbar icon. Look for it in the menu bar / tray.

### 2. Userscript

1. Install [Tampermonkey](https://www.tampermonkey.net/) in your browser. On Chrome and Edge, also follow its [instructions to allow user scripts](https://www.tampermonkey.net/faq.php#Q209).
2. Open <https://speculariso-o.github.io/BC-Portrait/bc-portrait.user.js> and click **Install**.
3. Start the desktop app, then load or refresh Bondage Club and log in. Your character appears in the overlay.

The userscript updates itself on each page load. If nothing shows up, type `/portrait` in BC chat to see the connection state.

## Development

```sh
pnpm install
pnpm -C packages/userscript dev     # watch-build + serve dist/ on http://localhost:8090
pnpm dev                            # run the app
```

Open http://localhost:8090/bc-portrait.user.js and install it in Tampermonkey (one time). It is a small loader that injects `bc-portrait.js` from that URL on every page load. After a rebuild, refresh BC; there's no need to reinstall. The overlay updates whenever your character changes.

To host the bundle elsewhere, build with the URL baked into the loader. Then upload `dist/bc-portrait.js` and install that `dist/bc-portrait.user.js`:

```sh
BASE_URL=https://example.com/bc-portrait/ pnpm -C packages/userscript build
```

## Release build

```sh
cargo xtask build                            # current OS (same as `pnpm build`)
cargo xtask build --platform macos           # universal .app + .dmg (Apple Silicon + Intel)
cargo xtask build --platform windows         # NSIS installer
cargo xtask build --platform macos,windows
```

This builds the userscript, then the app installers, and collects everything shippable in `dist/`: the `.dmg`, the `-setup.exe` and the userscript files. On macOS the Windows build cross-compiles with mingw-w64 and NSIS (`brew install mingw-w64 nsis`). Set `BASE_URL` to bake a hosted bundle URL into the loader.

## CI and releases

GitHub Actions (`.github/workflows/build.yml`):

| Trigger | What runs |
|---|---|
| Every push and PR | **check**: commitlint, typecheck, plugin tests. **rust** (Linux): clippy, Rust tests. |
| Push to `main` (including merges) | Also **pages**: deploys the userscript to GitHub Pages. |
| `v*` tag | Also **desktop**: macOS and Windows installers, then a GitHub Release with them. |
| Manual "Run workflow" button | Also **desktop**: installers as downloadable artifacts. No Release. |

Users install the loader from `https://<owner>.github.io/<repo>/bc-portrait.user.js`, and it loads the bundle from the same site. To set up Pages once, go to repo **Settings → Pages → Source** and choose **GitHub Actions**.

## Usage

- **Overlay:** drag it to move it. Scroll the mouse wheel or trackpad to resize it.
- **Tray menu:**
  - Always on top / Always on bottom: keep the window above or below other windows.
  - Click-through: clicks pass through the overlay.
  - Show/Hide: show or hide the overlay.
  - Settings / Info…: the Settings tab sets the listen address; the Info tab shows the version, whether listening works, connected tabs and the last frame time.
  - Quit: exit the app.
- **Game side:** set the address and fps in **Preferences → Extensions → BC Portrait** (applied when you leave the page). Or type `/portrait` in BC chat to see the connection state, `/portrait host:port` to change the address the userscript connects to, or `/portrait fps N` (1–30, default 5) to change how often the portrait can update. Both are saved in localStorage.
- **Background tabs:** the portrait keeps animating while the game tab is hidden, at the same rate.
- **Reconnecting:** while the app isn't running, the userscript retries after 3 s, then less and less often, up to once a minute. Focusing the game tab retries at once. The browser logs each failed try in the console; that is harmless.
- **Language:** English, 繁體中文, 简体中文, Français and Русский, detected automatically; anything else shows English. The desktop app follows the OS language (restart it after a change), the userscript follows the language chosen in the game.
- **Several accounts or tabs:** the overlay shows the tab you focused last, and switching to another tab switches the overlay. Until any tab has been focused, every tab's portrait is shown.
- **Defaults:** both sides use `127.0.0.1:47321`. App config is stored in the OS app-config dir as `config.json`.

## Limits

- A non-loopback `ws://` host is blocked as mixed content on the https game page. A remote host needs `wss://` with a trusted certificate.
- Newer Chrome may ask once for "local network access". Allow it.
- At the default 5 fps, a few fast animations (fuck machine, futuristic crate, lucky wheel, bar stool) look choppy. A higher `/portrait fps` smooths them, but every frame is a PNG encode on the game thread.
- A frozen or discarded tab (e.g. Chrome Memory Saver) stops updating.

## License

[MIT](LICENSE)
