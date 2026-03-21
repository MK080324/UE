<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { EditorView } from "@codemirror/view";
  import { keymap } from "@codemirror/view";
  import { createEditorState } from "../editor/setup";
  import { createEditBridge, type Edit } from "../bridge/edit";
  import { appKeyBindings } from "../editor/keybindings";
  import { editorStore } from "../stores/editor";
  import { filesStore } from "../stores/files";

  interface Props {
    content: string;
    language: string;
    filePath: string;
  }

  let { content, language, filePath }: Props = $props();

  // Capture initial values - component is recreated via {#key} on path change
  const initialPath = filePath;
  const initialContent = content;
  const initialLang = language;

  let containerEl: HTMLDivElement | undefined = $state();
  let view: EditorView | undefined;
  const editBridge = createEditBridge(initialPath);

  function handleUpdate(v: EditorView): void {
    const state = v.state;
    const mainSel = state.selection.main;
    const line = state.doc.lineAt(mainSel.head);
    editorStore.updateCursor(line.number, mainSel.head - line.from + 1);
    editorStore.setTotalLines(state.doc.lines);
  }

  onMount(() => {
    if (!containerEl) return;

    const state = createEditorState(initialContent, initialLang, [
      keymap.of(appKeyBindings),
      EditorView.updateListener.of((update) => {
        if (update.selectionSet || update.docChanged) {
          handleUpdate(update.view);
        }
        if (update.docChanged) {
          const newContent = update.state.doc.toString();
          filesStore.updateContent(initialPath, newContent);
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
      }),
    ]);

    view = new EditorView({
      state,
      parent: containerEl,
    });

    handleUpdate(view);
  });

  onDestroy(() => {
    editBridge.destroy();
    view?.destroy();
  });
</script>

<div class="editor-container" bind:this={containerEl}></div>

<style>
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
</style>
