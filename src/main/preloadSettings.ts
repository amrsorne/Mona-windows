import { contextBridge, ipcRenderer } from "electron";

contextBridge.exposeInMainWorld("monaSettings", {
  read(): Promise<unknown> {
    return ipcRenderer.invoke("settings:read");
  },
  write(patch: Record<string, unknown>): Promise<unknown> {
    return ipcRenderer.invoke("settings:write", patch);
  },
  openHelp(): Promise<void> {
    return ipcRenderer.invoke("app:openReadme");
  },
});