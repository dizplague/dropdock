<script lang="ts">
  import { countLabel } from "../lib/format";
  import { trackPress } from "../lib/gesture";
  import { shelf } from "../stores/shelf.svelte";
  import Icon from "./Icon.svelte";
  import Preview from "./Preview.svelte";

  /** The newest files, with the latest one on top. */
  const stack = $derived(shelf.items.slice(-3));
  const count = $derived(shelf.items.length);
  const status = $derived(
    shelf.dropTarget ? "Release to add" : count === 0 ? "Drop files here" : countLabel(count),
  );
</script>

<header data-tauri-drag-region>
  <span class="grabber" data-tauri-drag-region></span>
  <button class="icon" title="Hide to tray" aria-label="Hide to tray" onclick={shelf.hide}>
    <Icon name="close" size={14} />
  </button>
</header>

<div
  class={["stack", count > 0 && "draggable"]}
  role="group"
  aria-label={status}
  title={count > 0 ? "Drag to copy all files" : undefined}
  onpointerdown={(event) => {
    if (count > 0) trackPress(event, { onDrag: () => void shelf.drag(shelf.order) });
  }}
>
  {#if shelf.dropTarget || count === 0}
    <span class="hint">{status}</span>
  {:else}
    {#each stack as item (item.id)}
      <span class="sheet"><Preview {item} size={88} /></span>
    {/each}
  {/if}
</div>

<footer>
  <button class="pill" title="Open the shelf" onclick={() => shelf.change({ compactMode: false })}>
    {count > 0 ? countLabel(count) : "Open shelf"}
    <Icon name="down" size={12} />
  </button>
</footer>

<style>
  header {
    position: relative;
    display: flex;
    flex: none;
    justify-content: flex-end;
    padding: 2px;
  }
  .grabber {
    position: absolute;
    top: 9px;
    left: calc(50% - 16px);
    width: 32px;
    height: 4px;
    border-radius: 2px;
    background: var(--control);
  }
  .stack {
    display: grid;
    flex: 1;
    place-items: center;
    min-height: 0;
  }
  .draggable {
    cursor: grab;
  }
  .sheet {
    /* Positioned like the rotated sheets, so the last one stays on top. */
    position: relative;
    grid-area: 1 / 1;
    border-radius: 6px;
    box-shadow: 0 2px 8px rgb(0 0 0 / 0.28);
  }
  .sheet:nth-last-child(2) {
    transform: rotate(6deg);
  }
  .sheet:nth-last-child(3) {
    transform: rotate(-6deg);
  }
  .hint {
    color: var(--muted);
  }
  footer {
    display: flex;
    flex: none;
    justify-content: center;
    padding: 8px;
  }
  .pill {
    border-color: var(--border);
    background: var(--raised);
    box-shadow: var(--card-gloss);
  }
</style>
