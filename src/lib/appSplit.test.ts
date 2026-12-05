import { describe, expect, it } from "vitest";
import type { AppUsage } from "../api";
import { splitColor, splitParts } from "./appSplit";

function usage(over: Partial<AppUsage> = {}): AppUsage {
  return {
    package: "com.example",
    label: null,
    installed: true,
    hasIcon: false,
    size: { apparent: 1000, disk: 1200 },
    files: 1,
    node: null,
    folders: { apparent: 1000, disk: 1200 },
    internal: null,
    ...over,
  };
}

describe("splitParts", () => {
  it("is just the folders, by the chosen measure, until the phone gives internal figures", () => {
    expect(splitParts(usage(), "disk").map((p) => [p.key, p.bytes])).toEqual([["folders", 1200]]);
    expect(splitParts(usage(), "apparent").map((p) => [p.key, p.bytes])).toEqual([
      ["folders", 1000],
    ]);
  });

  it("adds app, data and cache in that order and leaves empty parts out", () => {
    const parts = splitParts(
      usage({ internal: { app: 500, data: 0, cache: 40 }, size: { apparent: 1540, disk: 1740 } }),
      "disk",
    );
    expect(parts.map((p) => [p.key, p.bytes])).toEqual([
      ["folders", 1200],
      ["app", 500],
      ["cache", 40],
    ]);
  });

  it("has nothing to show for an app of zero bytes", () => {
    const empty = { apparent: 0, disk: 0 };
    expect(splitParts(usage({ folders: empty, size: empty }), "disk")).toEqual([]);
  });

  it("colours every part from a theme token", () => {
    expect(splitColor("cache")).toBe("var(--split-cache)");
  });
});
