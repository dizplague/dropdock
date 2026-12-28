/** Interface state. Rust owns the shelf; this mirrors the latest snapshot. */

import * as ipc from "../lib/ipc";
import * as selecting from "../lib/selection";

const NOTICE_MS = 4000;
/** Limits availability checks when the pointer crosses the window repeatedly. */
const REFRESH_INTERVAL_MS = 2000;

export class ShelfStore {
  items = $state.raw<ipc.Item[]>([]);
  selection = $state.raw<selecting.Selection>(selecting.NONE);
  settings = $state.raw<ipc.Settings>({ alwaysOnTop: true, theme: "glass", compactMode: false });
  notice = $state.raw<ipc.Notice | null>(null);
  dropTarget = $state(false);
  settingsOpen = $state(false);
  ready = $state(false);

  readonly order = $derived(this.items.map((item) => item.id));
  readonly selectedIds = $derived(this.order.filter((id) => this.selection.ids.has(id)));

  #revision = -1;
  #lastRefresh = 0;
  #noticeTimer: ReturnType<typeof setTimeout> | undefined;

  /** Subscribes before loading so no change is missed. Returns a cleanup function. */
  async start(): Promise<() => void> {
    const stops = await Promise.all([
      ipc.on("shelf-changed", (view) => this.apply(view)),
      ipc.on("drag-over", (over) => (this.dropTarget = over)),
      ipc.on("notice", (notice) => this.show(notice)),
      ipc.on("open-settings", () => void this.openSettings()),
    ]);
    await this.run(async () => {
      const initial = await ipc.initialState();
      this.settings = initial.settings;
      this.apply(initial.shelf);
      if (initial.notice) this.show({ tone: "error", text: initial.notice });
    });
    this.ready = true;
    return () => stops.forEach((stop) => stop());
  }

  apply(view: ipc.ShelfView): void {
    if (view.revision < this.#revision) return;
    this.#revision = view.revision;
    const before = this.order;
    this.items = view.items;
    this.selection = selecting.prune(this.selection, before, this.order);
  }

  show(notice: ipc.Notice): void {
    clearTimeout(this.#noticeTimer);
    this.notice = notice;
    this.#noticeTimer = setTimeout(() => (this.notice = null), NOTICE_MS);
  }

  refresh(): void {
    const now = Date.now();
    if (now - this.#lastRefresh < REFRESH_INTERVAL_MS) return;
    this.#lastRefresh = now;
    void this.run(ipc.refreshShelf);
  }

  pick = () => this.run(ipc.pickFiles);
  clear = () => this.run(ipc.clearShelf);
  hide = () => this.run(ipc.hideShelf);
  reveal = (id: string) => this.run(() => ipc.revealItem(id));

  removeSelected = () => {
    const ids = this.selectedIds;
    return ids.length > 0 ? this.run(() => ipc.removeItems(ids)) : Promise.resolve();
  };

  /** Removes the whole selection if `id` is part of it, otherwise just that item. */
  removeItem = (id: string) =>
    this.selection.ids.has(id) ? this.removeSelected() : this.run(() => ipc.removeItems([id]));

  /** Drags the whole selection if `id` is part of it, otherwise just that item. */
  dragItem(id: string): Promise<void> {
    if (!this.selection.ids.has(id)) this.selection = selecting.only(id);
    return this.drag(this.selectedIds);
  }

  drag(ids: string[]): Promise<void> {
    return this.run(async () => {
      const { missing } = await ipc.startDrag(ids);
      if (missing > 0) {
        const files = missing === 1 ? "1 unavailable file was" : `${missing} unavailable files were`;
        this.show({ tone: "error", text: `${files} left out.` });
        await ipc.refreshShelf();
      }
    });
  }

  change = (patch: Partial<ipc.Settings>) =>
    this.run(async () => {
      this.settings = await ipc.updateSettings(patch);
    });

  clearThumbnails = () =>
    this.run(async () => {
      await ipc.clearThumbnails();
      this.show({ tone: "info", text: "Thumbnail cache cleared." });
    });

  /** Settings do not fit in the compact view. */
  async openSettings(): Promise<void> {
    if (this.settings.compactMode) await this.change({ compactMode: false });
    this.settingsOpen = true;
  }

  /** Shows a rejected command to the user; Rust sends ready-made messages. */
  private async run(action: () => Promise<unknown>): Promise<void> {
    try {
      await action();
    } catch (error) {
      this.show({
        tone: "error",
        text: typeof error === "string" ? error : "Something went wrong.",
      });
    }
  }
}

export const shelf = new ShelfStore();
