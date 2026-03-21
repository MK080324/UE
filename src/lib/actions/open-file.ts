import { openFile } from "../bridge/file";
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
  });
}
