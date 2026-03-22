<script lang="ts">
  import { filesStore, type OpenFile } from "../stores/files";

  let openFiles = $state<OpenFile[]>([]);
  let activeFilePath = $state<string | null>(null);

  filesStore.openFiles.subscribe((f) => {
    openFiles = f;
  });
  filesStore.activeFilePath.subscribe((p) => {
    activeFilePath = p;
  });

  function selectTab(path: string): void {
    filesStore.setActive(path);
  }

  function closeTab(e: MouseEvent, path: string): void {
    e.stopPropagation();
    filesStore.closeFile(path);
  }
</script>

<div class="tab-bar">
  {#each openFiles as file (file.path)}
    <div
      class="tab"
      class:active={file.path === activeFilePath}
      onclick={() => selectTab(file.path)}
      onkeydown={(e) => e.key === "Enter" && selectTab(file.path)}
      role="tab"
      tabindex="0"
      aria-selected={file.path === activeFilePath}
    >
      <span class="tab-name">
        {#if file.isRemote}
          <span class="remote-badge">SSH</span>
        {/if}
        {file.name}
        {#if file.modified}
          <span class="modified-dot"></span>
        {/if}
      </span>
      <button
        class="close-btn"
        onclick={(e) => closeTab(e, file.path)}
        aria-label="Close {file.name}"
      >
        x
      </button>
    </div>
  {/each}
</div>

<style>
  .tab-bar {
    display: flex;
    background-color: var(--ue-tab-inactiveBackground, #181825);
    border-bottom: 1px solid var(--ue-panel-border, #313244);
    height: 36px;
    overflow-x: auto;
    overflow-y: hidden;
    flex-shrink: 0;
  }

  .tab-bar::-webkit-scrollbar {
    height: 0;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px;
    cursor: pointer;
    font-size: 12px;
    color: var(--ue-tab-inactiveForeground, #6c7086);
    border-right: 1px solid var(--ue-panel-border, #313244);
    white-space: nowrap;
    min-width: 0;
    flex-shrink: 0;
  }

  .tab:hover {
    color: var(--ue-tab-activeForeground, #cdd6f4);
    background-color: rgba(255, 255, 255, 0.03);
  }

  .tab.active {
    color: var(--ue-tab-activeForeground, #cdd6f4);
    background-color: var(--ue-tab-activeBackground, #1e1e2e);
    border-bottom: 2px solid var(--ue-focusBorder, #89b4fa);
  }

  .tab-name {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .remote-badge {
    font-size: 9px;
    font-weight: 700;
    padding: 1px 4px;
    border-radius: 3px;
    background-color: var(--ue-focusBorder, #89b4fa);
    color: var(--ue-button-foreground, #1e1e2e);
    letter-spacing: 0.3px;
  }

  .modified-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background-color: var(--ue-tok-type, #f9e2af);
    display: inline-block;
  }

  .close-btn {
    background: none;
    border: none;
    color: var(--ue-tab-inactiveForeground, #6c7086);
    cursor: pointer;
    padding: 0;
    font-size: 12px;
    line-height: 1;
    width: 16px;
    height: 16px;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 3px;
  }

  .close-btn:hover {
    color: var(--ue-tab-activeForeground, #cdd6f4);
    background-color: rgba(255, 255, 255, 0.1);
  }
</style>
