# Luna for Windows

**Luna** is a small desktop cat that chases your cursor, enjoys a gentle scratch, and naps when she is tired. This repository is the **Windows port** of [**Mona**](https://github.com/himself65/Mona) for macOS by Zeyu Zhang ([@himself65](https://github.com/himself65)). Luna keeps Mona's sprites and behavior; the Windows build uses the **Luna** name and icon.

![Luna on desktop](docs/Mona.gif)

**Windows 10 or later** · 64-bit · One portable file, about 12 MB

## Install on Windows

These steps are written for people who do not code. You only need to download one file.

1. Open **https://github.com/amrsorne/Luna-windows/releases**
2. Click the newest release at the top.
3. Under **Assets**, download **`Luna-6.1.1.exe`** (or the newest `Luna-*.exe` on the latest release) (one single file, no installer, no setup wizard).
4. Move it anywhere you like, for example your Desktop or a `Tools` folder. It does not matter where.
5. Double-click it.
6. If Windows shows **"Windows protected your PC"**: click **More info**, then **Run anyway**. This appears because the file is new and not signed, which is normal for small indie apps.
7. Luna appears on your desktop and starts following your mouse.

To control her, find the **Luna icon near the clock** (bottom-right of the taskbar). You may need to click the small **^** arrow to see hidden icons. **Left-click or right-click** the icon for the menu.

To stop her, choose **Quit Luna** from that menu. To have her start with Windows, press `Win + R`, type `shell:startup`, press Enter, and drop a shortcut to `Luna.exe` into the folder that opens.

## Tray menu

| Menu item | What it does |
| --- | --- |
| **Hide / Show Luna** | Turn the cat on or off without quitting |
| **Go to Bed** | She walks to her bed and settles down |
| **Wake Up** | Call her back from bed |
| **Size 56 / 78 / 100 / 128 px** | How big she is on screen |
| **Nap: Automatic / Never / 30 seconds / 2 minutes** | How soon she naps when you stop moving |
| **Show on: All monitors** | Follow your mouse on any display |
| **Show on: Monitor 1, 2, …** | Only appear on that display; hidden when the pointer is elsewhere (handy for gaming on another screen) |
| **Rest in bed when tired** | Let her walk to bed on her own when her energy runs low |
| **Bed on left side** | Put her bed in the bottom-left instead of bottom-right |
| **About Luna & credits** | Mona's upstream authors and links |
| **Quit Luna** | Close the app |

Settings are saved to `%APPDATA%\Luna\settings.ini`. If you upgraded from an older **Mona** build, your previous `%APPDATA%\Mona\settings.ini` is read once and copied into the Luna folder.

## Play

- **Follow the mouse.** Move the pointer and she chases it, then settles when you pause. She keeps a little personal space instead of standing on the cursor.
- **Pet her.** Move the pointer slowly onto her and stroke back and forth without clicking. Keep going after she has had enough and she walks away.
- **Click.** Clicks near her get a paw swipe or a pounce.
- **Let her rest.** After a quiet moment she sits, then naps. When her energy runs low she walks to her bed. Move the pointer over the bed, or use **Wake Up**, to call her back.

She is click-through: clicking her passes the click to whatever is underneath, so she never gets in your way.

## What is inside

The app is a native Win32 program written in Rust. There is no browser engine and no background service.

| Piece | How it works |
| --- | --- |
| Cat window | A layered window updated with `UpdateLayeredWindow`, so Windows composites one premultiplied bitmap per frame |
| Animation | The original Mona sprite sheets, decoded once per pose at display size and cached within a 6 MB budget |
| Behavior | The pursuit, gait, petting, and rest logic from `Motion.swift`, ported to Rust |
| Input | `GetCursorPos` and `GetAsyncKeyState` polling, no hooks and no injected events |
| Frame pacing | A high-resolution waitable timer that drops to 15 FPS when she settles and 8 FPS when she sleeps, and skips the compositor entirely when the frame has not changed |

Features that are macOS-only and not in this port: the Metal live rig, Accessibility-based UI reactions, the treat and yarn studio, the trick gesture map, and Mona Across Macs.

## Build from source

You need [Rust](https://rustup.rs). On Windows, Rust also needs a linker: either the **MSVC build tools** ("Desktop development with C++") or the bundled GNU toolchain (`rustup default stable-x86_64-pc-windows-gnu`).

```powershell
cd native
cargo run --release --bin luna
```

The release binary is `native/target/release/luna.exe` and needs no other files: the sprite sheets are compiled into it.

If you change the artwork in `assets/resources`, re-bake the display-size sheets first:

```powershell
cd native
cargo run --release --bin bake -- ../assets/resources ../assets/sheets
```

## Publishing a release (repo owner)

Releases are automated. Push a version tag and GitHub Actions builds and attaches the portable `.exe`:

```powershell
git tag v6.1.0
git push origin v6.1.0
```

The workflow lives in [.github/workflows/release.yml](.github/workflows/release.yml).

## Privacy

Luna runs on your PC. She reads the pointer position and mouse button state to animate and react. She does not record your screen, your keystrokes, your microphone, or anything you type. Nothing is sent anywhere.

## Troubleshooting

| Problem | Try this |
| --- | --- |
| I do not see Luna | Click the **^** arrow near the clock, find the Luna icon, choose **Show Luna** |
| SmartScreen blocked the file | **More info** → **Run anyway**, or build from source |
| She is too big or small | Tray icon → **Size** |
| She walked off and will not come back | Tray icon → **Wake Up** |
| She naps too quickly | Tray icon → **Nap: Never** |
| Game on one monitor, cat on another | Tray icon → **Show on: Monitor …** |
| Antivirus quarantined the app | Restore it, or build locally with `cargo build --release` |

## History

An earlier version of this port was built with Electron (version 5.0.1, a 150 MB download). It is kept in this repository under `src/` and `renderer/` for reference. Version 6 replaces it with the native Rust app, which is about 12x smaller and uses a fraction of the CPU and memory.

## Credits and license

- Original **Mona** for macOS: [himself65/Mona](https://github.com/himself65/Mona) by Zeyu Zhang ([@himself65](https://github.com/himself65))
- Animation inspiration: [Cat cursor](https://cat-cursor-xi.vercel.app/#sheet) by Bitan Paul ([@bitan_builds](https://x.com/bitan_builds/status/2136065279038029899))
- Windows port **Luna**: [amrsorne/Luna-windows](https://github.com/amrsorne/Luna-windows) · [GitLab (Ambik-Luna)](https://gitlab.com/ameersorne/ideas/ambik-luna/luna)

This port is released under the MIT License (`LICENSE`). Mona's graphics and sounds come from the upstream Mona project; please respect the original author's terms when redistributing them.