import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { OpenFileResult } from "./file";

export interface RemoteAuth {
  type: "password" | "key";
  password?: string;
  key_path?: string;
}

export interface RemoteConnectResult {
  connection_id: string;
  success: boolean;
}

export interface RemoteDirEntry {
  name: string;
  path: string;
  is_dir: boolean;
  size: number | null;
}

export interface RemoteOpenFileResult extends OpenFileResult {
  is_remote: true;
  connection_id: string;
}

export interface RemoteStatusPayload {
  connection_id: string;
  status: "connected" | "disconnected" | "reconnecting" | "error";
  message?: string;
}

export interface SavedConnection {
  host: string;
  port: number;
  username: string;
  name: string;
}

export async function remoteConnect(
  host: string,
  port: number,
  username: string,
  auth: RemoteAuth,
): Promise<RemoteConnectResult> {
  return await invoke<RemoteConnectResult>("remote_connect", {
    host,
    port,
    username,
    auth,
  });
}

export async function remoteDisconnect(
  connectionId: string,
): Promise<{ success: boolean }> {
  return await invoke<{ success: boolean }>("remote_disconnect", {
    connection_id: connectionId,
  });
}

export async function remoteListDirectory(
  connectionId: string,
  path: string,
): Promise<RemoteDirEntry[]> {
  const result = await invoke<{ entries: RemoteDirEntry[] }>(
    "remote_list_directory",
    { connection_id: connectionId, path },
  );
  return result.entries;
}

export async function remoteOpenFile(
  connectionId: string,
  remotePath: string,
): Promise<RemoteOpenFileResult> {
  return await invoke<RemoteOpenFileResult>("remote_open_file", {
    connection_id: connectionId,
    remote_path: remotePath,
  });
}

export async function remoteSaveFile(
  connectionId: string,
  remotePath: string,
  localCachePath: string,
): Promise<{ success: boolean }> {
  return await invoke<{ success: boolean }>("remote_save_file", {
    connection_id: connectionId,
    remote_path: remotePath,
    local_cache_path: localCachePath,
  });
}

export async function listSavedConnections(): Promise<SavedConnection[]> {
  const result = await invoke<{ connections: SavedConnection[] }>(
    "list_saved_connections",
  );
  return result.connections;
}

export function listenRemoteStatus(
  callback: (payload: RemoteStatusPayload) => void,
): Promise<UnlistenFn> {
  return listen<RemoteStatusPayload>("remote-status", (event) => {
    callback(event.payload);
  });
}
