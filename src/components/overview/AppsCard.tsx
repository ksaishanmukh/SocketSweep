import type { AppStatsStatus, AppUsage, NodeRef, SizeMetric } from "../../api";
import { appName } from "../../lib/appIdentity";
import { splitColor, splitParts, type SplitPart } from "../../lib/appSplit";
import { formatBytes } from "../../lib/format";
import { sizeOf } from "../../lib/size";
import { AppIcon } from "../common/AppIcon";
import { Card } from "../common/Card";

/** Why the figures are folders only, said quietly; nothing while they are on their way or here. */
const STATS_NOTE: Partial<Record<AppStatsStatus, string>> = {
  pending: "Reading each app’s own storage from the phone…",
  denied:
    "This phone doesn’t let SocketSweep read apps’ own storage, so only their folders are counted.",
  unavailable: "Apps’ own storage isn’t available, so only their folders are counted.",
};

/**
 * Space each app uses: its folders under `Android/data`, `media` and `obb`
 * plus, when the phone says, its own storage (the app, its data, its cache),
 * ranked by the total. Bars are relative to the largest app, not the total:
 * the point is comparing apps, and a leading 40 GB game would flatten the rest.
 */
export function AppsCard({
  apps,
  metric,
  stats,
  onOpen,
}: {
  apps: AppUsage[];
  metric: SizeMetric;
  stats: AppStatsStatus;
  onOpen: (node: NodeRef) => void;
}) {
  const largest = apps.length > 0 ? sizeOf(apps[0].size, metric) : 0;
  const note = STATS_NOTE[stats];
  return (
    <Card id="space-by-app" title="Space by app">
      {apps.length === 0 ? (
        <p className="text-[13px] text-muted">
          No app folders found under Android/data, media or obb.
        </p>
      ) : (
        <ul className="-mx-2">
          {apps.map((app) => (
            <li key={app.package}>
              <AppEntry app={app} metric={metric} largest={largest} onOpen={onOpen} />
            </li>
          ))}
        </ul>
      )}
      {note && <p className="mt-2 text-[12px] text-muted">{note}</p>}
    </Card>
  );
}

function AppEntry({
  app,
  metric,
  largest,
  onOpen,
}: {
  app: AppUsage;
  metric: SizeMetric;
  largest: number;
  onOpen: (node: NodeRef) => void;
}) {
  const node = app.node;
  const body = <AppBody app={app} metric={metric} largest={largest} />;
  const style = "w-full flex items-center gap-3 px-2 py-1.5 rounded-lg text-left";
  // An app that keeps everything in its own storage has no folder to open.
  if (!node) return <div className={style}>{body}</div>;
  return (
    <button
      type="button"
      onClick={() => onOpen(node)}
      title={`Open the folder of ${appName(app)}`}
      className={`${style} hover:bg-sunk`}
    >
      {body}
    </button>
  );
}

function AppBody({ app, metric, largest }: { app: AppUsage; metric: SizeMetric; largest: number }) {
  const bytes = sizeOf(app.size, metric);
  const share = largest > 0 ? (bytes / largest) * 100 : 0;
  const parts = splitParts(app, metric);
  return (
    <>
      <AppIcon app={app} size={32} />
      <span className="min-w-0 flex-1">
        <span className="flex items-baseline gap-2">
          <span className="truncate text-[14px] font-semibold flex-1">{appName(app)}</span>
          <span className="num text-[13px] shrink-0">{formatBytes(bytes)}</span>
        </span>
        {app.label && (
          <span className="block truncate font-mono text-[11px] text-muted">{app.package}</span>
        )}
        <SplitBar parts={parts} share={share} />
        {app.internal && <SplitLegend parts={parts} />}
      </span>
    </>
  );
}

/** The bar, as long as the app's share of the largest, cut into its parts. */
function SplitBar({ parts, share }: { parts: SplitPart[]; share: number }) {
  return (
    <span className="block mt-1 h-1 rounded-full bg-sunk overflow-hidden" aria-hidden>
      <span
        className="flex h-full gap-px rounded-full overflow-hidden"
        style={{ width: `${Math.max(1, share)}%` }}
      >
        {parts.length === 0 ? (
          <span className="flex-1 bg-accent" />
        ) : (
          parts.map((p) => (
            <span
              key={p.key}
              className="h-full min-w-px"
              style={{ flexGrow: p.bytes, background: splitColor(p.key) }}
            />
          ))
        )}
      </span>
    </span>
  );
}

/** Names and sizes of the parts: the colours never carry the meaning alone. */
function SplitLegend({ parts }: { parts: SplitPart[] }) {
  return (
    <span className="mt-1 flex flex-wrap gap-x-3 gap-y-0.5 text-[11px] text-muted">
      {parts.map((p) => (
        <span key={p.key} title={p.hint} className="inline-flex items-center gap-1">
          <span
            className="w-2 h-2 rounded-full"
            style={{ background: splitColor(p.key) }}
            aria-hidden
          />
          <span>{p.label}</span>
          <span className="num">{formatBytes(p.bytes)}</span>
        </span>
      ))}
    </span>
  );
}
