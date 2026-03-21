import { writable } from "svelte/store";

export interface Settings {
  fontSize: number;
  fontFamily: string;
  tabSize: number;
  wordWrap: boolean;
  autoSaveInterval: number;
  theme: string;
}

const defaultSettings: Settings = {
  fontSize: 13,
  fontFamily:
    '"SF Mono", "Fira Code", "JetBrains Mono", Menlo, Monaco, monospace',
  tabSize: 2,
  wordWrap: true,
  autoSaveInterval: 30000,
  theme: "catppuccin-mocha",
};

function createSettingsStore() {
  const { subscribe, set, update } = writable<Settings>(defaultSettings);

  return {
    subscribe,
    set,
    update,
    reset: () => set(defaultSettings),
  };
}

export const settingsStore = createSettingsStore();
