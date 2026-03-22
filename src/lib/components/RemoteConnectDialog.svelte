<script lang="ts">
  import { onMount } from "svelte";
  import {
    remoteConnect,
    listSavedConnections,
    type SavedConnection,
    type RemoteAuth,
  } from "../bridge/remote";

  interface Props {
    onConnect: (connectionId: string, host: string) => void;
    onClose: () => void;
  }

  let { onConnect, onClose }: Props = $props();

  let host = $state("");
  let port = $state(22);
  let username = $state("");
  let authType = $state<"password" | "key">("password");
  let password = $state("");
  let keyPath = $state("");
  let isConnecting = $state(false);
  let error = $state("");
  let savedConnections = $state<SavedConnection[]>([]);
  let hostInputEl: HTMLInputElement | undefined = $state();

  onMount(async () => {
    requestAnimationFrame(() => hostInputEl?.focus());
    try {
      savedConnections = await listSavedConnections();
    } catch {
      /* ignore */
    }
  });

  async function handleConnect(): Promise<void> {
    if (!host.trim() || !username.trim()) {
      error = "Host and username are required";
      return;
    }
    isConnecting = true;
    error = "";
    try {
      const auth: RemoteAuth =
        authType === "password"
          ? { type: "password", password }
          : { type: "key", key_path: keyPath };
      const result = await remoteConnect(host, port, username, auth);
      if (result.success) {
        onConnect(result.connection_id, host);
      } else {
        error = "Connection failed";
      }
    } catch (e) {
      error = String(e);
    } finally {
      isConnecting = false;
    }
  }

  function handleSavedClick(conn: SavedConnection): void {
    host = conn.host;
    port = conn.port;
    username = conn.username;
  }

  function handleKeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "Enter" && !isConnecting) {
      e.preventDefault();
      handleConnect();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="dialog-overlay" onclick={onClose} onkeydown={() => {}}>
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="dialog"
    onclick={(e) => e.stopPropagation()}
    onkeydown={handleKeydown}
  >
    <div class="dialog-header">
      <span>Connect to Remote Server</span>
      <button class="close-btn" onclick={onClose}>&times;</button>
    </div>

    <div class="dialog-body">
      {#if savedConnections.length > 0}
        <div class="saved-section">
          <div class="section-label">Saved Connections</div>
          {#each savedConnections as conn (conn.name)}
            <button
              class="saved-item"
              onclick={() => handleSavedClick(conn)}
            >
              {conn.name}
              <span class="saved-detail"
                >{conn.username}@{conn.host}:{conn.port}</span
              >
            </button>
          {/each}
        </div>
      {/if}

      <div class="form-row">
        <label class="form-label" for="remote-host">Host</label>
        <input
          bind:this={hostInputEl}
          id="remote-host"
          type="text"
          placeholder="hostname or IP"
          bind:value={host}
        />
      </div>
      <div class="form-row">
        <label class="form-label" for="remote-port">Port</label>
        <input
          id="remote-port"
          type="number"
          bind:value={port}
        />
      </div>
      <div class="form-row">
        <label class="form-label" for="remote-user">Username</label>
        <input
          id="remote-user"
          type="text"
          placeholder="username"
          bind:value={username}
        />
      </div>
      <div class="form-row">
        <label class="form-label">Auth</label>
        <div class="auth-toggle">
          <button
            class="auth-btn"
            class:active={authType === "password"}
            onclick={() => (authType = "password")}
          >
            Password
          </button>
          <button
            class="auth-btn"
            class:active={authType === "key"}
            onclick={() => (authType = "key")}
          >
            SSH Key
          </button>
        </div>
      </div>
      {#if authType === "password"}
        <div class="form-row">
          <label class="form-label" for="remote-pass">Password</label>
          <input
            id="remote-pass"
            type="password"
            bind:value={password}
          />
        </div>
      {:else}
        <div class="form-row">
          <label class="form-label" for="remote-key">Key Path</label>
          <input
            id="remote-key"
            type="text"
            placeholder="~/.ssh/id_rsa"
            bind:value={keyPath}
          />
        </div>
      {/if}

      {#if error}
        <div class="error">{error}</div>
      {/if}
    </div>

    <div class="dialog-footer">
      <button class="btn-cancel" onclick={onClose}>Cancel</button>
      <button
        class="btn-connect"
        onclick={handleConnect}
        disabled={isConnecting}
      >
        {isConnecting ? "Connecting..." : "Connect"}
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
    width: 420px;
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
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .saved-section {
    margin-bottom: 4px;
  }

  .section-label {
    font-size: 11px;
    font-weight: 600;
    color: var(--ue-sideBarSectionHeader-foreground, #6c7086);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 6px;
  }

  .saved-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
    padding: 6px 10px;
    font-size: 13px;
    color: var(--ue-editor-foreground, #cdd6f4);
    background: none;
    border: 1px solid var(--ue-panel-border, #313244);
    border-radius: 4px;
    cursor: pointer;
    text-align: left;
    margin-bottom: 4px;
  }

  .saved-item:hover {
    background-color: var(--ue-editor-selectionBackground, #45475a);
  }

  .saved-detail {
    font-size: 11px;
    color: var(--ue-statusBar-foreground, #6c7086);
  }

  .form-row {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .form-label {
    font-size: 12px;
    color: var(--ue-statusBar-foreground, #6c7086);
    font-weight: 500;
  }

  .dialog-body input {
    padding: 6px 10px;
    background-color: var(--ue-input-background, #313244);
    color: var(--ue-input-foreground, #cdd6f4);
    border: 1px solid var(--ue-input-border, #45475a);
    border-radius: 4px;
    font-size: 13px;
    outline: none;
  }

  .dialog-body input:focus {
    border-color: var(--ue-focusBorder, #89b4fa);
  }

  .dialog-body input[type="number"] {
    appearance: textfield;
    -moz-appearance: textfield;
  }

  .dialog-body input[type="number"]::-webkit-outer-spin-button,
  .dialog-body input[type="number"]::-webkit-inner-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }

  .auth-toggle {
    display: flex;
    gap: 4px;
  }

  .auth-btn {
    flex: 1;
    padding: 5px 8px;
    font-size: 12px;
    border: 1px solid var(--ue-panel-border, #313244);
    border-radius: 4px;
    background: none;
    color: var(--ue-statusBar-foreground, #6c7086);
    cursor: pointer;
  }

  .auth-btn.active {
    background-color: var(--ue-editor-selectionBackground, #45475a);
    color: var(--ue-focusBorder, #89b4fa);
    border-color: var(--ue-focusBorder, #89b4fa);
  }

  .error {
    font-size: 12px;
    color: #f38ba8;
    padding: 6px 10px;
    background-color: rgba(243, 139, 168, 0.1);
    border-radius: 4px;
  }

  .dialog-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 16px;
    border-top: 1px solid var(--ue-panel-border, #313244);
  }

  .btn-cancel,
  .btn-connect {
    padding: 6px 16px;
    font-size: 13px;
    border-radius: 4px;
    cursor: pointer;
    border: none;
  }

  .btn-cancel {
    background: none;
    color: var(--ue-statusBar-foreground, #6c7086);
    border: 1px solid var(--ue-panel-border, #313244);
  }

  .btn-cancel:hover {
    color: var(--ue-editor-foreground, #cdd6f4);
  }

  .btn-connect {
    background-color: var(--ue-button-background, #89b4fa);
    color: var(--ue-button-foreground, #1e1e2e);
    font-weight: 500;
  }

  .btn-connect:hover {
    filter: brightness(1.1);
  }

  .btn-connect:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
</style>
