import { useState, type FormEvent } from "react";
import { commands, type WirelessService } from "../../../api";
import { useAttempt, useWirelessServices } from "../../../hooks/useWireless";
import { looksLikeAddress } from "../../../lib/wireless";
import { Field, PrimaryButton, StatusLine } from "./Field";

/** Step 2: attach the paired phone, from the list the network offers or by typing its address. */
export function ConnectStep({
  pairedWith,
  onConnected,
  onBack,
}: {
  /** The pairing address, when this follows a pairing just done. */
  pairedWith: string | null;
  onConnected: () => void;
  onBack: () => void;
}) {
  const [address, setAddress] = useState("");
  const services = useWirelessServices(true);
  const { attempt, run } = useAttempt();
  const working = attempt.status === "working";

  const connect = async (target: string) => {
    const connected = await run(async () => {
      await commands.connectWireless({ address: target });
      return `Connected to ${target}. It is in the list above.`;
    });
    if (connected) onConnected();
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (looksLikeAddress(address) && !working) void connect(address.trim());
  };

  return (
    <div>
      <h2 className="text-[15px] font-semibold text-fg">Connect over Wi-Fi</h2>
      {pairedWith && <p className="mt-2 text-[14px] text-ok">Paired with {pairedWith}.</p>}
      <p className="mt-3 text-[14px] text-fg">
        <span className="font-semibold">Step 2.</span> Go back to the Wireless debugging screen. Its
        “IP address & port” is not the same as the one you just used.
      </p>
      <Found services={services} disabled={working} onPick={(s) => void connect(s.address)} />
      <form onSubmit={submit}>
        <Field
          label="IP address & port"
          value={address}
          onChange={setAddress}
          placeholder="192.168.1.20:37099"
          autoFocus
        />
        <PrimaryButton disabled={!looksLikeAddress(address) || working}>
          {working ? "Connecting…" : "Connect"}
        </PrimaryButton>
      </form>
      <StatusLine attempt={attempt} working="Connecting to the phone…" />
      <button
        type="button"
        onClick={onBack}
        className="mt-1 text-[13px] text-accent hover:underline"
      >
        Pair another phone
      </button>
    </div>
  );
}

function Found({
  services,
  disabled,
  onPick,
}: {
  services: WirelessService[];
  disabled: boolean;
  onPick: (service: WirelessService) => void;
}) {
  if (services.length === 0) return null;
  return (
    <div className="mt-3">
      <h3 className="text-[13px] font-medium text-fg">Found on this Wi-Fi</h3>
      <ul className="mt-1.5 flex flex-col gap-1.5">
        {services.map((s) => (
          <li
            key={s.address}
            className="flex items-center gap-3 rounded-lg border border-line px-3 py-2"
          >
            <span className="min-w-0 flex-1">
              <span className="block truncate font-mono text-[13px] text-fg">{s.address}</span>
              <span className="block truncate text-[12px] text-muted">{s.name}</span>
            </span>
            <button
              type="button"
              disabled={disabled}
              onClick={() => onPick(s)}
              aria-label={`Connect to ${s.address}`}
              className="h-8 px-3 rounded-lg bg-accent text-on-accent text-[13px] font-semibold hover:opacity-90 disabled:bg-sunk disabled:text-faint"
            >
              Connect
            </button>
          </li>
        ))}
      </ul>
      <p className="mt-2 text-[12px] text-faint">Or type the address:</p>
    </div>
  );
}
