import path from "node:path";
import { app } from "electron";

/** Folder with sprite sheets (dev vs packaged). */
export function resourcesDir(): string {
  if (app.isPackaged) {
    return path.join(process.resourcesPath, "resources");
  }
  return path.join(app.getAppPath(), "assets", "resources");
}