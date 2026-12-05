import { useCallback, useEffect, useState } from "react";
import { commands, errorMessage, type WirelessService } from "../api";

/** Phones switch wireless debugging on while the panel is open, so look again now and then. */
const SERVICES_POLL_MS = 3000;

export type Attempt = {
  status: "idle" | "working" | "done" | "failed";
  /** What happened, worded for the person: set once `done` or `failed`. */
  message: string | null;
};

const IDLE: Attempt = { status: "idle", message: null };

/**
 * One action the person can try again, such as pairing: `run` takes the work
 * and resolves to whether it succeeded. The work returns the success message
 * and must not put anything secret in it, because it is shown and announced.
 */
export function useAttempt() {
  const [attempt, setAttempt] = useState<Attempt>(IDLE);

  const run = useCallback(async (work: () => Promise<string>): Promise<boolean> => {
    setAttempt({ status: "working", message: null });
    try {
      setAttempt({ status: "done", message: await work() });
      return true;
    } catch (err) {
      setAttempt({ status: "failed", message: errorMessage(err) });
      return false;
    }
  }, []);

  const reset = useCallback(() => setAttempt(IDLE), []);
  return { attempt, run, reset };
}

/** Phones on the network offering wireless debugging, refreshed while `active`. */
export function useWirelessServices(active: boolean): WirelessService[] {
  const [services, setServices] = useState<WirelessService[]>([]);

  useEffect(() => {
    if (!active) return;
    let cancelled = false;
    const look = async () => {
      try {
        const found = await commands.wirelessServices();
        if (!cancelled) setServices(found);
      } catch {
        // Discovery is a convenience: the address can always be typed.
        if (!cancelled) setServices([]);
      }
    };
    void look();
    const timer = setInterval(look, SERVICES_POLL_MS);
    return () => {
      cancelled = true;
      clearInterval(timer);
    };
  }, [active]);

  return services;
}
