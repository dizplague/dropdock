<script lang="ts">
  import { thumbnail, type Item } from "../lib/ipc";
  import Icon from "./Icon.svelte";

  let { item, size = 40 }: { item: Item; size?: number } = $props();

  let frame: HTMLElement;
  let url = $state<string | null>(null);

  // Primitives, so a refresh with identical data does not reload the image.
  const id = $derived(item.id);
  const modified = $derived(item.modified);
  const wanted = $derived(item.hasPreview && item.available);

  /** Loads once scrolled into view, and again when the image changes. */
  $effect(() => {
    void modified;
    if (!wanted) return;
    const source = id;
    let created: string | null = null;
    let cancelled = false;

    const load = async () => {
      try {
        const bytes = await thumbnail(source);
        if (cancelled || bytes.byteLength === 0) return;
        created = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
        url = created;
      } catch {
        // The generic icon stays; a preview is never worth an error message.
      }
    };
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        observer.disconnect();
        void load();
      }
    });
    observer.observe(frame);

    return () => {
      cancelled = true;
      observer.disconnect();
      url = null;
      if (created) URL.revokeObjectURL(created);
    };
  });
</script>

<span class="preview" bind:this={frame} style:width="{size}px" style:height="{size}px">
  {#if url}
    <img src={url} alt="" draggable="false" />
  {:else}
    <Icon
      name={!item.available ? "missing" : item.isDir ? "folder" : "file"}
      size={Math.round(size / 2)}
    />
  {/if}
</span>

<style>
  .preview {
    display: grid;
    flex: none;
    place-items: center;
    overflow: hidden;
    border-radius: 6px;
    background: var(--paper);
    color: var(--muted);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
</style>
