<script lang="ts">
  import { editorStore } from "../stores/editor";
  import { filesStore, type OpenFile } from "../stores/files";

  let cursor = $state({ line: 1, column: 1 });
  let totalLines = $state(0);
  let activeFile = $state<OpenFile | null>(null);

  editorStore.cursor.subscribe((c) => {
    cursor = c;
  });
  editorStore.totalLines.subscribe((n) => {
    totalLines = n;
  });
  filesStore.activeFile.subscribe((f) => {
    activeFile = f;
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
    background-color: #181825;
    border-top: 1px solid #313244;
    font-size: 12px;
    color: #6c7086;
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
</style>
