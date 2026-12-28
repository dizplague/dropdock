<script lang="ts">
  import { countLabel } from "../lib/format";
  import * as selecting from "../lib/selection";
  import { shelf } from "../stores/shelf.svelte";
  import FileItem from "./FileItem.svelte";
  import Icon from "./Icon.svelte";

  const chosen = $derived(shelf.selectedIds.length);
  const active = $derived(shelf.selection.active);

  function keydown(event: KeyboardEvent) {
    const target = selecting.destination(shelf.selection, shelf.order, event.key);
    if (target !== null) {
      if (event.ctrlKey) {
        shelf.selection = { ...shelf.selection, active: target };
      } else {
        shelf.selection = selecting.choose(shelf.selection, shelf.order, target, {
          toggle: false,
          range: event.shiftKey,
        });
      }
    } else if (event.key === " " && active) {
      shelf.selection = selecting.choose(shelf.selection, shelf.order, active, {
        toggle: true,
        range: false,
      });
    } else if (event.key === "Enter" && active) {
      void shelf.reveal(active);
    } else if (event.key === "Delete") {
      void shelf.removeSelected();
    } else if (event.key === "Escape") {
      shelf.selection = selecting.NONE;
    } else if (event.key.toLowerCase() === "a" && event.ctrlKey) {
      shelf.selection = selecting.all(shelf.selection, shelf.order);
    } else {
      return;
    }
    event.preventDefault();
  }
</script>

<header data-tauri-drag-region>
  <span>
    <button
      class="icon"
      title="Settings"
      aria-label="Settings"
      onclick={() => shelf.openSettings()}
    >
      <Icon name="settings" />
    </button>
  </span>
  <h1 data-tauri-drag-region>
    {shelf.items.length === 0 ? "DropDock" : countLabel(shelf.items.length)}
  </h1>
  <span class="end">
    <button class="icon" title="Add files" aria-label="Add files" onclick={shelf.pick}>
      <Icon name="add" />
    </button>
    <button
      class="icon"
      title="Compact view"
      aria-label="Compact view"
      onclick={() => shelf.change({ compactMode: true })}
    >
      <Icon name="compact" />
    </button>
    <button class="icon" title="Hide to tray" aria-label="Hide to tray" onclick={shelf.hide}>
      <Icon name="close" />
    </button>
  </span>
</header>

{#if shelf.items.length === 0}
  <main class="empty">
    <p>{shelf.dropTarget ? "Release to add" : "Drop files here to keep them within reach."}</p>
    <button class="primary" onclick={shelf.pick}>Add files</button>
  </main>
{:else}
  <div
    class="list"
    role="listbox"
    tabindex="0"
    aria-label="Files on the shelf"
    aria-multiselectable="true"
    aria-activedescendant={active ? `item-${active}` : undefined}
    onkeydown={keydown}
    onpointerdown={(event) => {
      if (event.target === event.currentTarget) shelf.selection = selecting.NONE;
    }}
  >
    {#each shelf.items as item (item.id)}
      <FileItem {item} />
    {/each}
  </div>
  <footer>
    <span>{chosen > 0 ? `${chosen} selected` : "Drag files out to copy them"}</span>
    <button onclick={shelf.clear}>Clear shelf</button>
  </footer>
{/if}

<style>
  header {
    display: grid;
    flex: none;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    padding: 6px;
  }
  .end {
    display: flex;
    justify-content: flex-end;
  }
  h1 {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
  }
  footer {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    padding: 4px 6px 6px 14px;
    white-space: nowrap;
  }
  footer span {
    overflow: hidden;
    color: var(--muted);
    text-overflow: ellipsis;
    font-size: 12px;
  }
  footer button {
    flex: none;
  }
  .empty {
    display: grid;
    flex: 1;
    place-content: center;
    justify-items: center;
    gap: 12px;
    padding: 24px;
    text-align: center;
  }
  .empty p {
    max-width: 22ch;
    margin: 0;
    color: var(--muted);
  }
  .list {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 6px;
    min-height: 0;
    padding: 4px 8px;
    overflow-y: auto;
  }
  .list:focus-visible {
    outline: none;
  }
  .list:focus-visible :global(.active) {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
</style>
