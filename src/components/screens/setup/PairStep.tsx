import { useState, type FormEvent } from "react";
import { commands } from "../../../api";
import { useAttempt } from "../../../hooks/useWireless";
import { isPairingCode, looksLikeAddress } from "../../../lib/wireless";
import { Field, PrimaryButton, StatusLine } from "./Field";

/** Step 1: pair this computer with the phone, once. */
export function PairStep({
  onPaired,
  onSkip,
}: {
  onPaired: (address: string) => void;
  onSkip: () => void;
}) {
  const [address, setAddress] = useState("");
  // Typed here and sent once. It is never stored, logged or shown again, and
  // is cleared as soon as the phone has accepted it.
  const [code, setCode] = useState("");
  const { attempt, run } = useAttempt();
  const working = attempt.status === "working";
  const ready = looksLikeAddress(address) && isPairingCode(code);

  const pair = async (event: FormEvent) => {
    event.preventDefault();
    if (!ready || working) return;
    const target = address.trim();
    const paired = await run(async () => {
      await commands.pairDevice({ address: target, code });
      return `Paired with ${target}.`;
    });
    if (!paired) return;
    setCode("");
    onPaired(target);
  };

  return (
    <form onSubmit={pair}>
      <h2 className="text-[15px] font-semibold text-fg">Connect over Wi-Fi</h2>
      <p className="mt-2 text-[14px] text-muted">
        Needs Android 11 or newer, with the phone and this computer on the same Wi-Fi.
      </p>
      <p className="mt-3 text-[14px] text-fg">
        <span className="font-semibold">Step 1.</span> On the phone, open Developer options ›
        Wireless debugging › Pair device with pairing code. Keep that screen open.
      </p>
      <Field
        label="IP address & port"
        value={address}
        onChange={setAddress}
        placeholder="192.168.1.20:41234"
        autoFocus
      />
      <Field
        label="Wi-Fi pairing code"
        value={code}
        onChange={setCode}
        inputMode="numeric"
        maxLength={7}
        placeholder="123456"
      />
      <PrimaryButton disabled={!ready || working}>{working ? "Pairing…" : "Pair"}</PrimaryButton>
      <StatusLine attempt={attempt} working="Pairing with the phone…" />
      <button
        type="button"
        onClick={onSkip}
        className="mt-1 text-[13px] text-accent hover:underline"
      >
        Already paired this computer? Skip to connect
      </button>
    </form>
  );
}
