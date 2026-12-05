import { useEffect, useState } from "react";
import { commands, type Volume } from "../api";

/**
 * The storage volumes of the phone `serial`, asked once per phone: null while
 * waiting (and with no serial), and an empty list if the phone would not say,
 * which the screens read as "nothing to choose between".
 */
export function useVolumes(serial: string | null): Volume[] | null {
  const [answer, setAnswer] = useState<{ serial: string; volumes: Volume[] } | null>(null);

  useEffect(() => {
    if (serial === null) return;
    let cancelled = false;
    commands
      .listVolumes(serial)
      .catch(() => [] as Volume[])
      .then((volumes) => {
        if (!cancelled) setAnswer({ serial, volumes });
      });
    return () => {
      cancelled = true;
    };
  }, [serial]);

  // An answer about another phone is no answer: the serial can change under it.
  return answer !== null && answer.serial === serial ? answer.volumes : null;
}
