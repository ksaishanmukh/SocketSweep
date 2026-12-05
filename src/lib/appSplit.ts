import type { AppUsage, SizeMetric } from "../api";
import { sizeOf } from "./size";

export type SplitKey = "folders" | "app" | "data" | "cache";

export interface SplitPart {
  key: SplitKey;
  label: string;
  /** What the part is, for a tooltip. */
  hint: string;
  bytes: number;
}

/** The theme-following colour of a part; the tokens are defined beside the category colours. */
export function splitColor(key: SplitKey): string {
  return `var(--split-${key})`;
}

/**
 * Where an app's bytes are, in the order the legend reads: its folders on shared
 * storage, then what only the phone can see of its own storage. Empty parts are
 * left out. Without internal figures there is just the folders.
 */
export function splitParts(app: AppUsage, metric: SizeMetric): SplitPart[] {
  const parts: SplitPart[] = [
    {
      key: "folders",
      label: "On storage",
      hint: "Its folders under Android/data, media and obb",
      bytes: sizeOf(app.folders, metric),
    },
  ];
  if (app.internal) {
    parts.push(
      { key: "app", label: "App", hint: "The installed app itself", bytes: app.internal.app },
      { key: "data", label: "Data", hint: "What the app saved", bytes: app.internal.data },
      {
        key: "cache",
        label: "Cache",
        hint: "Temporary data it can rebuild",
        bytes: app.internal.cache,
      },
    );
  }
  return parts.filter((p) => p.bytes > 0);
}
