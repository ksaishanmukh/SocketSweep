import { useEffect, useRef, useState } from "react";
import { ConnectStep } from "./ConnectStep";
import { PairStep } from "./PairStep";

/**
 * Connecting over Wi-Fi: pair once, then connect. Once connected the phone is
 * an ordinary entry in the device list, so this only reports and calls
 * `onConnected` to make the list look again.
 */
export function WifiPanel({ id, onConnected }: { id: string; onConnected: () => void }) {
  const [step, setStep] = useState<"pair" | "connect">("pair");
  const [pairedWith, setPairedWith] = useState<string | null>(null);
  const ref = useRef<HTMLElement>(null);
  // Opening it below the card can push it past the window's edge.
  useEffect(() => {
    // A block body: smooth scrollIntoView returns a Promise in Chromium, and
    // an effect may return only its clean-up.
    void ref.current?.scrollIntoView?.({ behavior: "smooth", block: "nearest" });
  }, []);

  return (
    <section
      ref={ref}
      id={id}
      aria-label="Connect over Wi-Fi"
      className="w-full mt-4 bg-panel border border-line rounded-2xl p-[22px]"
    >
      {step === "pair" ? (
        <PairStep
          onPaired={(address) => {
            setPairedWith(address);
            setStep("connect");
          }}
          onSkip={() => setStep("connect")}
        />
      ) : (
        <ConnectStep
          pairedWith={pairedWith}
          onConnected={onConnected}
          onBack={() => {
            setPairedWith(null);
            setStep("pair");
          }}
        />
      )}
    </section>
  );
}
