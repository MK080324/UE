<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import FileTree from "./lib/components/FileTree.svelte";
  import TabBar from "./lib/components/TabBar.svelte";
  import Editor from "./lib/components/Editor.svelte";
  import StatusBar from "./lib/components/StatusBar.svelte";
  import { filesStore, type OpenFile } from "./lib/stores/files";
  import { settingsStore, type Settings } from "./lib/stores/settings";
  import { startPerfProbe, stopPerfProbe } from "./lib/perf-probe";
  import { open } from "@tauri-apps/plugin-dialog";
  import { openFileAndAdd } from "./lib/actions/open-file";
  import {
    initTheme,
    switchTheme as switchThemeEngine,
  } from "./lib/theme/engine";
  import { themeList } from "./lib/theme/themes/index";

  let activeFile = $state<OpenFile | null>(null);
  let rootPath = $state<string | null>(null);
  let sidebarWidth = $state(220);
  let sidebarVisible = $state(true);

  // Theme picker state
  let showThemePicker = $state(false);
  let themePickerIndex = $state(0);
  let waitingForChord = $state(false);
  let chordTimeout: ReturnType<typeof setTimeout> | null = null;

  let currentSettings: Settings | undefined;
  settingsStore.subscribe((s) => {
    currentSettings = s;
  });

  filesStore.activeFile.subscribe((f) => {
    activeFile = f;
  });

  function handleGlobalKeydown(e: KeyboardEvent): void {
    // Theme picker keyboard navigation
    if (showThemePicker) {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        themePickerIndex = (themePickerIndex + 1) % themeList.length;
        return;
      }
      if (e.key === "ArrowUp") {
        e.preventDefault();
        themePickerIndex =
          (themePickerIndex - 1 + themeList.length) % themeList.length;
        return;
      }
      if (e.key === "Enter") {
        e.preventDefault();
        selectTheme(themeList[themePickerIndex].name);
        return;
      }
      if (e.key === "Escape") {
        e.preventDefault();
        showThemePicker = false;
        return;
      }
      return;
    }

    // Chord: Cmd+K → Cmd+T
    if (waitingForChord) {
      waitingForChord = false;
      if (chordTimeout) clearTimeout(chordTimeout);
      if ((e.metaKey || e.ctrlKey) && e.key === "t") {
        e.preventDefault();
        showThemePicker = true;
        themePickerIndex = 0;
        return;
      }
    }

    if ((e.metaKey || e.ctrlKey) && e.key === "k") {
      e.preventDefault();
      waitingForChord = true;
      chordTimeout = setTimeout(() => {
        waitingForChord = false;
      }, 1000);
      return;
    }

    if ((e.metaKey || e.ctrlKey) && e.key === "o") {
      e.preventDefault();
      openFileDialog();
    }
    if ((e.metaKey || e.ctrlKey) && e.key === "b") {
      e.preventDefault();
      sidebarVisible = !sidebarVisible;
    }
  }

  function selectTheme(name: string): void {
    showThemePicker = false;
    switchThemeEngine(name);
    settingsStore.update((s) => ({ ...s, theme: name }));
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
    initTheme(currentSettings?.theme);
    startPerfProbe();
    window.addEventListener("keydown", handleGlobalKeydown);
  });

  onDestroy(() => {
    if (chordTimeout) clearTimeout(chordTimeout);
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

{#if showThemePicker}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="theme-overlay"
    onclick={() => (showThemePicker = false)}
    onkeydown={() => {}}
  >
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="theme-picker" onclick={(e) => e.stopPropagation()}>
      <div class="theme-picker-header">Select Theme</div>
      {#each themeList as theme, i (theme.name)}
        <button
          class="theme-option"
          class:selected={i === themePickerIndex}
          onclick={() => selectTheme(theme.name)}
          onmouseenter={() => (themePickerIndex = i)}
        >
          {theme.displayName}
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen,
      Ubuntu, Cantarell, sans-serif;
    background-color: var(--ue-editor-background, #1e1e2e);
    color: var(--ue-editor-foreground, #cdd6f4);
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
    background-color: var(--ue-sideBar-background, #181825);
    border-right: 1px solid var(--ue-panel-border, #313244);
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
    color: var(--ue-sideBarSectionHeader-foreground, #6c7086);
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
    background: linear-gradient(
      135deg,
      var(--ue-focusBorder, #89b4fa),
      var(--ue-tok-keyword, #cba6f7)
    );
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
  }

  .welcome p {
    font-size: 1.1rem;
    color: var(--ue-sideBarSectionHeader-foreground, #6c7086);
    margin-bottom: 1.5rem;
  }

  .open-btn {
    padding: 8px 20px;
    background-color: var(--ue-button-background, #89b4fa);
    color: var(--ue-button-foreground, #1e1e2e);
    border: none;
    border-radius: 6px;
    font-size: 14px;
    font-weight: 500;
    cursor: pointer;
    transition: filter 0.15s;
  }

  .open-btn:hover {
    filter: brightness(1.15);
  }

  /* Theme picker overlay */
  .theme-overlay {
    position: fixed;
    inset: 0;
    background-color: rgba(0, 0, 0, 0.4);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 80px;
    z-index: 1000;
  }

  .theme-picker {
    width: 320px;
    max-height: 400px;
    overflow-y: auto;
    background-color: var(--ue-editor-background, #1e1e2e);
    border: 1px solid var(--ue-panel-border, #313244);
    border-radius: 8px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
  }

  .theme-picker-header {
    padding: 10px 14px;
    font-size: 12px;
    font-weight: 600;
    color: var(--ue-sideBarSectionHeader-foreground, #6c7086);
    border-bottom: 1px solid var(--ue-panel-border, #313244);
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .theme-option {
    display: block;
    width: 100%;
    padding: 8px 14px;
    font-size: 13px;
    color: var(--ue-editor-foreground, #cdd6f4);
    background: none;
    border: none;
    text-align: left;
    cursor: pointer;
  }

  .theme-option:hover,
  .theme-option.selected {
    background-color: var(--ue-editor-selectionBackground, #45475a);
  }

  .theme-option.selected {
    color: var(--ue-focusBorder, #89b4fa);
  }
</style>
