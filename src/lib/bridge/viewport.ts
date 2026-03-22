import { invoke } from "@tauri-apps/api/core";

export interface ViewportResult {
  content: string;
  start_line: number;
  end_line: number;
  total_lines: number;
}

export async function getViewport(
  path: string,
  startLine: number,
  endLine: number,
): Promise<ViewportResult> {
  return await invoke<ViewportResult>("get_viewport", {
    path,
    start_line: startLine,
    end_line: endLine,
  });
}

export async function getLineCount(path: string): Promise<number> {
  const result = await invoke<{ line_count: number }>("get_line_count", {
    path,
  });
  return result.line_count;
}

export async function gotoLine(
  path: string,
  line: number,
): Promise<ViewportResult> {
  return await invoke<ViewportResult>("goto_line", { path, line });
}
