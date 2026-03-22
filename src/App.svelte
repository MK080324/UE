<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import FileTree from "./lib/components/FileTree.svelte";
  import TabBar from "./lib/components/TabBar.svelte";
  import Editor from "./lib/components/Editor.svelte";
  import StatusBar from "./lib/components/StatusBar.svelte";
  import { filesStore, type OpenFile } from "./lib/stores/files";
  import { startPerfProbe, stopPerfProbe } from "./lib/perf-probe";
  import { open } from "@tauri-apps/plugin-dialog";
  import { openFileAndAdd } from "./lib/actions/open-file";

  let activeFile = $state<OpenFile | null>(null);
  let rootPath = $state<string | null>(null);
  let sidebarWidth = $state(220);
  let sidebarVisible = $state(true);

  filesStore.activeFile.subscribe((f) => {
    activeFile = f;
  });

  function handleGlobalKeydown(e: KeyboardEvent): void {
    if ((e.metaKey || e.ctrlKey) && e.key === "o") {
      e.preventDefault();
      openFileDialog();
    }
    if ((e.metaKey || e.ctrlKey) && e.key === "b") {
      e.preventDefault();
      sidebarVisible = !sidebarVisible;
    }
  }

  async function openFileDialog(): Promise<void> {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
      });
      if (selected) {
        const filePath = selected as string;
        if (!rootPath) {
          const parts = filePath.split("/");
          parts.pop();
          rootPath = parts.join("/");
        }
        await openFileAndAdd(filePath);
      }
    } catch (e) {
      console.error("[App] Open file failed:", e);
    }
  }

  onMount(() => {
    startPerfProbe();
    window.addEventListener("keydown", handleGlobalKeydown);
  });

  onDestroy(() => {
    stopPerfProbe();
    window.removeEventListener("keydown", handleGlobalKeydown);
  });
</script>

<main>
  {#if sidebarVisible}
  <div class="sidebar" style="width: {sidebarWidth}px">
    <div class="sidebar-header">
      <span class="sidebar-title">EXPLORER</span>
    </div>
    <FileTree {rootPath} />
  </div>
  {/if}
  <div class="editor-area">
    <TabBar />
    {#if activeFile}
      {#key activeFile.path}
        <Editor
          content={activeFile.content}
          language={activeFile.language}
          filePath={activeFile.path}
          mode={activeFile.mode}
          totalLines={activeFile.totalLines}
          viewportStart={activeFile.viewportStart}
          viewportEnd={activeFile.viewportEnd}
        />
      {/key}
    {:else}
      <div class="welcome">
        <h1>Ultimate Editor</h1>
        <p>High-performance code editor for large files</p>
        <button class="open-btn" onclick={openFileDialog}>
          Open File (Cmd+O)
        </button>
      </div>
    {/if}
    <StatusBar />
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen,
      Ubuntu, Cantarell, sans-serif;
    background-color: #1e1e2e;
    color: #cdd6f4;
    overflow: hidden;
    height: 100vh;
  }

  :global(#app) {
    height: 100vh;
    display: flex;
    flex-direction: column;
  }

  main {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  .sidebar {
    display: flex;
    flex-direction: column;
    background-color: #181825;
    border-right: 1px solid #313244;
    flex-shrink: 0;
    overflow: hidden;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    padding: 8px 12px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.5px;
    color: #6c7086;
    text-transform: uppercase;
    flex-shrink: 0;
  }

  .sidebar-title {
    user-select: none;
  }

  .editor-area {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: hidden;
  }

  .welcome {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
  }

  .welcome h1 {
    font-size: 2.5rem;
    font-weight: 700;
    margin-bottom: 0.5rem;
    background: linear-gradient(135deg, #89b4fa, #cba6f7);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .welcome p {
    font-size: 1.1rem;
    color: #6c7086;
    margin-bottom: 1.5rem;
  }

  .open-btn {
    padding: 8px 20px;
    background-color: #89b4fa;
    color: #1e1e2e;
    border: none;
    border-radius: 6px;
    font-size: 14px;
    font-weight: 500;
    cursor: pointer;
    transition: background-color 0.15s;
  }

  .open-btn:hover {
    background-color: #74c7ec;
  }
</style>
