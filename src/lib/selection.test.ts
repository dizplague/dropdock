import { describe, expect, it } from "vitest";
import { all, choose, destination, NONE, only, prune } from "./selection";

const order = ["a", "b", "c", "d"];
const plain = { toggle: false, range: false };
const ctrl = { toggle: true, range: false };
const shift = { toggle: false, range: true };

describe("choose", () => {
  it("selects a single item", () => {
    expect([...choose(all(NONE, order), order, "b", plain).ids]).toEqual(["b"]);
  });

  it("toggles with Ctrl", () => {
    const two = choose(only("a"), order, "c", ctrl);
    expect([...two.ids]).toEqual(["a", "c"]);
    expect([...choose(two, order, "a", ctrl).ids]).toEqual(["c"]);
  });

  it("selects ranges in both directions from a fixed anchor", () => {
    const down = choose(only("b"), order, "d", shift);
    expect([...down.ids]).toEqual(["b", "c", "d"]);
    expect([...choose(down, order, "a", shift).ids]).toEqual(["a", "b"]);
  });

  it("treats Shift without an anchor as a plain click", () => {
    expect([...choose(NONE, order, "c", shift).ids]).toEqual(["c"]);
  });
});

describe("destination", () => {
  it("moves and stops at the ends", () => {
    expect(destination(NONE, order, "ArrowDown")).toBe("a");
    expect(destination(NONE, order, "ArrowUp")).toBe("d");
    expect(destination(only("d"), order, "ArrowDown")).toBe("d");
    expect(destination(only("a"), order, "ArrowUp")).toBe("a");
    expect(destination(only("b"), order, "End")).toBe("d");
    expect(destination(only("b"), order, "x")).toBeNull();
    expect(destination(NONE, [], "ArrowDown")).toBeNull();
  });
});

describe("prune", () => {
  it("moves the active item to the next neighbour, then the previous one", () => {
    expect(prune(only("b"), order, ["a", "c", "d"]).active).toBe("c");
    expect(prune(only("d"), order, ["a", "b", "c"]).active).toBe("c");
    expect(prune(only("a"), ["a"], [])).toEqual(NONE);
  });
});
