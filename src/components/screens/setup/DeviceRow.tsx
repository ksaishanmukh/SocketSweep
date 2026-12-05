import type { ReactNode } from "react";
import type { Device } from "../../../api";
import { IconPhone } from "../../icons";

/** The phone tile, its name, and a caller-supplied line under the name. */
export function DeviceRow({
  model,
  tone = "accent",
  children,
}: {
  model: string;
  tone?: "accent" | "warn";
  children: ReactNode;
}) {
  return (
    <div className="flex items-center gap-3.5 min-w-0 text-left">
      <span
        className={`w-11 h-11 rounded-xl bg-sunk flex items-center justify-center shrink-0
          ${tone === "warn" ? "text-warn" : "text-accent"}`}
      >
        <IconPhone size={22} />
      </span>
      <span className="min-w-0">
        <span className="block text-[15px] font-semibold text-fg truncate">{model}</span>
        <span className="block mt-0.5 text-[12.5px] text-muted truncate">{children}</span>
      </span>
    </div>
  );
}

/** How a usable phone is attached, with the serial: a cable, or Wi-Fi. */
export function LinkLine({ device }: { device: Pick<Device, "serial" | "wireless"> }) {
  return (
    <>
      <span className="inline-block w-[7px] h-[7px] rounded-full bg-ok mr-1.5" aria-hidden />
      {device.wireless ? (
        <>
          <span className="inline-flex items-center gap-1 mr-1 px-1.5 rounded bg-sunk text-accent text-[11.5px] font-medium align-[1px]">
            <WifiMark />
            Wi-Fi
          </span>
          Connected over Wi-Fi
        </>
      ) : (
        "Connected over USB"
      )}{" "}
      · <span className="font-mono">{device.serial}</span>
    </>
  );
}

function WifiMark() {
  return (
    <svg
      width="12"
      height="12"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      strokeLinecap="round"
      aria-hidden
    >
      <path d="M1.8 6.2a8.5 8.5 0 0 1 12.4 0M4 8.6a5.4 5.4 0 0 1 8 0M6.2 11a2.3 2.3 0 0 1 3.6 0" />
      <circle cx="8" cy="13" r=".6" fill="currentColor" />
    </svg>
  );
}
