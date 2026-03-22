<script lang="ts">
  import { listDirectory, type DirEntry } from "../bridge/file";
  import {
    remoteListDirectory,
    type RemoteDirEntry,
  } from "../bridge/remote";
  import { filesStore } from "../stores/files";
  import { openFileAndAdd } from "../actions/open-file";
  import { openRemoteFileAndAdd } from "../actions/open-file";

  interface Props {
    rootPath: string | null;
    connectionId?: string | null;
  }

  let { rootPath, connectionId = null }: Props = $props();

  interface TreeNode {
    name: string;
    path: string;
    is_dir: boolean;
    size: number | null;
    children: TreeNode[] | null;
    expanded: boolean;
    loading: boolean;
  }

  let tree = $state<TreeNode[]>([]);
  let activeFilePath = $state<string | null>(null);

  filesStore.activeFilePath.subscribe((p) => {
    activeFilePath = p;
  });

  $effect(() => {
    const path = connectionId ? "/" : rootPath;
    if (path) {
      loadDirectory(path).then((entries) => {
        tree = entries;
      });
    }
  });

  async function loadDirectory(path: string): Promise<TreeNode[]> {
    try {
      let entries: Array<{ name: string; path: string; is_dir: boolean; size: number | null }>;
      if (connectionId) {
        entries = await remoteListDirectory(connectionId, path);
      } else {
        entries = await listDirectory(path);
      }
      return entries
        .sort((a, b) => {
          if (a.is_dir !== b.is_dir) return a.is_dir ? -1 : 1;
          return a.name.localeCompare(b.name);
        })
        .map((e) => ({
          ...e,
          children: null,
          expanded: false,
          loading: false,
        }));
    } catch (e) {
      console.error("[FileTree] loadDirectory failed:", e);
      return [];
    }
  }

  async function toggleDir(node: TreeNode): Promise<void> {
    if (!node.is_dir) return;
    if (node.expanded) {
      node.expanded = false;
      return;
    }
    if (node.children === null) {
      node.loading = true;
      node.children = await loadDirectory(node.path);
      node.loading = false;
    }
    node.expanded = true;
  }

  async function handleClick(node: TreeNode): Promise<void> {
    if (node.is_dir) {
      await toggleDir(node);
    } else if (connectionId) {
      await openRemoteFileAndAdd(connectionId, node.path);
    } else {
      await openFileAndAdd(node.path);
    }
  }

  function getFileIcon(node: TreeNode): string {
    if (node.is_dir) {
      return node.expanded ? "v" : ">";
    }
    return " ";
  }
</script>

<div class="file-tree">
  {#if tree.length === 0 && (rootPath || connectionId)}
    <div class="empty">No files</div>
  {/if}
  {#each tree as node (node.path)}
    {@render treeItem(node, 0)}
  {/each}
</div>

{#snippet treeItem(node: TreeNode, depth: number)}
  <div
    class="tree-item"
    class:active={node.path === activeFilePath}
    class:directory={node.is_dir}
    style="padding-left: {12 + depth * 16}px"
    onclick={() => handleClick(node)}
    onkeydown={(e) => e.key === "Enter" && handleClick(node)}
    role="treeitem"
    tabindex="0"
    aria-selected={node.path === activeFilePath}
  >
    <span class="icon">{getFileIcon(node)}</span>
    <span class="name">{node.name}</span>
    {#if node.loading}
      <span class="loading">...</span>
    {/if}
  </div>
  {#if node.is_dir && node.expanded && node.children}
    {#each node.children as child (child.path)}
      {@render treeItem(child, depth + 1)}
    {/each}
  {/if}
{/snippet}

<style>
  .file-tree {
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
    user-select: none;
    font-size: 13px;
    padding-top: 4px;
  }

  .tree-item {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    cursor: pointer;
    white-space: nowrap;
    color: var(--ue-sideBar-foreground, #cdd6f4);
    border-radius: 3px;
    margin: 0 4px;
  }

  .tree-item:hover {
    background-color: rgba(255, 255, 255, 0.05);
  }

  .tree-item.active {
    background-color: rgba(255, 255, 255, 0.08);
    color: var(--ue-focusBorder, #89b4fa);
  }

  .tree-item.directory {
    color: var(--ue-sideBar-foreground, #a6adc8);
  }

  .icon {
    width: 14px;
    text-align: center;
    flex-shrink: 0;
    font-size: 11px;
    color: var(--ue-sideBarSectionHeader-foreground, #6c7086);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .loading {
    color: var(--ue-sideBarSectionHeader-foreground, #6c7086);
    font-size: 11px;
  }

  .empty {
    color: var(--ue-sideBarSectionHeader-foreground, #6c7086);
    padding: 12px;
    font-size: 12px;
  }
</style>
