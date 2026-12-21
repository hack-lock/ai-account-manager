import { useEffect } from "react";
import { Command } from "cmdk";
import {
  LayoutGrid,
  Lock,
  Monitor,
  Moon,
  Search,
  Settings,
  Sun,
} from "lucide-react";
import { ProviderLogo } from "./ProviderLogo";
import type { Account, ThemePreference } from "../lib/types";

interface CommandPaletteProps {
  isOpen: boolean;
  accounts: Account[];
  onClose: () => void;
  onSelectAccount: (accountId: string) => void;
  onGoHome: () => void;
  onHibernateAll: () => void;
  onLockApp: () => void;
  onOpenSettings: () => void;
  onChangeTheme: (pref: ThemePreference) => void;
}

export function CommandPalette({
  isOpen,
  accounts,
  onClose,
  onSelectAccount,
  onGoHome,
  onHibernateAll,
  onLockApp,
  onOpenSettings,
  onChangeTheme,
}: CommandPaletteProps) {
  useEffect(() => {
    if (!isOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const run = (fn: () => void) => {
    onClose();
    fn();
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center px-4 pt-20"
      style={{ backgroundColor: "var(--color-backdrop)" }}
      role="dialog"
      aria-modal="true"
      aria-label="Command palette"
      onClick={onClose}
    >
      <div
        className="dialog-panel w-full max-w-lg overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <Command label="Quick actions" className="flex flex-col">
          <div
            className="flex items-center gap-2.5 border-b px-3.5 py-3"
            style={{ borderColor: "var(--color-border)" }}
          >
            <Search
              className="h-4 w-4 shrink-0"
              style={{ color: "var(--color-text-muted)" }}
            />
            <Command.Input
              autoFocus
              placeholder="Search accounts, actions, or theme..."
              className="w-full bg-transparent text-[13.5px] outline-none placeholder:text-[var(--color-text-muted)]"
              style={{ color: "var(--color-text-primary)" }}
            />
            <kbd className="kbd-chip">Esc</kbd>
          </div>

          <Command.List className="max-h-80 overflow-y-auto p-2">
            <Command.Empty
              className="py-6 text-center text-[13px]"
              style={{ color: "var(--color-text-muted)" }}
            >
              No matching commands found.
            </Command.Empty>

            {accounts.length > 0 && (
              <Command.Group
                heading="Accounts"
                className="mb-2 text-[10.5px] font-semibold uppercase [&_[cmdk-group-heading]]:px-2 [&_[cmdk-group-heading]]:py-1.5 [&_[cmdk-group-heading]]:text-[var(--color-text-muted)]"
              >
                {accounts.map((acct, idx) => (
                  <Command.Item
                    key={acct.id}
                    value={`${acct.label} account muse ${idx + 1}`}
                    onSelect={() => run(() => onSelectAccount(acct.id))}
                    className="flex cursor-pointer items-center justify-between rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                    style={{ color: "var(--color-text-primary)" }}
                  >
                    <div className="flex min-w-0 items-center gap-2.5">
                      <ProviderLogo providerId={acct.providerId} size="sm" />
                      <span className="truncate">{acct.label}</span>
                    </div>
                    <div className="flex items-center gap-2">
                      <span
                        className="text-[11px] capitalize"
                        style={{ color: "var(--color-text-muted)" }}
                      >
                        {acct.status}
                      </span>
                      {idx < 9 && (
                        <kbd className="kbd-chip">Ctrl+{idx + 1}</kbd>
                      )}
                    </div>
                  </Command.Item>
                ))}
              </Command.Group>
            )}

            <Command.Group
              heading="Actions"
              className="mb-2 text-[10.5px] font-semibold uppercase [&_[cmdk-group-heading]]:px-2 [&_[cmdk-group-heading]]:py-1.5 [&_[cmdk-group-heading]]:text-[var(--color-text-muted)]"
            >
              <Command.Item
                value="home master task board all accounts"
                onSelect={() => run(onGoHome)}
                className="flex cursor-pointer items-center gap-2.5 rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-primary)" }}
              >
                <LayoutGrid
                  className="h-4 w-4"
                  style={{ color: "var(--color-accent-text)" }}
                />
                <span>Go to Home &amp; Master Task Board</span>
              </Command.Item>

              <Command.Item
                value="hibernate sleep all accounts save ram"
                onSelect={() => run(onHibernateAll)}
                className="flex cursor-pointer items-center gap-2.5 rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-primary)" }}
              >
                <Moon
                  className="h-4 w-4"
                  style={{ color: "var(--color-warning-text)" }}
                />
                <span>Hibernate All Active Sessions</span>
              </Command.Item>

              <Command.Item
                value="lock application security gate"
                onSelect={() => run(onLockApp)}
                className="flex cursor-pointer items-center justify-between rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-primary)" }}
              >
                <div className="flex items-center gap-2.5">
                  <Lock
                    className="h-4 w-4"
                    style={{ color: "var(--color-info-text)" }}
                  />
                  <span>Lock Application</span>
                </div>
                <kbd className="kbd-chip">Ctrl+L</kbd>
              </Command.Item>

              <Command.Item
                value="settings preferences backup restore diagnostics"
                onSelect={() => run(onOpenSettings)}
                className="flex cursor-pointer items-center gap-2.5 rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-primary)" }}
              >
                <Settings
                  className="h-4 w-4"
                  style={{ color: "var(--color-text-secondary)" }}
                />
                <span>Open Settings &amp; Backups</span>
              </Command.Item>
            </Command.Group>

            <Command.Group
              heading="Theme"
              className="text-[10.5px] font-semibold uppercase [&_[cmdk-group-heading]]:px-2 [&_[cmdk-group-heading]]:py-1.5 [&_[cmdk-group-heading]]:text-[var(--color-text-muted)]"
            >
              <Command.Item
                value="theme auto system device"
                onSelect={() => run(() => onChangeTheme("auto"))}
                className="flex cursor-pointer items-center gap-2.5 rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-primary)" }}
              >
                <Monitor className="h-4 w-4" />
                <span>Theme: Auto (Device Preference)</span>
              </Command.Item>
              <Command.Item
                value="theme light mode"
                onSelect={() => run(() => onChangeTheme("light"))}
                className="flex cursor-pointer items-center gap-2.5 rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-primary)" }}
              >
                <Sun className="h-4 w-4" />
                <span>Theme: Light</span>
              </Command.Item>
              <Command.Item
                value="theme dark mode"
                onSelect={() => run(() => onChangeTheme("dark"))}
                className="flex cursor-pointer items-center gap-2.5 rounded-[var(--radius-md)] px-2.5 py-2 text-[13px] font-medium normal-case data-[selected=true]:bg-[var(--color-surface-hover)]"
                style={{ color: "var(--color-text-primary)" }}
              >
                <Moon className="h-4 w-4" />
                <span>Theme: Dark</span>
              </Command.Item>
            </Command.Group>
          </Command.List>
        </Command>
      </div>
    </div>
  );
}
