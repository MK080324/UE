<script lang="ts">
  import {
    recoverSwapFile,
    discardSwapFile,
    type SwapFileInfo,
  } from "../bridge/file";
  import { openFileAndAdd } from "../actions/open-file";

  interface Props {
    swapFiles: SwapFileInfo[];
    onClose: () => void;
  }

  let { swapFiles, onClose }: Props = $props();

  let processing = $state<Set<string>>(new Set());
  let remaining = $state<SwapFileInfo[]>([...swapFiles]);

  async function handleRecover(swap: SwapFileInfo): Promise<void> {
    processing = new Set([...processing, swap.swap_path]);
    try {
      const result = await recoverSwapFile(swap.swap_path);
      const name = swap.original_path.split("/").pop() ?? swap.original_path;
      const { filesStore } = await import("../stores/files");
      filesStore.addFile({
        path: swap.original_path,
        name,
        content: result.content,
        language: result.language,
        encoding: result.encoding,
        modified: true,
        mode: result.mode,
        fileSize: result.file_size,
        totalLines: result.line_count,
        viewportStart: result.viewport_start,
        viewportEnd: result.viewport_end,
      });
      remaining = remaining.filter((s) => s.swap_path !== swap.swap_path);
    } catch (e) {
      console.error("[SwapRecovery] Recover failed:", e);
    } finally {
      const next = new Set(processing);
      next.delete(swap.swap_path);
      processing = next;
    }
    if (remaining.length === 0) onClose();
  }

  async function handleDiscard(swap: SwapFileInfo): Promise<void> {
    processing = new Set([...processing, swap.swap_path]);
    try {
      await discardSwapFile(swap.swap_path);
      remaining = remaining.filter((s) => s.swap_path !== swap.swap_path);
    } catch (e) {
      console.error("[SwapRecovery] Discard failed:", e);
    } finally {
      const next = new Set(processing);
      next.delete(swap.swap_path);
      processing = next;
    }
    if (remaining.length === 0) onClose();
  }

  async function handleRecoverAll(): Promise<void> {
    for (const swap of [...remaining]) {
      await handleRecover(swap);
    }
  }

  async function handleDiscardAll(): Promise<void> {
    for (const swap of [...remaining]) {
      await handleDiscard(swap);
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="dialog-overlay" onkeydown={(e) => e.key === "Escape" && onClose()}>
  <div class="dialog">
    <div class="dialog-header">
      <span>Recover Unsaved Changes</span>
      <button class="close-btn" onclick={onClose}>&times;</button>
    </div>

    <div class="dialog-body">
      <p class="dialog-description">
        The following files have unsaved changes from a previous session:
      </p>
      <div class="swap-list">
        {#each remaining as swap (swap.swap_path)}
          <div class="swap-item">
            <div class="swap-info">
              <span class="swap-path"
                >{swap.original_path.split("/").pop()}</span
              >
              <span class="swap-time">{swap.modified_time}</span>
            </div>
            <div class="swap-actions">
              <button
                class="btn-recover"
                onclick={() => handleRecover(swap)}
                disabled={processing.has(swap.swap_path)}
              >
                Recover
              </button>
              <button
                class="btn-discard"
                onclick={() => handleDiscard(swap)}
                disabled={processing.has(swap.swap_path)}
              >
                Discard
              </button>
            </div>
          </div>
        {/each}
      </div>
    </div>

    <div class="dialog-footer">
      <button class="btn-discard-all" onclick={handleDiscardAll}>
        Discard All
      </button>
      <button class="btn-recover-all" onclick={handleRecoverAll}>
        Recover All
      </button>
    </div>
  </div>
</div>

<style>
  .dialog-overlay {
    position: fixed;
    inset: 0;
    background-color: rgba(0, 0, 0, 0.4);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }

  .dialog {
    width: 480px;
    background-color: var(--ue-editor-background, #1e1e2e);
    border: 1px solid var(--ue-panel-border, #313244);
    border-radius: 8px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
    overflow: hidden;
  }

  .dialog-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    font-size: 14px;
    font-weight: 600;
    color: var(--ue-editor-foreground, #cdd6f4);
    border-bottom: 1px solid var(--ue-panel-border, #313244);
  }

  .close-btn {
    background: none;
    border: none;
    color: var(--ue-statusBar-foreground, #6c7086);
    cursor: pointer;
    font-size: 18px;
    padding: 0;
    line-height: 1;
  }

  .close-btn:hover {
    color: var(--ue-editor-foreground, #cdd6f4);
  }

  .dialog-body {
    padding: 16px;
  }

  .dialog-description {
    font-size: 13px;
    color: var(--ue-editor-foreground, #cdd6f4);
    margin: 0 0 12px;
  }

  .swap-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 250px;
    overflow-y: auto;
  }

  .swap-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 12px;
    background-color: var(--ue-input-background, #313244);
    border-radius: 4px;
  }

  .swap-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .swap-path {
    font-size: 13px;
    color: var(--ue-editor-foreground, #cdd6f4);
  }

  .swap-time {
    font-size: 11px;
    color: var(--ue-statusBar-foreground, #6c7086);
  }

  .swap-actions {
    display: flex;
    gap: 6px;
  }

  .btn-recover,
  .btn-discard {
    padding: 4px 10px;
    font-size: 12px;
    border: none;
    border-radius: 3px;
    cursor: pointer;
  }

  .btn-recover {
    background-color: var(--ue-button-background, #89b4fa);
    color: var(--ue-button-foreground, #1e1e2e);
  }

  .btn-discard {
    background: none;
    color: var(--ue-statusBar-foreground, #6c7086);
    border: 1px solid var(--ue-panel-border, #313244);
  }

  .btn-recover:hover {
    filter: brightness(1.1);
  }

  .btn-discard:hover {
    color: var(--ue-editor-foreground, #cdd6f4);
  }

  .btn-recover:disabled,
  .btn-discard:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .dialog-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 16px;
    border-top: 1px solid var(--ue-panel-border, #313244);
  }

  .btn-discard-all {
    padding: 6px 16px;
    font-size: 13px;
    border-radius: 4px;
    cursor: pointer;
    background: none;
    color: var(--ue-statusBar-foreground, #6c7086);
    border: 1px solid var(--ue-panel-border, #313244);
  }

  .btn-discard-all:hover {
    color: var(--ue-editor-foreground, #cdd6f4);
  }

  .btn-recover-all {
    padding: 6px 16px;
    font-size: 13px;
    border-radius: 4px;
    cursor: pointer;
    background-color: var(--ue-button-background, #89b4fa);
    color: var(--ue-button-foreground, #1e1e2e);
    border: none;
    font-weight: 500;
  }

  .btn-recover-all:hover {
    filter: brightness(1.1);
  }
</style>
