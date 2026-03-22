import { openFile } from "../bridge/file";
import { remoteOpenFile } from "../bridge/remote";
import { filesStore } from "../stores/files";

export async function openFileAndAdd(path: string): Promise<void> {
  const result = await openFile(path);
  const name = path.split("/").pop() ?? path;

  filesStore.addFile({
    path,
    name,
    content: result.content,
    language: result.language,
    encoding: result.encoding,
    modified: false,
    mode: result.mode,
    fileSize: result.file_size,
    totalLines: result.line_count,
    viewportStart: result.viewport_start,
    viewportEnd: result.viewport_end,
  });
}

export async function openRemoteFileAndAdd(
  connectionId: string,
  remotePath: string,
): Promise<void> {
  const result = await remoteOpenFile(connectionId, remotePath);
  const name = remotePath.split("/").pop() ?? remotePath;

  filesStore.addFile({
    path: result.content ? `remote://${connectionId}${remotePath}` : remotePath,
    name,
    content: result.content,
    language: result.language,
    encoding: result.encoding,
    modified: false,
    mode: result.mode,
    fileSize: result.file_size,
    totalLines: result.line_count,
    viewportStart: result.viewport_start,
    viewportEnd: result.viewport_end,
    isRemote: true,
    connectionId,
    remotePath,
  });
}
