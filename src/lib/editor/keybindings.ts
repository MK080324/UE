import { type KeyBinding } from "@codemirror/view";
import { saveFile } from "../bridge/file";
import { filesStore } from "../stores/files";
import { get } from "svelte/store";
import { open } from "@tauri-apps/plugin-dialog";

export async function handleSave(): Promise<boolean> {
  const active = get(filesStore.activeFile);
  if (!active) return false;
  try {
    await saveFile(active.path, active.content);
    filesStore.markModified(active.path, false);
  } catch (e) {
    console.error("[Keybindings] Save failed:", e);
  }
  return true;
}

export async function handleOpen(): Promise<boolean> {
  try {
    const selected = await open({
      multiple: false,
      directory: false,
    });
    if (selected) {
      const { openFileAndAdd } = await import("../actions/open-file");
      await openFileAndAdd(selected as string);
    }
  } catch (e) {
    console.error("[Keybindings] Open failed:", e);
  }
  return true;
}

export const appKeyBindings: KeyBinding[] = [
  {
    key: "Mod-s",
    run: () => {
      handleSave();
      return true;
    },
    preventDefault: true,
  },
];
