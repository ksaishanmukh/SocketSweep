// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Volume } from "../api";
import {
  chooseVolume,
  parseChoices,
  readVolumeChoice,
  spaceLine,
  storeVolumeChoice,
} from "./volumes";

beforeEach(() => window.localStorage.clear());
afterEach(() => vi.restoreAllMocks());

const GB = 1024 ** 3;

function volume(over: Partial<Volume> = {}): Volume {
  return {
    root: "/sdcard",
    label: "Internal storage",
    kind: "internal",
    total: 128 * GB,
    free: 32 * GB,
    ...over,
  };
}

const card = volume({ root: "/storage/1A2B-3C4D", label: "SD card", kind: "sdCard" });

describe("remembered choices", () => {
  it("keeps one choice per phone", () => {
    storeVolumeChoice("A", "/storage/1A2B-3C4D");
    storeVolumeChoice("B", "/sdcard");
    storeVolumeChoice("B", "/storage/5E6F-7A8B");

    expect(readVolumeChoice("A")).toBe("/storage/1A2B-3C4D");
    expect(readVolumeChoice("B")).toBe("/storage/5E6F-7A8B");
    expect(readVolumeChoice("C")).toBeNull();
  });

  it.each([null, "", "not json", "42", "[]", "null"])("reads %j as no choices", (text) => {
    expect(parseChoices(text)).toEqual({});
  });

  it("drops entries that are not roots", () => {
    expect(parseChoices(JSON.stringify({ A: "/sdcard", B: 3, C: null }))).toEqual({
      A: "/sdcard",
    });
  });

  it("forgets quietly when storage refuses", () => {
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("denied");
    });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("denied");
    });

    expect(() => storeVolumeChoice("A", "/sdcard")).not.toThrow();
    expect(readVolumeChoice("A")).toBeNull();
  });
});

describe("chooseVolume", () => {
  const volumes = [volume(), card];

  it("starts on the internal storage", () => {
    expect(chooseVolume(volumes, null)?.root).toBe("/sdcard");
  });

  it("starts on the remembered volume while the phone still has it", () => {
    expect(chooseVolume(volumes, "/storage/1A2B-3C4D")?.root).toBe("/storage/1A2B-3C4D");
    expect(chooseVolume(volumes, "/storage/GONE-0000")?.root).toBe("/sdcard");
  });

  it("has nothing to choose from an empty list", () => {
    expect(chooseVolume([], null)).toBeNull();
  });
});

describe("spaceLine", () => {
  it("says how much is free of the whole", () => {
    expect(spaceLine(volume())).toBe("32.0 GB free of 128.0 GB");
  });

  it("says what it knows", () => {
    expect(spaceLine(volume({ total: null }))).toBe("32.0 GB free");
    expect(spaceLine(volume({ free: null }))).toBe("128.0 GB in all");
    expect(spaceLine(volume({ free: null, total: null }))).toBeNull();
  });
});
