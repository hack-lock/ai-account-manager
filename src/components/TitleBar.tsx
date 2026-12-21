import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  ChevronDown,
  Copy,
  Lock,
  Minus,
  Monitor,
  Moon,
  Search,
  Settings,
  Square,
  Sun,
  Users,
  X,
} from "lucide-react";
import { APP_VERSION } from "../lib/version";
import type { Account, ResolvedTheme, ThemePreference } from "../lib/types";

interface TitleBarProps {
  activeAccount: Account | null;
  accountCount: number;
  isLocked: boolean;
  themePreference: ThemePreference;
  resolvedTheme: ResolvedTheme;
  onChangeTheme: (pref: ThemePreference) => void;
  onLockApp: () => void;
  onOpenSwitcher: () => void;
  onOpenPalette: () => void;
  onOpenSettings: () => void;
}

const THEME_OPTIONS: {
  value: ThemePreference;
  label: string;
  icon: typeof Monitor;
}[] = [
  { value: "auto", label: "Auto (device theme)", icon: Monitor },
  { value: "light", label: "Light mode", icon: Sun },
  { value: "dark", label: "Dark mode", icon: Moon },
];

const isTauriRuntime = () =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export function TitleBar({
  activeAccount,
  accountCount,
  isLocked,
  themePreference,
  resolvedTheme,
  onChangeTheme,
  onLockApp,
  onOpenSwitcher,
  onOpenPalette,
  onOpenSettings,
}: TitleBarProps) {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    const appWindow = getCurrentWindow();
    let active = true;
    let unlisten: (() => void) | undefined;

    const syncMaximized = async () => {
      try {
        const maximized = await appWindow.isMaximized();
        if (active) setIsMaximized(maximized);
      } catch {
        // Ignore transient window query errors
      }
    };

    void syncMaximized();

    appWindow
      .onResized(() => {
        void syncMaximized();
      })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => {
        // Ignore listener registration errors outside desktop runtime
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const handleMinimize = async () => {
    if (!isTauriRuntime()) return;
    await getCurrentWindow().minimize();
  };

  const handleToggleMaximize = async () => {
    if (!isTauriRuntime()) return;
    await getCurrentWindow().toggleMaximize();
  };

  const handleClose = async () => {
    if (!isTauriRuntime()) return;
    await getCurrentWindow().close();
  };

  const brandLogoSrc =
    resolvedTheme === "light"
      ? "/brand/app-icon-light.png"
      : "/brand/app-icon-dark.png";

  return (
    <header
      className="flex h-12 shrink-0 items-center justify-between border-b"
      style={{
        backgroundColor: "var(--color-surface)",
        borderColor: "var(--color-border)",
        boxShadow: "var(--chrome-highlight)",
      }}
    >
      <div className="flex h-full min-w-0 flex-1 items-center gap-2.5 pl-2.5">
        {/* Clickable Logo -> opens account switcher (non-interactive when locked) */}
        <button
          type="button"
          onClick={isLocked ? undefined : onOpenSwitcher}
          disabled={isLocked}
          title={isLocked ? "AI Account Manager" : "Open Account Switcher"}
          className="flex items-center gap-2.5 rounded-[var(--radius-md)] px-2 py-1 text-left transition-colors enabled:hover:bg-[var(--color-surface-hover)]"
        >
          <span className="brand-mark-plate h-7 w-7 shrink-0">
            <img
              src={brandLogoSrc}
              alt="AI Account Manager Logo"
              className="h-7 w-7"
              draggable={false}
            />
          </span>
          <div className="flex flex-col leading-none">
            <span
              className="truncate text-[11.5px] font-bold tracking-[0.08em] uppercase"
              style={{ color: "var(--color-text-primary)" }}
            >
              AI Account
            </span>
            <span
              className="truncate text-[9.5px] font-semibold tracking-[0.2em] uppercase"
              style={{ color: "var(--color-accent-text)" }}
            >
              Manager
            </span>
          </div>
        </button>

        {!isLocked && (
          <>
            <span
              className="h-5 w-px"
              style={{ backgroundColor: "var(--color-border)" }}
              aria-hidden="true"
            />

            {/* Active Account Switcher Trigger */}
            <button
              type="button"
              onClick={onOpenSwitcher}
              className="btn-outline h-8 max-w-[260px] px-2.5 text-[12.5px]"
              style={{
                backgroundColor: "var(--color-surface-elevated)",
                color: "var(--color-text-primary)",
              }}
            >
              <Users
                className="h-3.5 w-3.5 shrink-0"
                style={{ color: "var(--color-accent-text)" }}
              />
              <span className="truncate font-medium">
                {activeAccount ? activeAccount.label : `Accounts (${accountCount})`}
              </span>
              <ChevronDown
                className="h-3.5 w-3.5 shrink-0"
                style={{ color: "var(--color-text-muted)" }}
              />
            </button>
          </>
        )}

        {/* Window drag area */}
        <div
          data-tauri-drag-region
          className="flex h-full min-w-[24px] flex-1 items-center justify-end gap-2 pr-2"
        >
          <span className="badge-neutral pointer-events-none hidden px-2 py-0.5 text-[10.5px] font-medium lg:inline-flex">
            v{APP_VERSION}
          </span>
        </div>

        {!isLocked && (
          <>
            {/* Command Palette (Ctrl+K) */}
            <button
              type="button"
              onClick={onOpenPalette}
              title="Quick Commands (Ctrl+K)"
              aria-label="Open command palette"
              className="btn-outline mr-1 hidden h-7 gap-1.5 px-2 text-[11.5px] sm:inline-flex"
            >
              <Search className="h-3.5 w-3.5" />
              <kbd className="kbd-chip border-0 bg-transparent px-0 text-[10px]">
                Ctrl+K
              </kbd>
            </button>

            {/* Lock Application (Ctrl+L) */}
            <button
              type="button"
              onClick={onLockApp}
              title="Lock Application (Ctrl+L)"
              aria-label="Lock application"
              className="btn-outline mr-1 h-7 w-7 p-0"
            >
              <Lock className="h-3.5 w-3.5" />
            </button>

            {/* Settings */}
            <button
              type="button"
              onClick={onOpenSettings}
              title="Settings & Backups"
              aria-label="Open settings"
              className="btn-outline mr-1 h-7 w-7 p-0"
            >
              <Settings className="h-3.5 w-3.5" />
            </button>
          </>
        )}

        {/* Theme Switcher: Auto / Light / Dark */}
        <div
          role="group"
          aria-label="Theme mode"
          className="mr-1.5 flex items-center gap-0.5 rounded-[var(--radius-md)] border p-0.5"
          style={{
            backgroundColor: "var(--color-surface-inset)",
            borderColor: "var(--color-border)",
          }}
        >
          {THEME_OPTIONS.map((opt) => {
            const Icon = opt.icon;
            const isActive = themePreference === opt.value;
            return (
              <button
                key={opt.value}
                type="button"
                onClick={() => onChangeTheme(opt.value)}
                title={opt.label}
                aria-label={opt.label}
                aria-pressed={isActive}
                className="flex h-6 w-6 items-center justify-center rounded-[5px] transition-colors"
                style={
                  isActive
                    ? {
                        backgroundColor: "var(--color-primary)",
                        color: "var(--color-text-on-primary)",
                      }
                    : {
                        color: "var(--color-text-muted)",
                      }
                }
              >
                <Icon className="h-3.5 w-3.5" />
              </button>
            );
          })}
        </div>
      </div>

      {/* Window controls */}
      <div className="flex h-full shrink-0 items-center">
        <button
          type="button"
          onClick={() => void handleMinimize()}
          aria-label="Minimize window"
          title="Minimize"
          className="flex h-full w-11 items-center justify-center transition-colors hover:bg-[var(--color-surface-hover)] hover:text-[var(--color-text-primary)]"
          style={{ color: "var(--color-text-secondary)" }}
        >
          <Minus className="h-4 w-4" />
        </button>
        <button
          type="button"
          onClick={() => void handleToggleMaximize()}
          aria-label={isMaximized ? "Restore window" : "Maximize window"}
          title={isMaximized ? "Restore" : "Maximize"}
          className="flex h-full w-11 items-center justify-center transition-colors hover:bg-[var(--color-surface-hover)] hover:text-[var(--color-text-primary)]"
          style={{ color: "var(--color-text-secondary)" }}
        >
          {isMaximized ? (
            <Copy className="h-3.5 w-3.5" />
          ) : (
            <Square className="h-3.5 w-3.5" />
          )}
        </button>
        <button
          type="button"
          onClick={() => void handleClose()}
          aria-label="Close window"
          title="Close"
          className="flex h-full w-11 items-center justify-center transition-colors hover:bg-[#dc2626] hover:text-white"
          style={{ color: "var(--color-text-secondary)" }}
        >
          <X className="h-4 w-4" />
        </button>
      </div>
    </header>
  );
}
