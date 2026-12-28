<script lang="ts">
  import { onMount } from "svelte";
  import CompactShelf from "./components/CompactShelf.svelte";
  import Settings from "./components/Settings.svelte";
  import Shelf from "./components/Shelf.svelte";
  import { shelf } from "./stores/shelf.svelte";

  onMount(() => {
    const started = shelf.start();
    return () => void started.then((stop) => stop());
  });

  $effect(() => {
    document.documentElement.dataset.theme = shelf.settings.theme;
  });
</script>

<svelte:window onfocus={() => shelf.refresh()} oncontextmenu={(event) => event.preventDefault()} />

<div
  class={["app", shelf.dropTarget && "drop-target"]}
  role="presentation"
  onpointerenter={() => shelf.refresh()}
>
  {#if shelf.ready}
    {#if shelf.settings.compactMode}
      <CompactShelf />
    {:else if shelf.settingsOpen}
      <Settings />
    {:else}
      <Shelf />
    {/if}
  {/if}

  <div class="notices" role="status">
    {#if shelf.notice}
      <p class={["notice", shelf.notice.tone]}>{shelf.notice.text}</p>
    {/if}
  </div>
</div>

<style>
  .app {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--sheen), var(--surface);
    box-shadow: var(--edge);
  }
  .drop-target {
    background: var(--accent-soft);
    outline: 2px solid var(--accent);
    outline-offset: -3px;
  }
  .notices {
    position: absolute;
    inset: auto 8px 8px;
    pointer-events: none;
  }
  .notice {
    margin: 0;
    padding: 8px 12px;
    border-radius: var(--radius);
    background: var(--text);
    color: var(--on-text);
    font-size: 12px;
  }
  .notice.error {
    background: var(--danger);
    color: var(--on-danger);
  }
</style>
