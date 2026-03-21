import { writable } from "svelte/store";

export interface CursorPosition {
  line: number;
  column: number;
}

export interface EditorState {
  cursor: CursorPosition;
  selection: { from: number; to: number } | null;
  totalLines: number;
}

function createEditorStore() {
  const cursor = writable<CursorPosition>({ line: 1, column: 1 });
  const totalLines = writable<number>(0);

  function updateCursor(line: number, column: number): void {
    cursor.set({ line, column });
  }

  function setTotalLines(count: number): void {
    totalLines.set(count);
  }

  return {
    cursor,
    totalLines,
    updateCursor,
    setTotalLines,
  };
}

export const editorStore = createEditorStore();
