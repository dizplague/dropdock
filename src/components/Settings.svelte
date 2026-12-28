<script lang="ts">
  import type { Theme } from "../lib/ipc";
  import { shelf } from "../stores/shelf.svelte";
  import Icon from "./Icon.svelte";

  const THEMES: { value: Theme; label: string }[] = [
    { value: "glass", label: "Glass" },
    { value: "system", label: "System" },
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
  ];

  const close = () => (shelf.settingsOpen = false);
  const focus = (element: HTMLElement) => {
    element.focus();
  };
</script>

<svelte:window onkeydown={(event) => event.key === "Escape" && close()} />

<header data-tauri-drag-region>
  <button class="icon" title="Back" aria-label="Back to the shelf" onclick={close} {@attach focus}>
    <Icon name="back" />
  </button>
  <h1 data-tauri-drag-region>Settings</h1>
</header>

<main>
  <label class="row">
    <span>Always on top</span>
    <input
      type="checkbox"
      checked={shelf.settings.alwaysOnTop}
      onchange={(event) => shelf.change({ alwaysOnTop: event.currentTarget.checked })}
    />
  </label>

  <fieldset>
    <legend>Theme</legend>
    {#each THEMES as { value, label } (value)}
      <label>
        <input
          type="radio"
          name="theme"
          {value}
          checked={shelf.settings.theme === value}
          onchange={() => shelf.change({ theme: value })}
        />
        {label}
      </label>
    {/each}
  </fieldset>

  <div class="row">
    <span>Thumbnail cache</span>
    <button class="outlined" onclick={shelf.clearThumbnails}>Clear</button>
  </div>
</main>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px;
    border-bottom: 1px solid var(--border);
  }
  h1 {
    flex: 1;
    margin: 0;
    font-size: 13px;
    font-weight: 600;
  }
  main {
    display: grid;
    gap: 8px;
    padding: 10px;
    overflow-y: auto;
  }
  .row,
  fieldset {
    padding: 12px;
    border: 1px solid var(--card-border);
    border-radius: var(--radius);
    background: var(--card);
    box-shadow: var(--card-gloss);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    margin: 0;
  }
  legend {
    float: left;
    width: 100%;
    padding: 0;
  }
  fieldset label {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  input {
    margin: 0;
    accent-color: var(--accent);
  }
  .outlined {
    border-color: var(--control);
  }
</style>
