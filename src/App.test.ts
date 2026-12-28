import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Item } from "./lib/ipc";

const bridge = vi.hoisted(() => ({
  invoke: vi.fn(),
  listeners: new Map<string, (event: { payload: unknown }) => void>(),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: bridge.invoke }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, handler: (event: { payload: unknown }) => void) => {
    bridge.listeners.set(name, handler);
    return () => bridge.listeners.delete(name);
  },
}));

// Loaded per test: the store is a singleton, and Svelte must come from the same module graph.
let ui: typeof import("@testing-library/svelte");

const item = (id: string, extra: Partial<Item> = {}): Item => ({
  id,
  name: `${id}.txt`,
  extension: "txt",
  location: `C:\\Work\\${id}.txt`,
  sizeBytes: 2048,
  isDir: false,
  available: true,
  hasPreview: false,
  modified: 1,
  ...extra,
});

const emit = (name: string, payload: unknown) => bridge.listeners.get(name)?.({ payload });
const calls = (name: string) => bridge.invoke.mock.calls.filter(([command]) => command === name);

async function open(items: Item[], options: { compactMode?: boolean; notice?: string } = {}) {
  let settings = { alwaysOnTop: true, theme: "system", compactMode: options.compactMode ?? false };
  bridge.invoke.mockImplementation(async (command: string, args?: { patch?: object }) => {
    if (command === "initial_state") {
      return { shelf: { revision: 1, items }, settings, notice: options.notice ?? null };
    }
    if (command === "update_settings") return (settings = { ...settings, ...args?.patch });
    if (command === "start_drag") return { dropped: true, missing: 0 };
    return undefined;
  });
  vi.resetModules();
  ui = await import("@testing-library/svelte");
  const { default: App } = await import("./App.svelte");
  ui.render(App);
  await ui.screen.findAllByRole("button");
}

beforeEach(() => {
  Element.prototype.scrollIntoView = vi.fn();
  vi.stubGlobal(
    "IntersectionObserver",
    class {
      observe() {}
      disconnect() {}
    },
  );
});
afterEach(() => {
  ui.cleanup();
  bridge.invoke.mockReset();
  bridge.listeners.clear();
});

const press = (name: string, init: PointerEventInit = {}) =>
  ui.fireEvent.pointerDown(ui.screen.getByRole("option", { name: new RegExp(name) }), {
    button: 0,
    buttons: 1,
    ...init,
  });
const move = (distance: number, buttons = 1) =>
  ui.fireEvent.pointerMove(window, { clientX: distance, buttons });

it("shows the empty state and opens the picker", async () => {
  await open([]);
  expect(ui.screen.getByText("Drop files here to keep them within reach.")).toBeTruthy();
  await ui.fireEvent.click(ui.screen.getAllByRole("button", { name: "Add files" })[0]!);
  expect(calls("pick_files")).toHaveLength(1);
});

it("lists files and explains unavailable ones", async () => {
  await open([item("a"), item("b", { available: false })]);
  expect(ui.screen.getByText("2 files")).toBeTruthy();
  expect(ui.screen.getByText("TXT · 2.0 KB")).toBeTruthy();
  expect(
    ui.screen.getByText("This file is no longer available. It may have been moved or deleted."),
  ).toBeTruthy();
});

it("starts a drag only after the pointer moves with the button held", async () => {
  await open([item("a"), item("b")]);
  await press("a.txt");
  await move(3);
  expect(calls("start_drag")).toHaveLength(0);
  await move(10);
  expect(calls("start_drag")).toEqual([["start_drag", { ids: ["a"] }]]);
  await move(40);
  expect(calls("start_drag")).toHaveLength(1);
});

it("drags the whole selection in shelf order", async () => {
  await open([item("a"), item("b"), item("c")]);
  await press("c.txt");
  await ui.fireEvent.pointerUp(window);
  await press("a.txt", { ctrlKey: true });
  await ui.fireEvent.pointerUp(window);
  await press("c.txt");
  await move(10);
  expect(calls("start_drag")).toEqual([["start_drag", { ids: ["a", "c"] }]]);
});

it("works from the keyboard", async () => {
  await open([item("a"), item("b"), item("c")]);
  const list = ui.screen.getByRole("listbox");
  await ui.fireEvent.keyDown(list, { key: "ArrowDown" });
  await ui.fireEvent.keyDown(list, { key: "ArrowDown", shiftKey: true });
  expect(ui.screen.getByText("2 selected")).toBeTruthy();
  await ui.fireEvent.keyDown(list, { key: "Enter" });
  expect(calls("reveal_item")).toEqual([["reveal_item", { id: "b" }]]);
  await ui.fireEvent.keyDown(list, { key: "a", ctrlKey: true });
  await ui.fireEvent.keyDown(list, { key: "Delete" });
  expect(calls("remove_items")).toEqual([["remove_items", { ids: ["a", "b", "c"] }]]);
});

it("removes one row, or the whole selection from a selected row", async () => {
  await open([item("a"), item("b"), item("c")]);
  const remove = (name: string) =>
    ui.fireEvent.click(ui.screen.getByRole("button", { name, hidden: true }));
  await remove("Remove c.txt from shelf");
  await press("a.txt");
  await ui.fireEvent.pointerUp(window);
  await press("b.txt", { shiftKey: true });
  await ui.fireEvent.pointerUp(window);
  await ui.fireEvent.click(
    ui.screen.getAllByRole("button", { name: "Remove 2 selected from shelf", hidden: true })[0]!,
  );
  expect(calls("remove_items")).toEqual([
    ["remove_items", { ids: ["c"] }],
    ["remove_items", { ids: ["a", "b"] }],
  ]);
});

it("ignores snapshots older than the current one", async () => {
  await open([item("a")]);
  emit("shelf-changed", { revision: 3, items: [item("a"), item("b")] });
  await ui.screen.findByText("2 files");
  emit("shelf-changed", { revision: 2, items: [] });
  await Promise.resolve();
  expect(ui.screen.getByText("2 files")).toBeTruthy();
});

it("shows errors from Rust and startup notices", async () => {
  await open([item("a")], { notice: "Restored." });
  expect(ui.screen.getByRole("status").textContent).toContain("Restored.");
  bridge.invoke.mockRejectedValueOnce("The folder could not be opened.");
  await ui.fireEvent.click(ui.screen.getByRole("button", { name: "Show a.txt in folder", hidden: true }));
  await ui.screen.findByText("The folder could not be opened.");
});

it("drags everything from the compact view and leaves it for settings", async () => {
  await open([item("a"), item("b")], { compactMode: true });
  await ui.fireEvent.pointerDown(ui.screen.getByRole("group", { name: "2 files" }), { button: 0 });
  await move(10);
  expect(calls("start_drag")).toEqual([["start_drag", { ids: ["a", "b"] }]]);

  emit("open-settings", null);
  await ui.fireEvent.click(await ui.screen.findByRole("radio", { name: "Dark" }));
  await ui.waitFor(() => expect(document.documentElement.dataset.theme).toBe("dark"));
  expect(calls("update_settings")).toEqual([
    ["update_settings", { patch: { compactMode: false } }],
    ["update_settings", { patch: { theme: "dark" } }],
  ]);
});

it("highlights the shelf while files are dragged over it", async () => {
  await open([]);
  emit("drag-over", true);
  await ui.screen.findByText("Release to add");
});
