<script lang="ts">
  import { editorStore } from "../stores/editor";
  import { filesStore, type OpenFile } from "../stores/files";
  import { settingsStore } from "../stores/settings";

  let cursor = $state({ line: 1, column: 1 });
  let totalLines = $state(0);
  let activeFile = $state<OpenFile | null>(null);
  let themeName = $state("catppuccin-mocha");

  editorStore.cursor.subscribe((c) => {
    cursor = c;
  });
  editorStore.totalLines.subscribe((n) => {
    totalLines = n;
  });
  filesStore.activeFile.subscribe((f) => {
    activeFile = f;
  });
  settingsStore.subscribe((s) => {
    themeName = s.theme;
  });
</script>

<div class="status-bar">
  <div class="left">
    {#if activeFile}
      <span class="item">{activeFile.name}</span>
    {/if}
  </div>
  <div class="right">
    {#if activeFile}
      <span class="item">Ln {cursor.line}, Col {cursor.column}</span>
      <span class="item">{totalLines} lines</span>
      <span class="item">{activeFile.language}</span>
      <span class="item">{activeFile.encoding}</span>
      <span class="item theme-name">{themeName}</span>
      {#if activeFile?.isRemote}
        <span class="item remote-status">SSH</span>
      {/if}
    {/if}
  </div>
</div>

<style>
  .status-bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    height: 24px;
    padding: 0 12px;
    background-color: var(--ue-statusBar-background, #181825);
    border-top: 1px solid var(--ue-panel-border, #313244);
    font-size: 12px;
    color: var(--ue-statusBar-foreground, #6c7086);
    flex-shrink: 0;
    user-select: none;
  }

  .left,
  .right {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .item {
    white-space: nowrap;
  }

  .remote-status {
    color: var(--ue-focusBorder, #89b4fa);
    font-weight: 600;
  }
</style>
