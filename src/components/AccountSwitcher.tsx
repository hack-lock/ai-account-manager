import { useEffect } from "react";
import { Check, Moon, Plus, X } from "lucide-react";
import { ProviderLogo } from "./ProviderLogo";
import type { Account, TierConfig } from "../lib/types";

interface AccountSwitcherProps {
  isOpen: boolean;
  accounts: Account[];
  activeAccountId: string | null;
  tier: TierConfig;
  onClose: () => void;
  onSelectAccount: (accountId: string) => void;
  onQuickAddAccount: () => void;
}

export function AccountSwitcher({
  isOpen,
  accounts,
  activeAccountId,
  tier,
  onClose,
  onSelectAccount,
  onQuickAddAccount,
}: AccountSwitcherProps) {
  useEffect(() => {
    if (!isOpen) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        onClose();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const atLimit = accounts.length >= tier.maxAccounts;

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center px-4 pt-20"
      style={{ backgroundColor: "var(--color-backdrop)" }}
      role="dialog"
      aria-modal="true"
      aria-labelledby="switcher-title"
      onClick={onClose}
    >
      <div
        className="dialog-panel w-full max-w-md overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div
          className="flex items-center justify-between border-b px-4 py-3.5"
          style={{ borderColor: "var(--color-border)" }}
        >
          <div className="flex items-center gap-2.5">
            <span className="muse-logo-badge flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-md)] p-1">
              <img
                src="/brand/muse-logo.png"
                alt="Muse"
                className="h-5 w-5 object-contain"
                draggable={false}
              />
            </span>
            <div>
              <h2
                id="switcher-title"
                className="text-[14px] font-semibold"
                style={{ color: "var(--color-text-primary)" }}
              >
                Switch Muse Account
              </h2>
              <p
                className="tabular-nums text-[11px]"
                style={{ color: "var(--color-text-muted)" }}
              >
                {accounts.length} / {tier.maxAccounts} {tier.name} accounts ·
                Isolated sessions
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onClose}
            aria-label="Close account switcher"
            className="flex h-7 w-7 items-center justify-center rounded-[var(--radius-sm)] transition-colors hover:bg-[var(--color-surface-hover)] hover:text-[var(--color-text-primary)]"
            style={{ color: "var(--color-text-muted)" }}
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="max-h-80 overflow-y-auto p-2.5">
          {accounts.length === 0 ? (
            <p
              className="py-6 text-center text-[13px]"
              style={{ color: "var(--color-text-muted)" }}
            >
              No accounts created yet.
            </p>
          ) : (
            <ul className="flex flex-col gap-1.5">
              {accounts.map((account, index) => {
                const isSelected = account.id === activeAccountId;
                return (
                  <li key={account.id}>
                    <button
                      type="button"
                      onClick={() => {
                        onSelectAccount(account.id);
                        onClose();
                      }}
                      className={`flex w-full items-center justify-between rounded-[var(--radius-md)] border px-3 py-2.5 text-left transition-colors ${
                        isSelected
                          ? "border-[var(--color-primary-border)] bg-[var(--color-secondary)]"
                          : "border-transparent hover:bg-[var(--color-surface-hover)]"
                      }`}
                    >
                      <div className="flex min-w-0 items-center gap-2.5">
                        <ProviderLogo
                          providerId={account.providerId}
                          size="md"
                          selected={isSelected}
                        />
                        <div className="min-w-0">
                          <p
                            className="truncate text-[13.5px] font-semibold"
                            style={{ color: "var(--color-text-primary)" }}
                          >
                            {account.label}
                          </p>
                          <p
                            className="flex items-center gap-1.5 text-[11px]"
                            style={{ color: "var(--color-text-muted)" }}
                          >
                            {account.status === "open" ? (
                              <>
                                <span
                                  className="h-1.5 w-1.5 rounded-full"
                                  style={{
                                    backgroundColor: "var(--color-success)",
                                  }}
                                />
                                Open
                              </>
                            ) : account.status === "hibernated" ? (
                              <>
                                <Moon
                                  className="h-3 w-3"
                                  style={{
                                    color: "var(--color-warning-text)",
                                  }}
                                />
                                Hibernated
                              </>
                            ) : (
                              "Closed"
                            )}
                          </p>
                        </div>
                      </div>

                      <div className="flex items-center gap-2">
                        {index < 9 && (
                          <kbd className="kbd-chip">Ctrl+{index + 1}</kbd>
                        )}
                        {isSelected && (
                          <Check
                            className="h-4 w-4"
                            style={{ color: "var(--color-accent-text)" }}
                          />
                        )}
                      </div>
                    </button>
                  </li>
                );
              })}
            </ul>
          )}
        </div>

        <div
          className="border-t p-2.5"
          style={{
            borderColor: "var(--color-border)",
            backgroundColor: "var(--color-surface)",
          }}
        >
          <button
            type="button"
            disabled={atLimit}
            onClick={() => {
              onQuickAddAccount();
              onClose();
            }}
            className="btn-primary h-9 w-full text-[13px]"
          >
            <Plus className="h-4 w-4" />
            {atLimit
              ? `Limit Reached (${tier.maxAccounts} max)`
              : "Add New Account"}
          </button>
        </div>
      </div>
    </div>
  );
}
