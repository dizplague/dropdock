import type { Item } from "./ipc";

const UNITS = ["KB", "MB", "GB", "TB"];

/** Binary units, as Explorer shows them. */
export function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  let value = bytes / 1024;
  let unit = 0;
  // 1023.95 would otherwise round to "1024.0 KB".
  while (value >= 1023.95 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value < 10 ? value.toFixed(1) : Math.round(value)} ${UNITS[unit]}`;
}

export function describe(item: Item): string {
  if (item.isDir) return "Folder";
  const type = item.extension ? item.extension.toUpperCase() : "File";
  return `${type} · ${formatSize(item.sizeBytes)}`;
}

export const countLabel = (count: number) => (count === 1 ? "1 file" : `${count} files`);
