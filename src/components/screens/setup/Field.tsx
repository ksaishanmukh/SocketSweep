import { useId, type InputHTMLAttributes } from "react";
import type { Attempt } from "../../../hooks/useWireless";

type InputProps = Pick<
  InputHTMLAttributes<HTMLInputElement>,
  "inputMode" | "maxLength" | "placeholder" | "autoFocus"
>;

/** A labelled text box for the Wi-Fi panel. Nothing is autofilled, remembered or spell-checked. */
export function Field({
  label,
  value,
  onChange,
  ...input
}: InputProps & { label: string; value: string; onChange: (value: string) => void }) {
  const id = useId();
  return (
    <div className="mt-3">
      <label htmlFor={id} className="block text-[13px] font-medium text-fg">
        {label}
      </label>
      <input
        id={id}
        type="text"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        autoComplete="off"
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
        className="mt-1 w-full h-10 rounded-lg bg-sunk border border-line px-3 text-[14px] font-mono placeholder:text-faint"
        {...input}
      />
    </div>
  );
}

/**
 * Where an attempt reports back. The live region is always on the page, so
 * what appears in it is announced.
 */
export function StatusLine({ attempt, working }: { attempt: Attempt; working: string }) {
  const failed = attempt.status === "failed";
  return (
    <p
      aria-live="polite"
      className={`mt-3 min-h-5 text-[13px] ${failed ? "text-warn" : "text-muted"}`}
    >
      {attempt.status === "working" ? working : attempt.message}
    </p>
  );
}

export function PrimaryButton({
  children,
  disabled,
  onClick,
  type = "submit",
}: {
  children: string;
  disabled: boolean;
  onClick?: () => void;
  type?: "submit" | "button";
}) {
  return (
    <button
      type={type}
      disabled={disabled}
      onClick={onClick}
      className="mt-3 w-full h-[42px] rounded-xl bg-accent text-on-accent font-semibold text-[14px] hover:opacity-90 disabled:bg-sunk disabled:text-faint disabled:hover:opacity-100"
    >
      {children}
    </button>
  );
}
