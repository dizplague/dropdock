import { expect, it } from "vitest";
import { formatSize } from "./format";

it.each([
  [0, "0 B"],
  [1023, "1023 B"],
  [1024, "1.0 KB"],
  [20480, "20 KB"],
  [1048575, "1.0 MB"],
  [5 * 1024 ** 3, "5.0 GB"],
])("formats %i bytes", (bytes, expected) => {
  expect(formatSize(bytes)).toBe(expected);
});
