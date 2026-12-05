import type { Volume } from "../api";
import { formatBytes } from "./format";

/** Bump on a shape change; old data then reads as no choices made. */
const STORAGE_KEY = "socketsweep.volumes.v1";

/** Which volume was scanned last on each phone, by serial. */
type Choices = Record<string, string>;

/** Reads stored JSON entry by entry, so one bad entry costs only itself. */
export function parseChoices(text: string | null): Choices {
  let data: unknown;
  try {
    data = text === null ? null : JSON.parse(text);
  } catch {
    return {};
  }
  if (typeof data !== "object" || data === null || Array.isArray(data)) return {};
  return Object.fromEntries(
    Object.entries(data).filter((entry): entry is [string, string] => typeof entry[1] === "string"),
  );
}

function readChoices(): Choices {
  try {
    return parseChoices(window.localStorage.getItem(STORAGE_KEY));
  } catch {
    return {};
  }
}

/** The root last chosen for this phone, if any; storage can be missing or refuse access. */
export function readVolumeChoice(serial: string): string | null {
  return readChoices()[serial] ?? null;
}

/** Remembers the volume chosen for this phone, leaving other phones' choices as stored. */
export function storeVolumeChoice(serial: string, root: string) {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify({ ...readChoices(), [serial]: root }));
  } catch {
    // Not remembering a choice is no reason to disturb anyone.
  }
}

/**
 * The volume to start on: the remembered one while the phone still has it
 * (a card may have been taken out since), otherwise the internal storage.
 */
export function chooseVolume(volumes: Volume[], remembered: string | null): Volume | null {
  return (
    volumes.find((v) => v.root === remembered) ??
    volumes.find((v) => v.kind === "internal") ??
    volumes[0] ??
    null
  );
}

/** "12.0 GB free of 64.0 GB", or what is known of it; null when the phone gave no sizes. */
export function spaceLine(volume: Volume): string | null {
  if (volume.free !== null && volume.total !== null) {
    return `${formatBytes(volume.free)} free of ${formatBytes(volume.total)}`;
  }
  if (volume.free !== null) return `${formatBytes(volume.free)} free`;
  if (volume.total !== null) return `${formatBytes(volume.total)} in all`;
  return null;
}
