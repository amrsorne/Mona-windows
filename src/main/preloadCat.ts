import { contextBridge, ipcRenderer } from "electron";

contextBridge.exposeInMainWorld("monaCat", {
  onFrame(cb: (payload: unknown) => void): void {
    ipcRenderer.on("frame", (_e, data) => cb(data));
  },
});