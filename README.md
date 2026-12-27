# Mona for Windows

Mona is a small desktop cat that chases your cursor, enjoys a gentle scratch, and takes naps when she is tired. This repository is a **Windows port** of the macOS app [Mona](https://github.com/himself65/Mona) by Zeyu Zhang ([@himself65](https://github.com/himself65)).

![Mona on desktop](docs/Mona.gif)

**Windows 10 or later** · 64-bit · Sprite animations and assets from the original project

## What works on Windows

- Transparent, click-through cat on your desktop (clicks go to the apps underneath)
- Cursor chasing with the same pursuit feel as the Mac version (sprite atlas renderer)
- Gentle petting detection (slow strokes near her head, cheek, or back)
- Nap and bed rest from the tray menu
- Settings for name, size, visibility, and nap timing
- System tray control (near the clock)

Some macOS-only features are not in this port yet: Metal rig rendering, menu-bar icon style UI, Accessibility-based UI reactions, scroll-wheel flourishes, treat/yarn studio, multi-Mac handoff, and the full trick gesture map. The Windows build uses the bundled sprite sheets (the same fallback the Mac app uses without Metal).

## Install on Windows

These steps are written for people who do not code. You only need to download and open a file.

### Option A: Download a ready-made app (recommended)

1. Open your web browser and go to: **https://github.com/amrsorne/Mona-windows/releases**
2. Click the latest release (the newest title at the top).
3. Under **Assets**, download the portable **`Mona X.Y.Z.exe`** (numbers match the release version). If an installer is also listed, you can use that for a Start menu shortcut.
4. If Windows shows **“Windows protected your PC”** (SmartScreen):
   - Click **More info**
   - Then click **Run anyway**
   This appears because the app is new and not yet widely installed; it is normal for indie downloads.
5. Double-click the file you downloaded. If you used the installer, follow the short setup wizard. If you used the portable `.exe`, Mona starts immediately.
6. Look at the **bottom-right of your taskbar**, near the clock. You may need to click the **^** arrow to see hidden icons. You should see **Mona**.
7. Mona appears on your desktop right away. You can close any empty window; she keeps running from the tray.

### Option B: Build from source (optional)

For developers with Node.js installed:

```powershell
cd Mona-windows
npm install
npm run start
```

To produce a Windows installer:

```powershell
npm run dist
```

Output appears in the `release` folder.

## How to use Mona

### Tray menu

Right-click the **Mona** icon near the clock (or click it once to open settings):

| Menu item | What it does |
| --- | --- |
| **Hide / Show Mona** | Turn the cat on or off |
| **Open Settings** | Change her name and size |
| **Go to Bed** | She walks to her bed for a rest |
| **Wake Up** | Call her back from bed |
| **Quit Mona** | Fully exit the app |

### Play

- **Follow the mouse.** Move the pointer and she will chase it, then settle when you pause.
- **Pet her.** Move the pointer slowly onto her and stroke back and forth without clicking. Stop if she seems annoyed and give her space.
- **Click near her.** Short clicks can trigger paw poses (experimental on Windows).
- **Let her nap.** After quiet time she may sit or sleep. Use **Go to Bed** anytime from the tray.

## Privacy

Mona runs on your PC. She reads pointer position and mouse button state to animate and react. She does not record your screen, keyboard text, or microphone. Settings are stored locally in your user profile (Electron `electron-store`).

## Credits and license

- Original **Mona** concept and artwork pipeline: [himself65/Mona](https://github.com/himself65/Mona)
- Animation inspiration: [Cat cursor](https://cat-cursor-xi.vercel.app/#sheet) by Bitan Paul ([@bitan_builds](https://x.com/bitan_builds/status/2136065279038029899))
- Windows port: [amrsorne/Mona-windows](https://github.com/amrsorne/Mona-windows)

This port is released under the MIT License (`LICENSE`). Mona’s graphics and sounds remain part of the upstream Mona project; please respect the original author’s terms when redistributing assets.

## Publishing a release (repo owner)

Releases are **automated** when you push a version tag. You do not need to run `electron-builder` on your PC unless you want to test locally.

1. Bump `"version"` in `package.json` (for example `5.0.2`).
2. Commit and push to `main`.
3. Create and push a matching tag (the `v` prefix is required):

   ```powershell
   git tag v5.0.2
   git push origin v5.0.2
   ```

4. GitHub Actions (`.github/workflows/release.yml`) builds the Windows portable `.exe` and attaches it to a new [GitHub Release](https://github.com/amrsorne/Mona-windows/releases).

To smoke-test before tagging: `npm run pack` (output in `release/`).

## Troubleshooting

| Problem | Try this |
| --- | --- |
| I do not see Mona | Tray **^** menu → confirm the Mona icon is there → **Show Mona** |
| SmartScreen blocked the file | **More info** → **Run anyway**, or build from source |
| She is too big or small | Tray → **Open Settings** → adjust **Size** → **Save** |
| Antivirus quarantined the app | Restore from quarantine or build locally with `npm run dist` |

If something else fails, open an issue on GitHub with your Windows version and what you saw on screen.