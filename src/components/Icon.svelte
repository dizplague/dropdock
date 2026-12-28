<script lang="ts" module>
  const PATHS = {
    add: "M8 3v10M3 8h10",
    close: "M4 4l8 8M12 4l-8 8",
    compact: "M13 3 9 7M9 4v3h3M3 13l4-4M7 12V9H4",
    down: "M4 6l4 4 4-4",
    back: "M10 3 5 8l5 5",
    settings: "M2 5h7M13 5h1M2 11h1M7 11h7M9 5a2 2 0 1 0 4 0 2 2 0 1 0-4 0M3 11a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
    file: "M4 2h5l3 3v9H4zM9 2v3h3",
    folder: "M2 4h4l1.5 2H14v7H2z",
    missing: "M4 2h5l3 3v9H4zM8 6v3.5M8 11.5v.1",
  } as const;

  export type IconName = keyof typeof PATHS;
</script>

<script lang="ts">
  let { name, size = 16 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 16 16" aria-hidden="true">
  <path d={PATHS[name]} />
</svg>

<style>
  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
