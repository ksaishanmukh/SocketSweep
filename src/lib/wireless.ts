/**
 * The six digits the phone shows, typed with or without spaces. Only to
 * enable the button: the host checks the code again and is the judge.
 */
export function isPairingCode(text: string): boolean {
  return /^\d{6}$/.test(text.replace(/\s/g, ""));
}

/** Something shaped like `ip:port`; the host checks the rest. */
export function looksLikeAddress(text: string): boolean {
  return /^\S+:\d{1,5}$/.test(text.trim());
}
