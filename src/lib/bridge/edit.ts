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

export function createEditBridge(
  path: string,
  getViewportStart?: () => number,
): EditBridge {
  let pending: Edit[] = [];
  let timer: ReturnType<typeof setTimeout> | null = null;

  async function flush(): Promise<void> {
    if (pending.length === 0) return;
    const edits = pending;
    pending = [];
    try {
      const params: Record<string, unknown> = { path, edits };
      if (getViewportStart) {
        params.viewport_start = getViewportStart();
      }
      await invoke("apply_edits", params);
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

export interface UndoRedoResult {
  success: boolean;
  content: string;
  start_line: number;
  end_line: number;
  total_lines: number;
}

export async function undo(path: string): Promise<UndoRedoResult> {
  return await invoke<UndoRedoResult>("undo", { path });
}

export async function redo(path: string): Promise<UndoRedoResult> {
  return await invoke<UndoRedoResult>("redo", { path });
}

export interface FileChangedPayload {
  path: string;
  window_id: string;
  changes: Edit[];
}
