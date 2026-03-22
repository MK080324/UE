import { writable, get } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";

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
  const store = writable<Settings>(defaultSettings);

  async function loadFromRust(): Promise<void> {
    try {
      const result = await invoke<{ settings: Record<string, unknown> }>(
        "load_settings",
      );
      if (result.settings) {
        store.update((s) => ({
          ...s,
          ...(result.settings as Partial<Settings>),
        }));
      }
    } catch {
      // Use defaults on first run or error
    }
  }

  async function saveToRust(): Promise<void> {
    try {
      await invoke("save_settings", { settings: get(store) });
    } catch (e) {
      console.error("[Settings] Save failed:", e);
    }
  }

  return {
    subscribe: store.subscribe,
    set: store.set,
    update: store.update,
    reset: () => store.set(defaultSettings),
    loadFromRust,
    saveToRust,
  };
}

export const settingsStore = createSettingsStore();
