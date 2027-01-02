import path from "node:path";
import {
  app,
  BrowserWindow,
  Tray,
  Menu,
  screen,
  ipcMain,
  nativeImage,
  shell,
} from "electron";
import { DesktopMotion } from "../motion/motion";
import { AUTOMATIC_NAP } from "../motion/motionCore";
import { rectFromWorkArea } from "../shared/math";
import { pressedMouseButtons } from "./input";
import { resourcesDir } from "./paths";
import { readSettings, settingsStore, type MonaSettings } from "./settings";

let catWindow: BrowserWindow | null = null;
let settingsWindow: BrowserWindow | null = null;
let tray: Tray | null = null;
const motion = new DesktopMotion();
let tickTimer: NodeJS.Timeout | null = null;
let lastClick = { mask: 0, at: 0 };

function createCatWindow(): void {
  const settings = readSettings();
  catWindow = new BrowserWindow({
    width: Math.round(settings.size),
    height: Math.round(settings.size),
    frame: false,
    transparent: true,
    resizable: false,
    skipTaskbar: true,
    show: false,
    hasShadow: false,
    alwaysOnTop: true,
    focusable: false,
    webPreferences: {
      preload: path.join(__dirname, "preloadCat.js"),
      contextIsolation: true,
      nodeIntegration: false,
      webSecurity: false,
    },
  });
  catWindow.setIgnoreMouseEvents(true, { forward: true });
  catWindow.loadFile(path.join(app.getAppPath(), "renderer", "cat.html"));
}

function createSettingsWindow(): void {
  if (settingsWindow) {
    settingsWindow.show();
    settingsWindow.focus();
    return;
  }
  settingsWindow = new BrowserWindow({
    width: 420,
    height: 520,
    title: "Mona",
    resizable: false,
    webPreferences: {
      preload: path.join(__dirname, "preloadSettings.js"),
      contextIsolation: true,
      nodeIntegration: false,
    },
  });
  settingsWindow.loadFile(path.join(app.getAppPath(), "renderer", "settings.html"));
  settingsWindow.on("closed", () => {
    settingsWindow = null;
  });
}

function buildTrayMenu(): Menu {
  const settings = readSettings();
  return Menu.buildFromTemplate([
    {
      label: settings.enabled ? "Hide Mona" : "Show Mona",
      click: () => {
        settingsStore.set("enabled", !readSettings().enabled);
        syncVisibility();
      },
    },
    {
      label: "Open Settings",
      click: () => createSettingsWindow(),
    },
    { type: "separator" },
    {
      label: "Go to Bed",
      click: () => motion.rest(),
    },
    {
      label: "Wake Up",
      click: () => motion.recall(),
    },
    { type: "separator" },
    {
      label: "Quit Mona",
      click: () => app.quit(),
    },
  ]);
}

function syncVisibility(): void {
  const settings = readSettings();
  motion.setNapDelay(settings.nap === AUTOMATIC_NAP ? AUTOMATIC_NAP : settings.nap);
  if (!settings.enabled) {
    stopTick();
    catWindow?.hide();
  } else {
    startTick();
    if (!catWindow) createCatWindow();
    catWindow?.showInactive();
  }
  tray?.setContextMenu(buildTrayMenu());
}

function startTick(): void {
  if (tickTimer) return;
  tickTimer = setInterval(tick, 1000 / 60);
}

function stopTick(): void {
  if (tickTimer) clearInterval(tickTimer);
  tickTimer = null;
}

function tick(): void {
  const settings = readSettings();
  if (!settings.enabled || !catWindow) return;

  const cursor = screen.getCursorScreenPoint();
  const display = screen.getDisplayNearestPoint(cursor);
  const bounds = rectFromWorkArea(display.workArea);
  const now = performance.now() / 1000;
  const mask = pressedMouseButtons();

  if (mask !== lastClick.mask) {
    if (mask & 1 && !(lastClick.mask & 1)) motion.click(cursor, now);
    if (mask & 2 && !(lastClick.mask & 2)) motion.trigger("right", now, 0.42);
    if (mask & 4 && !(lastClick.mask & 4)) motion.trigger("both", now, 0.53);
    lastClick = { mask, at: now };
  }

  const { center, moment } = motion.update(now, cursor, bounds, settings.size, mask, settings.autoRest);

  const size = settings.size;
  const x = Math.round(center.x - size / 2);
  const y = Math.round(center.y - size / 2);
  const boundsCat = { x, y, width: size, height: size };

  if (catWindow) {
    const current = catWindow.getBounds();
    if (
      current.x !== boundsCat.x ||
      current.y !== boundsCat.y ||
      current.width !== boundsCat.width ||
      current.height !== boundsCat.height
    ) {
      catWindow.setBounds(boundsCat, false);
    }
    catWindow.webContents.send("frame", {
      moment,
      cursor: { x: cursor.x - x, y: cursor.y - y },
      resourcesDir: resourcesDir(),
    });
  }
}

function trayIcon(): Electron.NativeImage {
  const iconPath = path.join(app.getAppPath(), "assets", "icon.png");
  return nativeImage.createFromPath(iconPath).resize({ width: 16, height: 16 });
}

app.whenReady().then(() => {
  if (process.platform === "win32") app.setAppUserModelId("com.mona.windows");

  tray = new Tray(trayIcon());
  tray.setToolTip("Mona");
  tray.setContextMenu(buildTrayMenu());
  tray.on("click", () => createSettingsWindow());

  ipcMain.handle("settings:read", () => readSettings());
  ipcMain.handle("settings:write", (_e, patch: Partial<MonaSettings>) => {
    for (const [k, v] of Object.entries(patch)) {
      settingsStore.set(k as keyof MonaSettings, v as never);
    }
    syncVisibility();
    return readSettings();
  });
  ipcMain.handle("app:openReadme", () => {
    shell.openExternal("https://github.com/amrsorne/Luna-windows#install-on-windows");
  });

  createCatWindow();
  syncVisibility();
});

app.on("window-all-closed", () => {
  // Keep Mona alive in the tray when settings is closed.
});

app.on("before-quit", () => {
  stopTick();
});