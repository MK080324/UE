import { writable, derived, get } from "svelte/store";

export interface OpenFile {
  path: string;
  name: string;
  content: string;
  language: string;
  encoding: string;
  modified: boolean;
  mode: "standard" | "large";
  fileSize?: number;
  totalLines?: number;
  viewportStart?: number;
  viewportEnd?: number;
  isRemote?: boolean;
  connectionId?: string;
  remotePath?: string;
}

function createFilesStore() {
  const openFiles = writable<OpenFile[]>([]);
  const activeFilePath = writable<string | null>(null);

  const activeFile = derived(
    [openFiles, activeFilePath],
    ([$openFiles, $activeFilePath]) =>
      $openFiles.find((f) => f.path === $activeFilePath) ?? null,
  );

  function addFile(file: OpenFile): void {
    const existing = get(openFiles).find((f) => f.path === file.path);
    if (existing) {
      activeFilePath.set(file.path);
      return;
    }
    openFiles.update((files) => [...files, file]);
    activeFilePath.set(file.path);
  }

  function closeFile(path: string): void {
    openFiles.update((files) => {
      const idx = files.findIndex((f) => f.path === path);
      if (idx === -1) return files;
      const newFiles = files.filter((f) => f.path !== path);
      const currentActive = get(activeFilePath);
      if (currentActive === path) {
        if (newFiles.length > 0) {
          const newIdx = Math.min(idx, newFiles.length - 1);
          activeFilePath.set(newFiles[newIdx].path);
        } else {
          activeFilePath.set(null);
        }
      }
      return newFiles;
    });
  }

  function setActive(path: string): void {
    activeFilePath.set(path);
  }

  function markModified(path: string, modified: boolean): void {
    openFiles.update((files) =>
      files.map((f) => (f.path === path ? { ...f, modified } : f)),
    );
  }

  function updateContent(path: string, content: string): void {
    openFiles.update((files) =>
      files.map((f) => (f.path === path ? { ...f, content } : f)),
    );
  }

  return {
    openFiles,
    activeFilePath,
    activeFile,
    addFile,
    closeFile,
    setActive,
    markModified,
    updateContent,
  };
}

export const filesStore = createFilesStore();
