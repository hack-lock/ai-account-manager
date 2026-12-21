import { useEffect, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  CheckCircle2,
  Database,
  Download,
  RefreshCw,
  ShieldCheck,
  Upload,
  X,
} from "lucide-react";
import {
  extractIpcMessage,
  ipc,
  isTauriRuntime,
  type MemoryPolicyDto,
  type UpdateCheckDto,
  type WebView2InfoDto,
} from "../lib/ipc";
import { APP_VERSION } from "../lib/version";
import type { TierConfig } from "../lib/types";

interface SettingsModalProps {
  isOpen: boolean;
  tier: TierConfig;
  settings: Record<string, string>;
  onClose: () => void;
  onUpdateSetting: (key: string, value: string) => Promise<void>;
  onDatabaseRestored: () => Promise<void>;
  onNotify: (title: string, body: string) => Promise<void>;
}

export function SettingsModal({
  isOpen,
  tier,
  settings,
  onClose,
  onUpdateSetting,
  onDatabaseRestored,
  onNotify,
}: SettingsModalProps) {
  const [wv2Info, setWv2Info] = useState<WebView2InfoDto | null>(null);
  const [memInfo, setMemInfo] = useState<MemoryPolicyDto | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckDto | null>(null);
  const [statusMessage, setStatusMessage] = useState<{
    kind: "ok" | "err";
    text: string;
  } | null>(null);
  const [isBusy, setIsBusy] = useState(false);

  useEffect(() => {
    if (!isOpen) return;
    setStatusMessage(null);
    if (isTauriRuntime()) {
      void ipc
        .getWebView2Info()
        .then(setWv2Info)
        .catch(() => {
          // Non-critical diagnostic display
        });
      void ipc
        .getSystemMemoryInfo()
        .then(setMemInfo)
        .catch(() => {
          // Non-critical diagnostic display
        });
    }

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const hibernateMinutes = settings["hibernate_minutes"] ?? "15";
  const maxOpenWindows = settings["max_open_windows"] ?? "6";
  const notificationsEnabled = (settings["notifications_enabled"] ?? "true") === "true";

  const handleBackup = async () => {
    if (!isTauriRuntime()) return;
    try {
      setIsBusy(true);
      const dest = await save({
        title: "Save SQLite Database Backup",
        defaultPath: "ai-account-manager-backup.sqlite",
        filters: [{ name: "SQLite Database", extensions: ["sqlite", "db"] }],
      });
      if (!dest) return;
      await ipc.backupDatabase(dest);
      setStatusMessage({ kind: "ok", text: "Database backup saved cleanly." });
      await onNotify("Backup Complete", "Your local database backup was saved.");
    } catch (err) {
      setStatusMessage({ kind: "err", text: extractIpcMessage(err) });
    } finally {
      setIsBusy(false);
    }
  };

  const handleRestore = async () => {
    if (!isTauriRuntime()) return;
    try {
      setIsBusy(true);
      const src = await open({
        title: "Select SQLite Backup to Restore",
        multiple: false,
        filters: [{ name: "SQLite Database", extensions: ["sqlite", "db"] }],
      });
      if (!src || Array.isArray(src)) return;
      await ipc.restoreDatabase(src);
      await onDatabaseRestored();
      setStatusMessage({ kind: "ok", text: "Backup restored and reloaded." });
      await onNotify("Restore Complete", "Database restored from backup.");
    } catch (err) {
      setStatusMessage({ kind: "err", text: extractIpcMessage(err) });
    } finally {
      setIsBusy(false);
    }
  };

  const handleCheckUpdate = async () => {
    if (!isTauriRuntime()) return;
    try {
      setIsBusy(true);
      const info = await ipc.checkForAppUpdate();
      setUpdateInfo(info);
      if (info.available && info.version) {
        setStatusMessage({
          kind: "ok",
          text: `Signed update v${info.version} is available.`,
        });
      } else {
        setStatusMessage({
          kind: "ok",
          text: `You are running the latest version (v${info.currentVersion}).`,
        });
      }
    } catch (err) {
      setStatusMessage({ kind: "err", text: extractIpcMessage(err) });
    } finally {
      setIsBusy(false);
    }
  };

  const handleInstallUpdate = async () => {
    if (!isTauriRuntime()) return;
    try {
      setIsBusy(true);
      await ipc.installAppUpdate();
    } catch (err) {
      setStatusMessage({ kind: "err", text: extractIpcMessage(err) });
      setIsBusy(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center px-4"
      style={{ backgroundColor: "var(--color-backdrop)" }}
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-title"
      onClick={onClose}
    >
      <div
        className="dialog-panel w-full max-w-lg overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div
          className="flex items-center justify-between border-b px-5 py-3.5"
          style={{ borderColor: "var(--color-border)" }}
        >
          <div>
            <h2
              id="settings-title"
              className="text-[15px] font-semibold"
              style={{ color: "var(--color-text-primary)" }}
            >
              Settings
            </h2>
            <p
              className="text-[11.5px]"
              style={{ color: "var(--color-text-muted)" }}
            >
              AI ACCOUNT MANAGER v{APP_VERSION} · Offline-first local storage
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close settings"
            className="flex h-7 w-7 items-center justify-center rounded-[var(--radius-sm)] hover:bg-[var(--color-surface-hover)] hover:text-[var(--color-text-primary)]"
            style={{ color: "var(--color-text-muted)" }}
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="flex flex-col gap-4 p-5 text-[13px]">
          {statusMessage && (
            <div
              role="status"
              className="flex items-center gap-2 rounded-[var(--radius-md)] border px-3 py-2 text-[12px]"
              style={
                statusMessage.kind === "ok"
                  ? {
                      borderColor: "var(--color-success-border)",
                      backgroundColor: "var(--color-success-soft)",
                      color: "var(--color-success-text)",
                    }
                  : {
                      borderColor: "var(--color-error-border)",
                      backgroundColor: "var(--color-error-soft)",
                      color: "var(--color-error-text)",
                    }
              }
            >
              <CheckCircle2 className="h-4 w-4 shrink-0" />
              <span>{statusMessage.text}</span>
            </div>
          )}

          {/* Auto-hibernate timeout */}
          <div className="flex items-center justify-between gap-4">
            <div>
              <p
                className="font-semibold"
                style={{ color: "var(--color-text-primary)" }}
              >
                Auto-hibernate idle sessions
              </p>
              <p
                className="text-[11.5px]"
                style={{ color: "var(--color-text-muted)" }}
              >
                Sleeps hidden accounts to save RAM on 8 GB laptops
              </p>
            </div>
            <select
              value={hibernateMinutes}
              onChange={(e) =>
                void onUpdateSetting("hibernate_minutes", e.target.value)
              }
              aria-label="Auto-hibernate timeout"
              className="input-field h-8 px-2.5 text-[12.5px]"
            >
              <option value="0">Manual only</option>
              <option value="5">5 minutes</option>
              <option value="15">15 minutes</option>
              <option value="30">30 minutes</option>
              <option value="60">60 minutes</option>
            </select>
          </div>

          {/* Max simultaneous loaded sessions */}
          <div className="flex items-center justify-between gap-4">
            <div>
              <p
                className="font-semibold"
                style={{ color: "var(--color-text-primary)" }}
              >
                Max loaded sessions
              </p>
              <p
                className="text-[11.5px]"
                style={{ color: "var(--color-text-muted)" }}
              >
                Soft memory guardrail for active WebView2 profiles
              </p>
            </div>
            <select
              value={maxOpenWindows}
              onChange={(e) =>
                void onUpdateSetting("max_open_windows", e.target.value)
              }
              aria-label="Max loaded sessions"
              className="input-field h-8 px-2.5 text-[12.5px]"
            >
              {[2, 4, 6, 8, 10, 12].map((n) => (
                <option key={n} value={String(n)}>
                  {n} sessions
                </option>
              ))}
            </select>
          </div>

          {/* Notifications */}
          <div className="flex items-center justify-between gap-4">
            <div>
              <p
                className="font-semibold"
                style={{ color: "var(--color-text-primary)" }}
              >
                Desktop notifications
              </p>
              <p
                className="text-[11.5px]"
                style={{ color: "var(--color-text-muted)" }}
              >
                Show local alerts for backups and session actions
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={notificationsEnabled}
              onClick={() =>
                void onUpdateSetting(
                  "notifications_enabled",
                  notificationsEnabled ? "false" : "true"
                )
              }
              className={
                notificationsEnabled
                  ? "btn-primary h-8 px-3 text-[12px]"
                  : "btn-outline h-8 px-3 text-[12px]"
              }
            >
              {notificationsEnabled ? "On" : "Off"}
            </button>
          </div>

          {/* Tier & WebView2 diagnostics */}
          <div
            className="rounded-[var(--radius-md)] border p-3 text-[12px]"
            style={{
              borderColor: "var(--color-border)",
              backgroundColor: "var(--color-surface-inset)",
            }}
          >
            <div className="flex items-center gap-2 font-semibold" style={{ color: "var(--color-text-primary)" }}>
              <ShieldCheck
                className="h-4 w-4"
                style={{ color: "var(--color-accent-text)" }}
              />
              <span>Environment &amp; Plan</span>
            </div>
            <div
              className="mt-2 grid grid-cols-2 gap-1.5 text-[11.5px]"
              style={{ color: "var(--color-text-secondary)" }}
            >
              <span>
                Plan: <strong>{tier.name}</strong> ({tier.currentCount} /{" "}
                {tier.maxAccounts})
              </span>
              <span>
                Design capacity: <strong>{tier.designCap} profiles</strong>
              </span>
              <span>
                WebView2:{" "}
                <strong>{wv2Info?.version ?? "Desktop only"}</strong>
              </span>
              <span>
                Isolation:{" "}
                <strong>
                  {wv2Info?.activeMode === "named_profile"
                    ? "Named Profile"
                    : "Dedicated Folder"}
                </strong>
              </span>
              {memInfo && memInfo.totalMb > 0 && (
                <>
                  <span>
                    RAM mode: <strong>{memInfo.modeLabel}</strong>
                  </span>
                  <span>
                    Memory:{" "}
                    <strong>
                      {memInfo.freeMb} MB free / {memInfo.totalMb} MB
                    </strong>
                  </span>
                </>
              )}
            </div>
            <p
              className="mt-2 text-[11px]"
              style={{ color: "var(--color-text-muted)" }}
            >
              Hidden tabs auto-suspend via WebView2 TrySuspend; older tabs
              auto-hibernate (LRU) so 5+ accounts run smoothly even on 4 GB RAM.
            </p>
          </div>

          {/* Signed App Updates (GitHub Releases) */}
          <div
            className="rounded-[var(--radius-md)] border p-3"
            style={{
              borderColor: "var(--color-border)",
              backgroundColor: "var(--color-surface-inset)",
            }}
          >
            <div className="mb-2 flex items-center justify-between gap-2">
              <div
                className="flex items-center gap-2 text-[12px] font-semibold"
                style={{ color: "var(--color-text-primary)" }}
              >
                <RefreshCw
                  className="h-4 w-4"
                  style={{ color: "var(--color-accent-text)" }}
                />
                <span>Signed Updates (v{APP_VERSION})</span>
              </div>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                disabled={isBusy || !isTauriRuntime()}
                onClick={() => void handleCheckUpdate()}
                className="btn-secondary h-8 px-3 text-[12px]"
              >
                <RefreshCw className="h-3.5 w-3.5" />
                Check for Updates
              </button>
              {updateInfo?.available && updateInfo.version && (
                <button
                  type="button"
                  disabled={isBusy || !isTauriRuntime()}
                  onClick={() => void handleInstallUpdate()}
                  className="btn-primary h-8 px-3 text-[12px]"
                >
                  <Download className="h-3.5 w-3.5" />
                  Install v{updateInfo.version} &amp; Restart
                </button>
              )}
            </div>
          </div>

          {/* Backup / Restore */}
          <div
            className="rounded-[var(--radius-md)] border p-3"
            style={{
              borderColor: "var(--color-border)",
              backgroundColor: "var(--color-surface-inset)",
            }}
          >
            <div
              className="mb-2 flex items-center gap-2 text-[12px] font-semibold"
              style={{ color: "var(--color-text-primary)" }}
            >
              <Database
                className="h-4 w-4"
                style={{ color: "var(--color-accent-text)" }}
              />
              <span>Local Database Backup (labels, tasks &amp; settings only)</span>
            </div>
            <div className="flex flex-wrap gap-2">
              <button
                type="button"
                disabled={isBusy || !isTauriRuntime()}
                onClick={() => void handleBackup()}
                className="btn-secondary h-8 px-3 text-[12px]"
              >
                <Download className="h-3.5 w-3.5" />
                Export Backup
              </button>
              <button
                type="button"
                disabled={isBusy || !isTauriRuntime()}
                onClick={() => void handleRestore()}
                className="btn-outline h-8 px-3 text-[12px]"
              >
                <Upload className="h-3.5 w-3.5" />
                Restore Backup
              </button>
            </div>
          </div>

          <p
            className="text-[11px]"
            style={{ color: "var(--color-text-muted)" }}
          >
            Backups never contain passwords or login cookies. A system-wide
            Windows VPN works automatically with this app.
          </p>
        </div>
      </div>
    </div>
  );
}
