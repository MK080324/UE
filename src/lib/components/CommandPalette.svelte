<script lang="ts" module>
  export interface PaletteCommand {
    id: string;
    label: string;
    shortcut?: string;
    action: () => void;
  }
</script>

<script lang="ts">
  import { onMount } from "svelte";

  interface Props {
    commands: PaletteCommand[];
    onClose: () => void;
  }

  let { commands, onClose }: Props = $props();

  let query = $state("");
  let selectedIndex = $state(0);
  let inputEl: HTMLInputElement | undefined = $state();

  let filtered = $derived(
    query.trim() === ""
      ? commands
      : commands.filter((c) =>
          c.label.toLowerCase().includes(query.toLowerCase()),
        ),
  );

  $effect(() => {
    if (selectedIndex >= filtered.length) {
      selectedIndex = Math.max(0, filtered.length - 1);
    }
  });

  function handleKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (filtered.length > 0) {
        selectedIndex = (selectedIndex + 1) % filtered.length;
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (filtered.length > 0) {
        selectedIndex =
          (selectedIndex - 1 + filtered.length) % filtered.length;
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (filtered.length > 0 && filtered[selectedIndex]) {
        filtered[selectedIndex].action();
        onClose();
      }
    }
  }

  function handleInput(): void {
    selectedIndex = 0;
  }

  function handleItemClick(cmd: PaletteCommand): void {
    cmd.action();
    onClose();
  }

  onMount(() => {
    requestAnimationFrame(() => inputEl?.focus());
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="palette-overlay" onclick={onClose} onkeydown={() => {}}>
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="palette" onclick={(e) => e.stopPropagation()} onkeydown={handleKeydown}>
    <div class="palette-input-wrapper">
      <input
        bind:this={inputEl}
        type="text"
        placeholder="Type a command..."
        bind:value={query}
        oninput={handleInput}
        onkeydown={handleKeydown}
      />
    </div>
    <div class="palette-results">
      {#each filtered as cmd, i (cmd.id)}
        <button
          class="palette-item"
          class:selected={i === selectedIndex}
          onclick={() => handleItemClick(cmd)}
          onmouseenter={() => (selectedIndex = i)}
        >
          <span class="palette-label">{cmd.label}</span>
          {#if cmd.shortcut}
            <span class="palette-shortcut">{cmd.shortcut}</span>
          {/if}
        </button>
      {/each}
      {#if filtered.length === 0}
        <div class="palette-empty">No matching commands</div>
      {/if}
    </div>
  </div>
</div>

<style>
  .palette-overlay {
    position: fixed;
    inset: 0;
    background-color: rgba(0, 0, 0, 0.4);
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 60px;
    z-index: 1000;
  }

  .palette {
    width: 480px;
    max-height: 400px;
    display: flex;
    flex-direction: column;
    background-color: var(--ue-editor-background, #1e1e2e);
    border: 1px solid var(--ue-panel-border, #313244);
    border-radius: 8px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
    overflow: hidden;
  }

  .palette-input-wrapper {
    padding: 8px;
    border-bottom: 1px solid var(--ue-panel-border, #313244);
  }

  .palette-input-wrapper input {
    width: 100%;
    padding: 6px 10px;
    background-color: var(--ue-input-background, #313244);
    color: var(--ue-input-foreground, #cdd6f4);
    border: 1px solid var(--ue-input-border, #45475a);
    border-radius: 4px;
    font-size: 14px;
    outline: none;
    box-sizing: border-box;
  }

  .palette-input-wrapper input:focus {
    border-color: var(--ue-focusBorder, #89b4fa);
  }

  .palette-results {
    overflow-y: auto;
    max-height: 330px;
    padding: 4px 0;
  }

  .palette-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: 6px 14px;
    font-size: 13px;
    color: var(--ue-editor-foreground, #cdd6f4);
    background: none;
    border: none;
    text-align: left;
    cursor: pointer;
  }

  .palette-item:hover,
  .palette-item.selected {
    background-color: var(--ue-editor-selectionBackground, #45475a);
  }

  .palette-item.selected {
    color: var(--ue-focusBorder, #89b4fa);
  }

  .palette-label {
    flex: 1;
  }

  .palette-shortcut {
    font-size: 11px;
    color: var(--ue-statusBar-foreground, #6c7086);
    margin-left: 16px;
    flex-shrink: 0;
  }

  .palette-empty {
    padding: 12px 14px;
    font-size: 13px;
    color: var(--ue-statusBar-foreground, #6c7086);
    text-align: center;
  }
</style>
