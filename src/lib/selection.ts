/** Selection rules, matching Explorer. Pure functions over item IDs in shelf order. */

export interface Selection {
  readonly ids: ReadonlySet<string>;
  /** Where a Shift range starts. */
  readonly anchor: string | null;
  /** The item keyboard commands act on. */
  readonly active: string | null;
}

export interface Modifiers {
  toggle: boolean;
  range: boolean;
}

export const NONE: Selection = { ids: new Set(), anchor: null, active: null };

export const only = (id: string): Selection => ({ ids: new Set([id]), anchor: id, active: id });

export function choose(
  selection: Selection,
  order: readonly string[],
  id: string,
  { toggle, range }: Modifiers,
): Selection {
  if (range) {
    const from = selection.anchor === null ? -1 : order.indexOf(selection.anchor);
    const to = order.indexOf(id);
    if (from >= 0 && to >= 0) {
      const span = order.slice(Math.min(from, to), Math.max(from, to) + 1);
      const ids = new Set(toggle ? [...selection.ids, ...span] : span);
      return { ids, anchor: selection.anchor, active: id };
    }
  }
  if (toggle) {
    const ids = new Set(selection.ids);
    if (!ids.delete(id)) ids.add(id);
    return { ids, anchor: id, active: id };
  }
  return only(id);
}

export const all = (selection: Selection, order: readonly string[]): Selection => ({
  ids: new Set(order),
  anchor: order[0] ?? null,
  active: selection.active ?? order[0] ?? null,
});

/** The ID that arrow, Home and End keys lead to, or null for other keys. */
export function destination(
  selection: Selection,
  order: readonly string[],
  key: string,
): string | null {
  const last = order.length - 1;
  const current = selection.active === null ? -1 : order.indexOf(selection.active);
  switch (key) {
    case "ArrowDown":
      return order[Math.min(current + 1, last)] ?? null;
    case "ArrowUp":
      return order[current < 0 ? last : Math.max(current - 1, 0)] ?? null;
    case "Home":
      return order[0] ?? null;
    case "End":
      return order[last] ?? null;
    default:
      return null;
  }
}

/** Forgets items that left the shelf, moving the active item to its nearest neighbour. */
export function prune(
  selection: Selection,
  before: readonly string[],
  after: readonly string[],
): Selection {
  const kept = new Set(after);
  const keep = (id: string | null) => (id !== null && kept.has(id) ? id : null);
  let active = keep(selection.active);
  if (active === null && selection.active !== null) {
    const index = before.indexOf(selection.active);
    active =
      before.slice(index + 1).find((id) => kept.has(id)) ??
      before.slice(0, Math.max(index, 0)).findLast((id) => kept.has(id)) ??
      null;
  }
  return {
    ids: new Set([...selection.ids].filter((id) => kept.has(id))),
    anchor: keep(selection.anchor),
    active,
  };
}
