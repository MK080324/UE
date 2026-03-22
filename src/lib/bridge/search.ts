import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface SearchMatch {
  line: number;
  col_start: number;
  col_end: number;
  text: string;
}

export interface SearchResultsPayload {
  request_id: string;
  matches: SearchMatch[];
  is_final: boolean;
  total_matches: number;
}

export interface ReplaceAllResult {
  count: number;
  total_lines: number;
}

export async function searchFile(
  path: string,
  query: string,
  isRegex: boolean,
  caseSensitive: boolean,
): Promise<string> {
  const result = await invoke<{ request_id: string }>("search_file", {
    path,
    query,
    is_regex: isRegex,
    case_sensitive: caseSensitive,
  });
  return result.request_id;
}

export async function cancelSearch(requestId: string): Promise<boolean> {
  const result = await invoke<{ success: boolean }>("cancel_search", {
    request_id: requestId,
  });
  return result.success;
}

export async function replaceAll(
  path: string,
  query: string,
  replacement: string,
  isRegex: boolean,
  caseSensitive: boolean,
): Promise<ReplaceAllResult> {
  return await invoke<ReplaceAllResult>("replace_all", {
    path,
    query,
    replacement,
    is_regex: isRegex,
    case_sensitive: caseSensitive,
  });
}

export function listenSearchResults(
  callback: (payload: SearchResultsPayload) => void,
): Promise<UnlistenFn> {
  return listen<SearchResultsPayload>("search-results", (event) => {
    callback(event.payload);
  });
}
