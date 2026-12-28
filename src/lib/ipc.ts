/** Typed access to the Rust side. Only item IDs are sent, never paths. */

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface Item {
  id: string;
  name: string;
  extension: string | null;
  location: string;
  sizeBytes: number;
  isDir: boolean;
  available: boolean;
  hasPreview: boolean;
  modified: number;
}

export interface ShelfView {
  revision: number;
  items: Item[];
}

export type Theme = "glass" | "system" | "light" | "dark";

export interface Settings {
  alwaysOnTop: boolean;
  theme: Theme;
  compactMode: boolean;
}

export interface Notice {
  tone: "info" | "error";
  text: string;
}

export interface InitialState {
  shelf: ShelfView;
  settings: Settings;
  notice: string | null;
}

export const initialState = () => invoke<InitialState>("initial_state");
export const refreshShelf = () => invoke<void>("refresh_shelf");
export const pickFiles = () => invoke<void>("pick_files");
export const removeItems = (ids: string[]) => invoke<void>("remove_items", { ids });
export const clearShelf = () => invoke<void>("clear_shelf");
export const revealItem = (id: string) => invoke<void>("reveal_item", { id });
export const startDrag = (ids: string[]) =>
  invoke<{ dropped: boolean; missing: number }>("start_drag", { ids });
export const thumbnail = (id: string) => invoke<ArrayBuffer>("thumbnail", { id });
export const updateSettings = (patch: Partial<Settings>) =>
  invoke<Settings>("update_settings", { patch });
export const clearThumbnails = () => invoke<void>("clear_thumbnails");
export const hideShelf = () => invoke<void>("hide_shelf");

interface Events {
  "shelf-changed": ShelfView;
  "drag-over": boolean;
  "open-settings": null;
  notice: Notice;
}

export const on = <K extends keyof Events>(
  name: K,
  handle: (payload: Events[K]) => void,
): Promise<UnlistenFn> => listen<Events[K]>(name, (event) => handle(event.payload));
