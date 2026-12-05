import type { Volume } from "../../../api";
import { spaceLine } from "../../../lib/volumes";

/**
 * Which storage to scan, as radio buttons under the phone: one row per
 * volume with how full it is. Shown only when there is a choice to make.
 */
export function VolumePicker({
  volumes,
  value,
  onChange,
}: {
  volumes: Volume[];
  /** The `root` of the chosen volume. */
  value: string;
  onChange: (root: string) => void;
}) {
  return (
    <fieldset className="mt-4 min-w-0 border-0 p-0 m-0">
      <legend className="mb-2 p-0 text-[12.5px] text-muted">Storage to scan</legend>
      <div className="flex flex-col gap-1.5">
        {volumes.map((v) => (
          <VolumeOption key={v.root} volume={v} checked={v.root === value} onChange={onChange} />
        ))}
      </div>
    </fieldset>
  );
}

function VolumeOption({
  volume,
  checked,
  onChange,
}: {
  volume: Volume;
  checked: boolean;
  onChange: (root: string) => void;
}) {
  const space = spaceLine(volume);
  return (
    <label
      className={`flex items-center gap-3 px-3 py-2 rounded-xl border cursor-pointer transition-colors ${
        checked ? "border-accent bg-sunk" : "border-line hover:border-accent"
      }`}
    >
      <input
        type="radio"
        name="volume"
        value={volume.root}
        checked={checked}
        onChange={() => onChange(volume.root)}
      />
      <span className="min-w-0">
        <span className="block text-[13.5px] font-medium text-fg truncate">{volume.label}</span>
        {space && <span className="block text-[12px] text-muted truncate">{space}</span>}
      </span>
    </label>
  );
}
