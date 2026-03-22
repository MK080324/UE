<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { EditorView } from "@codemirror/view";
  import { EditorState } from "@codemirror/state";
  import { keymap } from "@codemirror/view";
  import { createEditorState, createLargeFileExtensions } from "../editor/setup";
  import { createEditBridge, type Edit } from "../bridge/edit";
  import { LargeFileAdapter } from "../editor/large-file";
  import { appKeyBindings } from "../editor/keybindings";
  import { editorStore } from "../stores/editor";
  import { filesStore } from "../stores/files";

  interface Props {
    content: string;
    language: string;
    filePath: string;
    mode?: "standard" | "large";
    totalLines?: number;
    viewportStart?: number;
    viewportEnd?: number;
  }

  let {
    content,
    language,
    filePath,
    mode = "standard",
    totalLines = 0,
    viewportStart = 0,
    viewportEnd = 500,
  }: Props = $props();

  const initialPath = filePath;
  const initialContent = content;
  const initialLang = language;
  const initialMode = mode;
  const initialTotalLines = totalLines;
  const initialViewportStart = viewportStart;
  const initialViewportEnd = viewportEnd;

  let containerEl: HTMLDivElement | undefined = $state();
  let view: EditorView | undefined;
  let adapter: LargeFileAdapter | undefined;

  // Goto line dialog
  let showGotoLine = $state(false);
  let gotoLineInput = $state("");
  let gotoLineInputEl: HTMLInputElement | undefined = $state();

  // Custom scrollbar state (large file mode)
  let scrollFraction = $state(0);
  let scrollTrackEl: HTMLDivElement | undefined = $state();
  let isDragging = $state(false);
  let largeTotalLines = $state(initialTotalLines);

  const editBridge =
    initialMode === "large"
      ? createEditBridge(
          initialPath,
          () => adapter?.getViewportStart() ?? 0,
        )
      : createEditBridge(initialPath);

  function handleUpdate(v: EditorView): void {
    const state = v.state;
    const mainSel = state.selection.main;
    const line = state.doc.lineAt(mainSel.head);

    if (initialMode === "large" && adapter) {
      const globalLine = line.number + adapter.bufferStartLine;
      editorStore.updateCursor(globalLine, mainSel.head - line.from + 1);
      editorStore.setTotalLines(adapter.totalLines);
      scrollFraction = adapter.getScrollFraction();
      largeTotalLines = adapter.totalLines;
    } else {
      editorStore.updateCursor(line.number, mainSel.head - line.from + 1);
      editorStore.setTotalLines(state.doc.lines);
    }
  }

  function openGotoLine(): void {
    showGotoLine = true;
    gotoLineInput = "";
    requestAnimationFrame(() => {
      gotoLineInputEl?.focus();
    });
  }

  async function executeGotoLine(): Promise<void> {
    const line = parseInt(gotoLineInput, 10);
    if (isNaN(line) || line < 1) {
      showGotoLine = false;
      view?.focus();
      return;
    }
    showGotoLine = false;

    if (initialMode === "large" && adapter) {
      await adapter.gotoLine(line - 1);
      if (view) handleUpdate(view);
    } else if (view) {
      const maxLine = view.state.doc.lines;
      const targetLine = Math.min(line, maxLine);
      const lineInfo = view.state.doc.line(targetLine);
      view.dispatch({
        selection: { anchor: lineInfo.from },
        effects: EditorView.scrollIntoView(lineInfo.from, { y: "center" }),
      });
    }
    view?.focus();
  }

  function handleGotoKeydown(e: KeyboardEvent): void {
    if (e.key === "Enter") {
      e.preventDefault();
      executeGotoLine();
    } else if (e.key === "Escape") {
      e.preventDefault();
      showGotoLine = false;
      view?.focus();
    }
  }

  // Custom scrollbar handlers
  function handleScrollbarMousedown(e: MouseEvent): void {
    if (!scrollTrackEl || initialMode !== "large") return;
    e.preventDefault();
    isDragging = true;
    updateScrollFromMouse(e);

    const onMousemove = (ev: MouseEvent) => {
      if (isDragging) updateScrollFromMouse(ev);
    };
    const onMouseup = () => {
      isDragging = false;
      window.removeEventListener("mousemove", onMousemove);
      window.removeEventListener("mouseup", onMouseup);
    };

    window.addEventListener("mousemove", onMousemove);
    window.addEventListener("mouseup", onMouseup);
  }

  let scrollDebounceTimer: ReturnType<typeof setTimeout> | null = null;

  function updateScrollFromMouse(e: MouseEvent): void {
    if (!scrollTrackEl || !adapter) return;
    const rect = scrollTrackEl.getBoundingClientRect();
    const fraction = Math.max(
      0,
      Math.min(1, (e.clientY - rect.top) / rect.height),
    );
    scrollFraction = fraction;

    if (scrollDebounceTimer) clearTimeout(scrollDebounceTimer);
    scrollDebounceTimer = setTimeout(() => {
      adapter?.scrollToFraction(fraction);
    }, 50);
  }

  function buildDocChangeListener(
    isLargeMode: boolean,
  ): (update: import("@codemirror/view").ViewUpdate) => void {
    return (update) => {
      if (update.selectionSet || update.docChanged) {
        handleUpdate(update.view);
      }
      if (update.docChanged) {
        if (!isLargeMode) {
          const newContent = update.state.doc.toString();
          filesStore.updateContent(initialPath, newContent);
        }
        filesStore.markModified(initialPath, true);

        const edits: Edit[] = [];
        update.changes.iterChanges((fromA, toA, _fromB, _toB, inserted) => {
          edits.push({
            from: fromA,
            to: toA,
            insert: inserted.toString(),
          });
        });
        if (edits.length > 0) {
          editBridge.pushEdits(edits);
        }
      }
    };
  }

  const gotoLineKeyBinding = {
    key: "Ctrl-g",
    run: () => {
      openGotoLine();
      return true;
    },
    preventDefault: true,
  };

  onMount(() => {
    if (!containerEl) return;

    if (initialMode === "large") {
      adapter = new LargeFileAdapter(
        initialPath,
        initialTotalLines,
        initialViewportStart,
        initialViewportEnd,
        {
          onTotalLinesChange: (total) => {
            largeTotalLines = total;
            editorStore.setTotalLines(total);
          },
        },
      );

      const state = EditorState.create({
        doc: initialContent,
        extensions: [
          ...createLargeFileExtensions(),
          ...adapter.getExtensions(),
          keymap.of([gotoLineKeyBinding, ...appKeyBindings]),
          EditorView.updateListener.of(buildDocChangeListener(true)),
        ],
      });

      view = new EditorView({ state, parent: containerEl });
      adapter.setView(view);
      handleUpdate(view);
    } else {
      const state = createEditorState(initialContent, initialLang, [
        keymap.of([gotoLineKeyBinding, ...appKeyBindings]),
        EditorView.updateListener.of(buildDocChangeListener(false)),
      ]);

      view = new EditorView({ state, parent: containerEl });
      handleUpdate(view);
    }
  });

  onDestroy(() => {
    if (scrollDebounceTimer) clearTimeout(scrollDebounceTimer);
    editBridge.destroy();
    adapter?.destroy();
    view?.destroy();
  });
</script>

<div class="editor-wrapper" class:large-file-mode={initialMode === "large"}>
  <div class="editor-container" bind:this={containerEl}></div>

  {#if initialMode === "large"}
    <div
      class="custom-scrollbar"
      bind:this={scrollTrackEl}
      onmousedown={handleScrollbarMousedown}
      role="scrollbar"
      aria-orientation="vertical"
      aria-controls="editor-cm-scroller"
      aria-valuenow={Math.round(scrollFraction * 100)}
      aria-valuemin={0}
      aria-valuemax={100}
      tabindex={-1}
    >
      <div
        class="scrollbar-thumb"
        style="top: {scrollFraction * 100}%; transform: translateY(-{scrollFraction * 100}%)"
      ></div>
    </div>
  {/if}

  {#if showGotoLine}
    <div class="goto-line-overlay">
      <input
        bind:this={gotoLineInputEl}
        type="number"
        placeholder="Go to line..."
        bind:value={gotoLineInput}
        onkeydown={handleGotoKeydown}
        onblur={() => {
          showGotoLine = false;
        }}
      />
    </div>
  {/if}
</div>

<style>
  .editor-wrapper {
    flex: 1;
    overflow: hidden;
    position: relative;
    display: flex;
  }

  .editor-container {
    flex: 1;
    overflow: hidden;
  }

  .editor-container :global(.cm-editor) {
    height: 100%;
  }

  .editor-container :global(.cm-scroller) {
    overflow: auto;
    font-family: "SF Mono", "Fira Code", "JetBrains Mono", "Cascadia Code",
      Menlo, Monaco, "Courier New", monospace;
    font-size: 13px;
    line-height: 1.6;
  }

  /* Hide native scrollbar in large file mode */
  .large-file-mode .editor-container :global(.cm-scroller) {
    scrollbar-width: none;
  }

  .large-file-mode .editor-container :global(.cm-scroller::-webkit-scrollbar) {
    display: none;
  }

  /* Custom scrollbar */
  .custom-scrollbar {
    width: 14px;
    background-color: #181825;
    border-left: 1px solid #313244;
    position: relative;
    cursor: pointer;
    flex-shrink: 0;
  }

  .scrollbar-thumb {
    position: absolute;
    left: 2px;
    right: 2px;
    height: 30px;
    background-color: #585b70;
    border-radius: 3px;
    min-height: 20px;
    transition: background-color 0.15s;
  }

  .scrollbar-thumb:hover {
    background-color: #6c7086;
  }

  /* Goto line overlay */
  .goto-line-overlay {
    position: absolute;
    top: 0;
    left: 50%;
    transform: translateX(-50%);
    z-index: 100;
    padding: 8px;
  }

  .goto-line-overlay input {
    width: 200px;
    padding: 6px 12px;
    background-color: #313244;
    color: #cdd6f4;
    border: 1px solid #585b70;
    border-radius: 4px;
    font-size: 14px;
    outline: none;
  }

  .goto-line-overlay input:focus {
    border-color: #89b4fa;
  }

  .goto-line-overlay input[type="number"]::-webkit-outer-spin-button,
  .goto-line-overlay input[type="number"]::-webkit-inner-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  .goto-line-overlay input[type="number"] {
    appearance: textfield;
    -moz-appearance: textfield;
  }
</style>
