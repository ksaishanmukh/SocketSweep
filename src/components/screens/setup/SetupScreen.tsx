import { useState } from "react";
import type { Device, Volume } from "../../../api";
import { useDevices } from "../../../hooks/useDevices";
import { useVolumes } from "../../../hooks/useVolumes";
import { chooseVolume, readVolumeChoice, storeVolumeChoice } from "../../../lib/volumes";
import { BrandIcon } from "../../common/BrandIcon";
import { Blocked } from "./Blocked";
import { ConnectingSteps } from "./ConnectingSteps";
import { DeviceRow, LinkLine } from "./DeviceRow";
import { NoDeviceSteps } from "./NoDeviceSteps";
import { VolumePicker } from "./VolumePicker";
import { WifiPanel } from "./WifiPanel";

const WIFI_PANEL_ID = "wifi-panel";

export function SetupScreen({
  onConnect,
  loading,
  status = "Connecting…",
  version = null,
}: {
  onConnect: (serial?: string, volume?: Volume) => void;
  loading: boolean;
  /** What the host is doing while `loading`: connecting, then starting the scan. */
  status?: string;
  /** The app's own version, shown quietly at the foot. */
  version?: string | null;
}) {
  const { devices, problem, refresh } = useDevices(loading);
  const [wifiOpen, setWifiOpen] = useState(false);
  const usable = devices?.filter((d) => d.usable) ?? [];
  const blocked = devices?.find((d) => !d.usable);

  return (
    // Scrolls when taller than the window (the Wi-Fi panel can make it so);
    // auto margins centre it otherwise without clipping its top.
    <div className="flex-1 min-h-0 overflow-y-auto px-6 rise-in flex flex-col">
      <div className="w-full max-w-[420px] mx-auto my-auto py-10 flex flex-col items-center">
        <BrandIcon size={72} />
        <h1 className="mt-5 text-[28px] font-bold tracking-tight text-fg">SocketSweep</h1>
        <p className="mt-1.5 mb-7 text-[15px] text-muted text-center">
          See what is filling your phone's storage.
        </p>

        <div className="w-full bg-panel border border-line rounded-2xl p-[22px]">
          {loading ? (
            <Connecting device={usable[0]} status={status} />
          ) : (
            <Idle usable={usable} blocked={blocked} onConnect={onConnect} />
          )}
        </div>

        {!loading && (
          <>
            <button
              type="button"
              onClick={() => setWifiOpen((open) => !open)}
              aria-expanded={wifiOpen}
              aria-controls={WIFI_PANEL_ID}
              className="mt-4 text-[13px] text-accent hover:underline"
            >
              {wifiOpen ? "Hide Wi-Fi setup" : "Connect over Wi-Fi"}
            </button>
            {wifiOpen && <WifiPanel id={WIFI_PANEL_ID} onConnected={refresh} />}
          </>
        )}

        {!loading && problem && (
          <p role="alert" className="mt-4 text-center text-xs text-warn">
            {problem}
          </p>
        )}
        <p className="mt-5 text-xs text-faint text-center">
          Works over USB or Wi-Fi. Nothing is installed on your phone. Android 11 or newer.
        </p>
        {version && <p className="mt-1 text-xs text-faint text-center">Version {version}</p>}
      </div>
    </div>
  );
}

function Connecting({ device, status }: { device?: Device; status: string }) {
  return (
    <>
      <DeviceRow model={device?.model ?? "Your phone"}>Getting ready to scan…</DeviceRow>
      <ConnectingSteps status={status} />
    </>
  );
}

function Idle({
  usable,
  blocked,
  onConnect,
}: {
  usable: Device[];
  blocked?: Device;
  onConnect: (serial?: string, volume?: Volume) => void;
}) {
  if (usable.length > 1) return <Picker devices={usable} onConnect={onConnect} />;
  if (usable.length === 1) {
    return <ReadyPhone key={usable[0].serial} device={usable[0]} onConnect={onConnect} />;
  }
  return blocked ? <Blocked device={blocked} /> : <NoDeviceSteps />;
}

/** The one usable phone, with a choice of storage when it has more than one. */
function ReadyPhone({
  device,
  onConnect,
}: {
  device: Device;
  onConnect: (serial?: string, volume?: Volume) => void;
}) {
  const volumes = useVolumes(device.serial) ?? [];
  const [picked, setPicked] = useState<string | null>(null);
  const chosen =
    volumes.length > 1 ? chooseVolume(volumes, picked ?? readVolumeChoice(device.serial)) : null;
  const choose = (root: string) => {
    setPicked(root);
    storeVolumeChoice(device.serial, root);
  };
  return (
    <>
      <DeviceRow model={device.model}>
        <LinkLine device={device} />
      </DeviceRow>
      {chosen && <VolumePicker volumes={volumes} value={chosen.root} onChange={choose} />}
      <button
        type="button"
        onClick={() => (chosen ? onConnect(device.serial, chosen) : onConnect())}
        className="mt-5 w-full h-[46px] rounded-xl bg-accent text-on-accent font-semibold text-[15px] hover:opacity-90"
      >
        Scan this phone
      </button>
    </>
  );
}

function Picker({
  devices,
  onConnect,
}: {
  devices: Device[];
  onConnect: (serial: string) => void;
}) {
  return (
    <div role="group" aria-label="Choose a phone">
      <h2 className="text-[15px] font-semibold text-fg">Choose a phone</h2>
      <ul className="mt-3 flex flex-col gap-2">
        {devices.map((d) => (
          <li key={d.serial}>
            <button
              type="button"
              onClick={() => onConnect(d.serial)}
              className="w-full p-3 rounded-xl border border-line hover:border-accent transition-colors"
            >
              <DeviceRow model={d.model}>
                <LinkLine device={d} />
              </DeviceRow>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
