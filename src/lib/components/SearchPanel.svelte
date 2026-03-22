<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import {
    searchFile,
    cancelSearch,
    replaceAll,
    listenSearchResults,
    type SearchMatch,
    type SearchResultsPayload,
  } from "../bridge/search";
  import type { UnlistenFn } from "@tauri-apps/api/event";

  interface Props {
    filePath: string;
    onClose: () => void;
    onGotoLine: (line: number) => void;
    onViewportRefresh: () => void;
  }

  let { filePath, onClose, onGotoLine, onViewportRefresh }: Props = $props();

  let query = $state("");
  let replacement = $state("");
  let isRegex = $state(false);
  let caseSensitive = $state(false);
  let showReplace = $state(false);

  let matches = $state<SearchMatch[]>([]);
  let totalMatches = $state(0);
  let isSearching = $state(false);
  let currentRequestId: string | null = null;

  let searchInputEl: HTMLInputElement | undefined = $state();
  let unlisten: UnlistenFn | undefined;
  let searchDebounceTimer: ReturnType<typeof setTimeout> | null = null;

  function handleSearchResults(payload: SearchResultsPayload): void {
    if (payload.request_id !== currentRequestId) return;
    matches = [...matches, ...payload.matches];
    totalMatches = payload.total_matches;
    if (payload.is_final) {
      isSearching = false;
    }
  }

  async function doSearch(): Promise<void> {
    if (!query.trim()) {
      matches = [];
      totalMatches = 0;
      isSearching = false;
      return;
    }

    if (currentRequestId) {
      try {
        await cancelSearch(currentRequestId);
      } catch {
        /* ignore */
      }
    }

    matches = [];
    totalMatches = 0;
    isSearching = true;

    try {
      currentRequestId = await searchFile(
        filePath,
        query,
        isRegex,
        caseSensitive,
      );
    } catch (e) {
      console.error("[SearchPanel] Search failed:", e);
      isSearching = false;
    }
  }

  function handleInput(): void {
    if (searchDebounceTimer) clearTimeout(searchDebounceTimer);
    searchDebounceTimer = setTimeout(doSearch, 200);
  }

  function handleMatchClick(match: SearchMatch): void {
    onGotoLine(match.line);
  }

  async function handleReplaceAll(): Promise<void> {
    if (!query.trim()) return;
    try {
      await replaceAll(filePath, query, replacement, isRegex, caseSensitive);
      matches = [];
      totalMatches = 0;
      onViewportRefresh();
    } catch (e) {
      console.error("[SearchPanel] Replace all failed:", e);
    }
  }

  function handleKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      doSearch();
    }
  }

  onMount(async () => {
    unlisten = await listenSearchResults(handleSearchResults);
    requestAnimationFrame(() => searchInputEl?.focus());
  });

  onDestroy(async () => {
    if (searchDebounceTimer) clearTimeout(searchDebounceTimer);
    if (currentRequestId) {
      try {
        await cancelSearch(currentRequestId);
      } catch {
        /* ignore */
      }
    }
    unlisten?.();
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="search-panel" onkeydown={handleKeydown} role="search">
  <div class="search-row">
    <div class="search-field">
      <input
        bind:this={searchInputEl}
        type="text"
        placeholder="Search..."
        bind:value={query}
        oninput={handleInput}
      />
    </div>
    <button
      class="toggle-btn"
      class:active={caseSensitive}
      onclick={() => {
        caseSensitive = !caseSensitive;
        doSearch();
      }}
      title="Match Case"
    >
      Aa
    </button>
    <button
      class="toggle-btn"
      class:active={isRegex}
      onclick={() => {
        isRegex = !isRegex;
        doSearch();
      }}
      title="Use Regular Expression"
    >
      .*
    </button>
    <button
      class="toggle-btn"
      onclick={() => {
        showReplace = !showReplace;
      }}
      title="Toggle Replace"
    >
      &#x21C5;
    </button>
    <button class="close-btn" onclick={onClose} title="Close">&times;</button>
  </div>

  {#if showReplace}
    <div class="replace-row">
      <div class="search-field">
        <input
          type="text"
          placeholder="Replace..."
          bind:value={replacement}
        />
      </div>
      <button class="action-btn" onclick={handleReplaceAll}>Replace All</button>
    </div>
  {/if}

  <div class="results-info">
    {#if isSearching}
      <span>Searching... ({matches.length} found)</span>
    {:else if query.trim()}
      <span>{totalMatches} result{totalMatches !== 1 ? "s" : ""}</span>
    {/if}
  </div>

  {#if matches.length > 0}
    <div class="results-list">
      {#each matches.slice(0, 200) as match}
        <button
          class="result-item"
          onclick={() => handleMatchClick(match)}
        >
          <span class="result-line">Ln {match.line + 1}</span>
          <span class="result-text">{match.text}</span>
        </button>
      {/each}
      {#if matches.length > 200}
        <div class="results-overflow">
          ...and {matches.length - 200} more
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .search-panel {
    background-color: var(--ue-editor-background, #1e1e2e);
    border-bottom: 1px solid var(--ue-panel-border, #313244);
    padding: 6px 8px;
    flex-shrink: 0;
  }

  .search-row,
  .replace-row {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-bottom: 4px;
  }

  .search-field {
    flex: 1;
  }

  .search-field input {
    width: 100%;
    padding: 4px 8px;
    background-color: var(--ue-input-background, #313244);
    color: var(--ue-input-foreground, #cdd6f4);
    border: 1px solid var(--ue-input-border, #45475a);
    border-radius: 3px;
    font-size: 13px;
    outline: none;
    box-sizing: border-box;
  }

  .search-field input:focus {
    border-color: var(--ue-focusBorder, #89b4fa);
  }

  .toggle-btn,
  .close-btn,
  .action-btn {
    background: none;
    border: 1px solid transparent;
    color: var(--ue-statusBar-foreground, #6c7086);
    cursor: pointer;
    border-radius: 3px;
    font-size: 12px;
    padding: 3px 6px;
    white-space: nowrap;
  }

  .toggle-btn:hover,
  .close-btn:hover,
  .action-btn:hover {
    background-color: var(--ue-input-background, #313244);
    color: var(--ue-editor-foreground, #cdd6f4);
  }

  .toggle-btn.active {
    background-color: var(--ue-editor-selectionBackground, #45475a);
    color: var(--ue-focusBorder, #89b4fa);
    border-color: var(--ue-focusBorder, #89b4fa);
  }

  .action-btn {
    background-color: var(--ue-input-background, #313244);
    color: var(--ue-editor-foreground, #cdd6f4);
  }

  .results-info {
    font-size: 11px;
    color: var(--ue-statusBar-foreground, #6c7086);
    padding: 2px 4px;
  }

  .results-list {
    max-height: 150px;
    overflow-y: auto;
    margin-top: 4px;
    scrollbar-width: thin;
    scrollbar-color: var(--ue-scrollbarSlider-background, #585b70) transparent;
  }

  .result-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 8px;
    cursor: pointer;
    font-size: 12px;
    color: var(--ue-editor-foreground, #cdd6f4);
    background: none;
    border: none;
    width: 100%;
    text-align: left;
    border-radius: 2px;
  }

  .result-item:hover {
    background-color: var(--ue-input-background, #313244);
  }

  .result-line {
    color: var(--ue-focusBorder, #89b4fa);
    flex-shrink: 0;
    font-variant-numeric: tabular-nums;
    min-width: 60px;
  }

  .result-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--ue-editor-foreground, #a6adc8);
    font-family: "SF Mono", "Fira Code", monospace;
  }

  .results-overflow {
    padding: 4px 8px;
    font-size: 11px;
    color: var(--ue-statusBar-foreground, #6c7086);
    font-style: italic;
  }
</style>
