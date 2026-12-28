<script lang="ts">
  import { describe } from "../lib/format";
  import { trackPress } from "../lib/gesture";
  import type { Item } from "../lib/ipc";
  import * as selecting from "../lib/selection";
  import { shelf } from "../stores/shelf.svelte";
  import Icon from "./Icon.svelte";
  import Preview from "./Preview.svelte";

  let { item }: { item: Item } = $props();

  const selected = $derived(shelf.selection.ids.has(item.id));
  /** How many items this row's remove button acts on. */
  const group = $derived(selected ? shelf.selectedIds.length : 1);
  const active = $derived(shelf.selection.active === item.id);

  let row: HTMLElement;
  $effect(() => {
    if (active) row.scrollIntoView({ block: "nearest" });
  });

  const modifiers = (event: PointerEvent) => ({
    toggle: event.ctrlKey,
    range: event.shiftKey,
  });
  const choose = (event: PointerEvent) => {
    shelf.selection = selecting.choose(shelf.selection, shelf.order, item.id, modifiers(event));
  };

  function press(event: PointerEvent) {
    // Pressing a selected item waits for the release, so the whole group can be dragged.
    const wait = selected;
    if (event.button === 0 && !wait) choose(event);
    trackPress(event, {
      onDrag: () => void shelf.dragItem(item.id),
      onClick: (up) => wait && choose(up),
    });
  }
</script>

<div
  bind:this={row}
  id="item-{item.id}"
  class={["item", { selected, active, unavailable: !item.available }]}
  role="option"
  tabindex="-1"
  aria-selected={selected}
  title={item.location}
  onpointerdown={press}
>
  <Preview {item} />
  <span class="text">
    <span class="name">{item.name}</span>
    <span class="detail">
      {item.available
        ? describe(item)
        : "This file is no longer available. It may have been moved or deleted."}
    </span>
  </span>
  <span class="actions">
    {#if item.available}
      <button
        class="icon"
        tabindex="-1"
        title="Show in folder"
        aria-label="Show {item.name} in folder"
        onpointerdown={(event) => event.stopPropagation()}
        onclick={() => shelf.reveal(item.id)}
      >
        <Icon name="folder" />
      </button>
    {/if}
    <button
      class="icon"
      tabindex="-1"
      title={group > 1 ? `Remove ${group} selected from shelf` : "Remove from shelf"}
      aria-label={group > 1 ? `Remove ${group} selected from shelf` : `Remove ${item.name} from shelf`}
      onpointerdown={(event) => event.stopPropagation()}
      onclick={() => shelf.removeItem(item.id)}
    >
      <Icon name="close" />
    </button>
  </span>
</div>

<style>
  .item {
    display: flex;
    flex: none;
    align-items: center;
    gap: 10px;
    padding: 6px;
    border: 1px solid var(--card-border);
    border-radius: var(--radius);
    background: var(--card);
    box-shadow: var(--card-gloss);
    content-visibility: auto;
    contain-intrinsic-height: auto 54px;
  }
  .item:hover {
    background: var(--raised);
  }
  .selected,
  .selected:hover {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .detail {
    color: var(--muted);
    font-size: 12px;
  }
  .unavailable .name {
    color: var(--muted);
    text-decoration: line-through;
  }
  .actions {
    display: none;
    flex: none;
  }
  .item:hover .actions,
  .selected .actions,
  .active .actions,
  .unavailable .actions {
    display: flex;
  }
</style>
