import { useEffect, useState, type FormEvent, type KeyboardEvent } from "react";
import { AlertCircle, Eye, EyeOff, Lock, ShieldCheck, Unlock } from "lucide-react";
import { extractIpcMessage, ipc, isTauriRuntime } from "../lib/ipc";
import type { ResolvedTheme } from "../lib/types";

interface LockScreenProps {
  resolvedTheme: ResolvedTheme;
  initialCooldownSecs?: number;
  onUnlocked: () => void;
}

const PREVIEW_LOCK_SALT = "aam:lock:v1:";
const PREVIEW_LOCK_HEX =
  "5a4563ad7b710c02e56081d0082c244548ed011fd1c9a65b7786272f0ee57a2c";

async function verifyPreviewAccessKey(candidate: string): Promise<boolean> {
  if (typeof window === "undefined" || !window.crypto?.subtle) return false;
  const data = new TextEncoder().encode(PREVIEW_LOCK_SALT + candidate.trim());
  const digest = await window.crypto.subtle.digest("SHA-256", data);
  const hex = Array.from(new Uint8Array(digest))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
  return hex === PREVIEW_LOCK_HEX;
}

export function LockScreen({
  resolvedTheme,
  initialCooldownSecs = 0,
  onUnlocked,
}: LockScreenProps) {
  const [accessKey, setAccessKey] = useState("");
  const [showKey, setShowKey] = useState(false);
  const [capsLockOn, setCapsLockOn] = useState(false);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [cooldownSecs, setCooldownSecs] = useState(initialCooldownSecs);

  useEffect(() => {
    setCooldownSecs(initialCooldownSecs);
  }, [initialCooldownSecs]);

  useEffect(() => {
    if (cooldownSecs <= 0) return;
    const timer = window.setInterval(() => {
      setCooldownSecs((prev) => (prev > 1 ? prev - 1 : 0));
    }, 1000);
    return () => window.clearInterval(timer);
  }, [cooldownSecs]);

  const handleKeyEvents = (e: KeyboardEvent<HTMLInputElement>) => {
    setCapsLockOn(e.getModifierState("CapsLock"));
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (isSubmitting || cooldownSecs > 0) return;

    const trimmed = accessKey.trim();
    if (!trimmed) {
      setError("Enter the access key to unlock the application.");
      return;
    }

    setIsSubmitting(true);
    setError(null);

    try {
      if (!isTauriRuntime()) {
        const ok = await verifyPreviewAccessKey(trimmed);
        if (!ok) {
          setError("Incorrect access key.");
          return;
        }
        setAccessKey("");
        onUnlocked();
        return;
      }

      const status = await ipc.unlockApp(trimmed);
      if (!status.locked) {
        setAccessKey("");
        onUnlocked();
      } else {
        setCooldownSecs(status.cooldownSecs);
        setError("Application remains locked.");
      }
    } catch (err) {
      const msg = extractIpcMessage(err);
      setError(msg);
      if (isTauriRuntime()) {
        try {
          const st = await ipc.getAppLockStatus();
          if (st.cooldownSecs > 0) {
            setCooldownSecs(st.cooldownSecs);
          }
        } catch {
          // Ignore status poll failure
        }
      }
    } finally {
      setIsSubmitting(false);
    }
  };

  const brandLogoSrc =
    resolvedTheme === "light"
      ? "/brand/app-icon-light.png"
      : "/brand/app-icon-dark.png";

  return (
    <main
      className="flex min-h-0 flex-1 items-center justify-center overflow-y-auto px-6 py-10"
      style={{ backgroundColor: "var(--color-bg)" }}
    >
      <section
        className="w-full max-w-[420px] rounded-[var(--radius-xl)] border p-7"
        style={{
          backgroundColor: "var(--color-surface)",
          borderColor: "var(--color-border)",
          boxShadow: "var(--shadow-elevated)",
        }}
        aria-labelledby="app-lock-heading"
      >
        <div className="mb-6 flex items-center gap-3.5">
          <span className="brand-mark-plate h-12 w-12 shrink-0">
            <img
              src={brandLogoSrc}
              alt="AI Account Manager"
              className="h-10 w-10"
              draggable={false}
            />
          </span>
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <span
                className="inline-flex items-center gap-1 rounded-[var(--radius-sm)] border px-2 py-0.5 text-[10.5px] font-semibold tracking-wide uppercase"
                style={{
                  backgroundColor: "var(--color-primary-soft)",
                  borderColor: "var(--color-primary-border)",
                  color: "var(--color-info-text)",
                }}
              >
                <Lock className="h-3 w-3" />
                Access Protected
              </span>
            </div>
            <h1
              id="app-lock-heading"
              className="mt-1.5 text-[19px] font-semibold tracking-tight"
              style={{ color: "var(--color-text-primary)" }}
            >
              AI Account Manager Locked
            </h1>
          </div>
        </div>

        <p
          className="mb-5 text-[13px] leading-relaxed"
          style={{ color: "var(--color-text-secondary)" }}
        >
          Enter your access key to open accounts, isolated virtual browsers, and
          task boards. All sessions remain sealed while locked.
        </p>

        <form onSubmit={(e) => void handleSubmit(e)} className="space-y-4">
          <div>
            <label
              htmlFor="app-unlock-input"
              className="mb-1.5 block text-[12px] font-semibold"
              style={{ color: "var(--color-text-secondary)" }}
            >
              Access Key
            </label>
            <div className="relative">
              <input
                id="app-unlock-input"
                type={showKey ? "text" : "password"}
                value={accessKey}
                onChange={(e) => {
                  setAccessKey(e.target.value);
                  if (error) setError(null);
                }}
                onKeyDown={handleKeyEvents}
                onKeyUp={handleKeyEvents}
                autoFocus
                autoComplete="off"
                spellCheck={false}
                placeholder="Enter access key..."
                disabled={isSubmitting}
                className="w-full rounded-[var(--radius-md)] border py-2.5 pr-10 pl-3.5 text-[13.5px] font-medium outline-none transition-colors focus:border-[var(--color-focus-ring)]"
                style={{
                  backgroundColor: "var(--color-surface-inset)",
                  borderColor: error
                    ? "var(--color-error-border)"
                    : "var(--color-border-strong)",
                  color: "var(--color-text-primary)",
                }}
              />
              <button
                type="button"
                onClick={() => setShowKey((prev) => !prev)}
                aria-label={showKey ? "Hide access key" : "Show access key"}
                title={showKey ? "Hide access key" : "Show access key"}
                className="absolute top-1/2 right-2 flex h-7 w-7 -translate-y-1/2 items-center justify-center rounded-[var(--radius-sm)] transition-colors hover:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-muted)" }}
              >
                {showKey ? (
                  <EyeOff className="h-4 w-4" />
                ) : (
                  <Eye className="h-4 w-4" />
                )}
              </button>
            </div>
          </div>

          {capsLockOn && (
            <div
              className="flex items-center gap-2 rounded-[var(--radius-md)] border px-3 py-2 text-[12px]"
              style={{
                backgroundColor: "var(--color-warning-soft)",
                borderColor: "var(--color-warning-border)",
                color: "var(--color-warning-text)",
              }}
            >
              <AlertCircle className="h-3.5 w-3.5 shrink-0" />
              <span>Caps Lock is on.</span>
            </div>
          )}

          {error && (
            <div
              role="alert"
              className="flex items-start gap-2 rounded-[var(--radius-md)] border px-3 py-2.5 text-[12.5px]"
              style={{
                backgroundColor: "var(--color-error-soft)",
                borderColor: "var(--color-error-border)",
                color: "var(--color-error-text)",
              }}
            >
              <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
              <span>
                {cooldownSecs > 0
                  ? `Too many failed attempts. Please wait ${cooldownSecs}s before trying again.`
                  : error}
              </span>
            </div>
          )}

          <button
            type="submit"
            disabled={isSubmitting || cooldownSecs > 0}
            className="flex h-10 w-full items-center justify-center gap-2 rounded-[var(--radius-md)] px-4 text-[13.5px] font-semibold transition-opacity disabled:cursor-not-allowed disabled:opacity-55"
            style={{
              backgroundColor: "var(--color-primary)",
              color: "var(--color-text-on-primary)",
            }}
          >
            <Unlock className="h-4 w-4" />
            <span>
              {cooldownSecs > 0
                ? `Wait ${cooldownSecs}s...`
                : isSubmitting
                  ? "Verifying..."
                  : "Unlock Application"}
            </span>
          </button>
        </form>

        <div
          className="mt-5 flex items-center gap-2 border-t pt-4 text-[11.5px]"
          style={{
            borderColor: "var(--color-border)",
            color: "var(--color-text-muted)",
          }}
        >
          <ShieldCheck
            className="h-4 w-4 shrink-0"
            style={{ color: "var(--color-accent-text)" }}
          />
          <span>
            Works offline. Accounts, profiles, and task boards stay hidden until
            unlocked.
          </span>
        </div>
      </section>
    </main>
  );
}
