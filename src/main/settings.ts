import Store from "electron-store";

export type MonaSettings = {
  title: string;
  size: number;
  enabled: boolean;
  voice: boolean;
  nap: number;
  autoRest: boolean;
  bedOnLeft: boolean;
};

const defaults: MonaSettings = {
  title: "Mona",
  size: 78,
  enabled: true,
  voice: true,
  nap: -1,
  autoRest: true,
  bedOnLeft: false,
};

export const settingsStore = new Store<MonaSettings>({
  name: "mona-settings",
  defaults,
});

export function readSettings(): MonaSettings {
  const raw = settingsStore.store;
  return {
    ...defaults,
    ...raw,
    size: Math.min(128, Math.max(42, raw.size ?? defaults.size)),
  };
}