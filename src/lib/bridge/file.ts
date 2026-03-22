import { invoke } from "@tauri-apps/api/core";

export interface OpenFileResult {
  content: string;
  language: string;
  encoding: string;
  file_size: number;
  line_count: number;
  mode: "standard" | "large";
  viewport_start?: number;
  viewport_end?: number;
}

export interface DirEntry {
  name: string;
  path: string;
  is_dir: boolean;
  size: number | null;
}

export interface ListDirectoryResult {
  entries: DirEntry[];
}

export async function openFile(path: string): Promise<OpenFileResult> {
  return await invoke<OpenFileResult>("open_file", { path });
}

export async function saveFile(path: string, content: string): Promise<void> {
  await invoke("save_file", { path, content });
}

export async function listDirectory(path: string): Promise<DirEntry[]> {
  const result = await invoke<ListDirectoryResult>("list_directory", { path });
  return result.entries;
}

export async function createWindow(
  filePath?: string,
): Promise<{ window_id: string }> {
  return await invoke<{ window_id: string }>("create_window", {
    file_path: filePath ?? null,
  });
}

export interface SwapFileInfo {
  original_path: string;
  swap_path: string;
  modified_time: string;
}

export async function getSwapFiles(): Promise<SwapFileInfo[]> {
  const result = await invoke<{ files: SwapFileInfo[] }>("get_swap_files");
  return result.files;
}

export async function recoverSwapFile(
  swapPath: string,
): Promise<OpenFileResult> {
  return await invoke<OpenFileResult>("recover_swap_file", {
    swap_path: swapPath,
  });
}

export async function discardSwapFile(
  swapPath: string,
): Promise<{ success: boolean }> {
  return await invoke<{ success: boolean }>("discard_swap_file", {
    swap_path: swapPath,
  });
}
