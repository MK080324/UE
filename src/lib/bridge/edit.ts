import { invoke } from "@tauri-apps/api/core";

export interface Edit {
  from: number;
  to: number;
  insert: string;
}

export interface EditBridge {
  pushEdits(edits: Edit[]): void;
  flush(): Promise<void>;
  destroy(): void;
}

const DEBOUNCE_MS = 50;

export function createEditBridge(path: string): EditBridge {
  let pending: Edit[] = [];
  let timer: ReturnType<typeof setTimeout> | null = null;

  async function flush(): Promise<void> {
    if (pending.length === 0) return;
    const edits = pending;
    pending = [];
    try {
      await invoke("apply_edits", { path, edits });
    } catch (e) {
      console.error("[EditBridge] apply_edits failed:", e);
    }
  }

  function scheduleFlush(): void {
    if (timer !== null) clearTimeout(timer);
    timer = setTimeout(() => {
      timer = null;
      flush();
    }, DEBOUNCE_MS);
  }

  function pushEdits(edits: Edit[]): void {
    pending.push(...edits);
    scheduleFlush();
  }

  function destroy(): void {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
    flush();
  }

  return { pushEdits, flush, destroy };
}
