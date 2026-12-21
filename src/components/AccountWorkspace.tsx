import { useEffect, useRef, useState } from "react";
import {
  AlertCircle,
  ArrowLeft,
  ArrowRight,
  ExternalLink,
  Globe,
  Home,
  Moon,
  PanelRightOpen,
  RotateCw,
  ShieldCheck,
  Wifi,
} from "lucide-react";
import {
  extractIpcMessage,
  ipc,
  isTauriRuntime,
  type NetworkCheckDto,
} from "../lib/ipc";
import type { Account, TaskItem } from "../lib/types";

interface AccountWorkspaceProps {
  account: Account;
  slotNumber: number;
  tasks: TaskItem[];
  isTaskBoardCollapsed: boolean;
  isOverlayOpen: boolean;
  workspaceError: string | null;
  onDismissError: () => void;
  onExpandTaskBoard: () => void;
  onHibernateAccount: (accountId: string) => void;
  onAccountModeUpdated: (
    accountId: string,
    mode: "named_profile" | "data_directory"
  ) => void;
  onWorkspaceError: (message: string) => void;
  onGoHome: () => void;
}

export function AccountWorkspace({
  account,
  slotNumber,
  tasks,
  isTaskBoardCollapsed,
  isOverlayOpen,
  workspaceError,
  onDismissError,
  onExpandTaskBoard,
  onHibernateAccount,
  onAccountModeUpdated,
  onWorkspaceError,
  onGoHome,
}: AccountWorkspaceProps) {
  const viewportRef = useRef<HTMLDivElement | null>(null);
  const openedAccountRef = useRef<string | null>(null);
  const [networkInfo, setNetworkInfo] = useState<NetworkCheckDto | null>(null);
  const [isCheckingNet, setIsCheckingNet] = useState(false);

  const runningCount = tasks.filter((t) => t.status === "running").length;
  const todoCount = tasks.filter((t) => t.status === "waiting").length;
  const doneCount = tasks.filter((t) => t.status === "done").length;

  const isHibernated = account.status === "hibernated";

  // Open embedded isolated WebView inside the rounded Workspace frame
  // and keep its bounds + curved corners synced after sidebar animations & window resizes.
  useEffect(() => {
    if (!isTauriRuntime()) return;
    const el = viewportRef.current;
    if (!el) return;

    const shouldShow = !isOverlayOpen && !isHibernated;

    const getBounds = () => {
      const r = el.getBoundingClientRect();
      return {
        x: Math.round(r.left),
        y: Math.round(r.top),
        width: Math.max(0, Math.round(r.width)),
        height: Math.max(0, Math.round(r.height)),
      };
    };

    const syncNow = () => {
      const { x, y, width, height } = getBounds();
      void ipc
        .syncAccountWebviewBounds(
          account.id,
          x,
          y,
          width,
          height,
          shouldShow && width >= 10 && height >= 10
        )
        .catch(() => {
          // Ignore transient resize sync errors
        });
    };

    const openOrSync = () => {
      const { x, y, width, height } = getBounds();
      if (!shouldShow || width < 10 || height < 10) {
        syncNow();
        return;
      }

      if (openedAccountRef.current !== account.id) {
        openedAccountRef.current = account.id;
        void ipc
          .openAccountWindow(account.id, x, y, width, height)
          .then((actualMode) => {
            if (
              actualMode === "named_profile" ||
              actualMode === "data_directory"
            ) {
              onAccountModeUpdated(account.id, actualMode);
            }
            window.requestAnimationFrame(syncNow);
          })
          .catch((err) => {
            openedAccountRef.current = null;
            onWorkspaceError(extractIpcMessage(err));
          });
      } else {
        syncNow();
      }
    };

    if (isHibernated && openedAccountRef.current === account.id) {
      openedAccountRef.current = null;
    }

    const rafId = window.requestAnimationFrame(openOrSync);
    const settleTimer1 = window.setTimeout(syncNow, 210);
    const settleTimer2 = window.setTimeout(syncNow, 420);

    const observer = new ResizeObserver(() => {
      openOrSync();
    });
    observer.observe(el);

    const handleWindowResize = () => syncNow();
    window.addEventListener("resize", handleWindowResize);

    return () => {
      window.cancelAnimationFrame(rafId);
      window.clearTimeout(settleTimer1);
      window.clearTimeout(settleTimer2);
      observer.disconnect();
      window.removeEventListener("resize", handleWindowResize);
    };
  }, [
    account.id,
    isHibernated,
    isOverlayOpen,
    isTaskBoardCollapsed,
    onAccountModeUpdated,
    onWorkspaceError,
  ]);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    return () => {
      void ipc.hideAllAccountWebviews().catch(() => {
        // Ignore unmount hide errors
      });
    };
  }, []);

  const handleNavigate = (action: "back" | "forward" | "reload") => {
    if (!isTauriRuntime() || isHibernated) return;
    void ipc.navigateAccountWebview(account.id, action).catch((err) => {
      onWorkspaceError(extractIpcMessage(err));
    });
  };

  const handleResume = () => {
    if (!isTauriRuntime()) return;
    const el = viewportRef.current;
    if (!el) return;
    onDismissError();
    const r = el.getBoundingClientRect();
    openedAccountRef.current = account.id;
    void ipc
      .openAccountWindow(
        account.id,
        Math.round(r.left),
        Math.round(r.top),
        Math.max(100, Math.round(r.width)),
        Math.max(100, Math.round(r.height))
      )
      .then((actualMode) => {
        if (actualMode === "named_profile" || actualMode === "data_directory") {
          onAccountModeUpdated(account.id, actualMode);
        }
        window.requestAnimationFrame(() => {
          const live = el.getBoundingClientRect();
          void ipc
            .syncAccountWebviewBounds(
              account.id,
              Math.round(live.left),
              Math.round(live.top),
              Math.max(0, Math.round(live.width)),
              Math.max(0, Math.round(live.height)),
              true
            )
            .catch(() => {});
        });
      })
      .catch((err) => {
        openedAccountRef.current = null;
        onWorkspaceError(extractIpcMessage(err));
      });
  };

  const handleCheckNetwork = () => {
    if (!isTauriRuntime()) return;
    setIsCheckingNet(true);
    void ipc
      .checkNetworkConnectivity(account.providerId)
      .then(setNetworkInfo)
      .catch((err) => onWorkspaceError(extractIpcMessage(err)))
      .finally(() => setIsCheckingNet(false));
  };

  const handleChromeFallback = () => {
    if (!isTauriRuntime()) return;
    void ipc
      .openInChromeFallback(account.id)
      .catch((err) => onWorkspaceError(extractIpcMessage(err)));
  };

  return (
    <main
      className="flex min-w-0 flex-1 flex-col overflow-hidden"
      style={{ backgroundColor: "var(--color-bg)" }}
    >
      {/* Compact Top Browser Navigation Bar */}
      <div
        className="flex h-11 shrink-0 items-center justify-between gap-2 border-b px-2.5"
        style={{
          backgroundColor: "var(--color-surface)",
          borderColor: "var(--color-border)",
        }}
      >
        <div className="flex min-w-0 items-center gap-1.5">
          <button
            type="button"
            onClick={onGoHome}
            title="Home / Master Board"
            aria-label="Home / Master Board"
            className="btn-outline h-7 px-2 text-[11.5px]"
          >
            <Home
              className="h-3.5 w-3.5"
              style={{ color: "var(--color-accent-text)" }}
            />
            <span className="hidden sm:inline">Home</span>
          </button>

          <span
            className="mx-0.5 h-4 w-px"
            style={{ backgroundColor: "var(--color-border)" }}
            aria-hidden="true"
          />

          <button
            type="button"
            disabled={isHibernated}
            onClick={() => handleNavigate("back")}
            title="Back"
            aria-label="Back"
            className="btn-outline h-7 w-7 p-0 disabled:opacity-45"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            disabled={isHibernated}
            onClick={() => handleNavigate("forward")}
            title="Forward"
            aria-label="Forward"
            className="btn-outline h-7 w-7 p-0 disabled:opacity-45"
          >
            <ArrowRight className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            disabled={isHibernated}
            onClick={() => handleNavigate("reload")}
            title="Refresh"
            aria-label="Refresh"
            className="btn-outline h-7 w-7 p-0 disabled:opacity-45"
          >
            <RotateCw className="h-3.5 w-3.5" />
          </button>

          <span
            className="mx-0.5 h-4 w-px"
            style={{ backgroundColor: "var(--color-border)" }}
            aria-hidden="true"
          />

          <span className="muse-logo-badge flex h-6 w-6 shrink-0 items-center justify-center rounded-[5px] p-0.5">
            <img
              src="/brand/muse-logo.png"
              alt="Muse"
              className="h-4 w-4 object-contain"
              draggable={false}
            />
          </span>

          <h1
            className="truncate text-[13.5px] font-semibold"
            style={{ color: "var(--color-text-primary)" }}
          >
            {account.label}
          </h1>

          {slotNumber <= 9 && (
            <kbd className="kbd-chip hidden md:inline-flex">
              Ctrl+{slotNumber}
            </kbd>
          )}
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onClick={handleChromeFallback}
            title="Open in isolated Chrome (fallback)"
            aria-label="Open in Chrome fallback"
            className="btn-outline h-7 w-7 p-0"
          >
            <Globe className="h-3.5 w-3.5" />
          </button>

          {account.status === "open" ? (
            <button
              type="button"
              onClick={() => onHibernateAccount(account.id)}
              title="Hibernate session to save RAM"
              className="btn-warning-soft h-7 px-2.5 text-[11.5px]"
            >
              <Moon className="h-3 w-3" />
              <span className="hidden md:inline">Hibernate</span>
            </button>
          ) : (
            <button
              type="button"
              onClick={handleResume}
              className="btn-secondary h-7 px-2.5 text-[11.5px]"
            >
              <ExternalLink className="h-3 w-3" />
              <span className="hidden sm:inline">Resume</span>
            </button>
          )}

          {isTaskBoardCollapsed && (
            <button
              type="button"
              onClick={onExpandTaskBoard}
              title="Open account Task Board"
              className="btn-outline h-7 px-2.5 text-[11.5px]"
            >
              <PanelRightOpen
                className="h-3 w-3"
                style={{ color: "var(--color-accent-text)" }}
              />
              <span className="tabular-nums hidden sm:inline">
                Tasks ({tasks.length})
              </span>
            </button>
          )}
        </div>
      </div>

      {/* Inline Workspace Error Banner (never hidden behind Home page!) */}
      {workspaceError && (
        <div
          role="alert"
          className="mx-2.5 mt-2 flex flex-wrap items-center justify-between gap-2 rounded-[var(--radius-md)] border px-3 py-2 text-[12px]"
          style={{
            borderColor: "var(--color-warning-border)",
            backgroundColor: "var(--color-warning-soft)",
            color: "var(--color-warning-text)",
          }}
        >
          <div className="flex min-w-0 items-center gap-2">
            <AlertCircle className="h-4 w-4 shrink-0" />
            <span className="truncate">{workspaceError}</span>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={handleCheckNetwork}
              disabled={isCheckingNet}
              className="btn-outline h-6 px-2 text-[11px]"
            >
              <Wifi className="h-3 w-3" />
              {isCheckingNet ? "Checking..." : "Check Network"}
            </button>
            <button
              type="button"
              onClick={handleResume}
              className="btn-outline h-6 px-2 text-[11px]"
            >
              Retry
            </button>
            <button
              type="button"
              onClick={onDismissError}
              className="rounded px-1.5 py-0.5 text-[11px] font-semibold hover:bg-[var(--color-surface-hover)]"
            >
              Dismiss
            </button>
          </div>
        </div>
      )}

      {/* Rounded-Corner Frame Wrapping the Full Available Workspace */}
      <div className="flex min-h-0 flex-1 p-2.5">
        <div
          className="flex min-h-0 flex-1 overflow-hidden rounded-[var(--radius-xl)] border"
          style={{
            borderColor: "var(--color-border-strong)",
            backgroundColor: "var(--color-surface)",
            boxShadow: "var(--shadow-surface)",
          }}
        >
          <div
            ref={viewportRef}
            className="relative flex min-h-0 flex-1 flex-col items-center justify-center p-6 text-center"
          >
            {isHibernated ? (
              <div className="surface-reflective max-w-md rounded-[var(--radius-xl)] p-7">
                <Moon
                  className="mx-auto mb-3 h-8 w-8"
                  style={{ color: "var(--color-warning-text)" }}
                />
                <h2
                  className="text-[16px] font-semibold"
                  style={{ color: "var(--color-text-primary)" }}
                >
                  {account.label} is Hibernated
                </h2>
                <p
                  className="mt-1.5 text-[12.5px]"
                  style={{ color: "var(--color-text-secondary)" }}
                >
                  Sleeping to save RAM. Your login session is preserved inside
                  this account&apos;s isolated profile.
                </p>
                <div className="mt-4 flex items-center justify-center gap-2">
                  <button
                    type="button"
                    onClick={handleResume}
                    className="btn-primary h-9 px-4 text-[13px]"
                  >
                    Resume Session
                  </button>
                  <button
                    type="button"
                    onClick={handleChromeFallback}
                    className="btn-outline h-9 px-3 text-[12.5px]"
                  >
                    Open in Chrome
                  </button>
                </div>
              </div>
            ) : (
              <div className="surface-reflective max-w-md rounded-[var(--radius-xl)] p-7">
                <span className="muse-logo-badge mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-[var(--radius-lg)] p-1.5">
                  <img
                    src="/brand/muse-logo.png"
                    alt="Muse"
                    className="h-8 w-8 object-contain"
                    draggable={false}
                  />
                </span>
                <h2
                  className="text-[16px] font-semibold"
                  style={{ color: "var(--color-text-primary)" }}
                >
                  Loading {account.label}...
                </h2>
                <p
                  className="mt-1.5 text-[12.5px]"
                  style={{ color: "var(--color-text-secondary)" }}
                >
                  {isTauriRuntime()
                    ? "Embedding isolated muse.ai session inside this curved Workspace frame."
                    : "Embedded WebView runs inside the desktop app (muse.ai)."}
                </p>

                {networkInfo && (
                  <p
                    className="mt-3 rounded-[var(--radius-md)] border px-3 py-2 text-[11.5px]"
                    style={
                      networkInfo.tcpOk
                        ? {
                            borderColor: "var(--color-success-border)",
                            backgroundColor: "var(--color-success-soft)",
                            color: "var(--color-success-text)",
                          }
                        : {
                            borderColor: "var(--color-warning-border)",
                            backgroundColor: "var(--color-warning-soft)",
                            color: "var(--color-warning-text)",
                          }
                    }
                  >
                    {networkInfo.message}
                  </p>
                )}

                <div
                  className="mt-4 inline-flex items-center gap-1.5 rounded-[var(--radius-md)] border px-3 py-1.5 text-[11.5px]"
                  style={{
                    borderColor: "var(--color-accent-border)",
                    backgroundColor: "var(--color-accent-soft)",
                    color: "var(--color-accent-text)",
                  }}
                >
                  <ShieldCheck className="h-3.5 w-3.5" />
                  <span>Isolated profile active</span>
                </div>
                <div className="mt-4 flex flex-wrap items-center justify-center gap-2">
                  <button
                    type="button"
                    onClick={handleCheckNetwork}
                    disabled={isCheckingNet}
                    className="btn-outline h-7 px-2.5 text-[11.5px]"
                  >
                    <Wifi className="h-3 w-3" />
                    {isCheckingNet ? "Checking..." : "Check Network"}
                  </button>
                  <button
                    type="button"
                    onClick={handleChromeFallback}
                    className="btn-outline h-7 px-2.5 text-[11.5px]"
                  >
                    <Globe className="h-3 w-3" />
                    Chrome Fallback
                  </button>
                </div>
                <div className="mt-3 flex flex-wrap items-center justify-center gap-2">
                  <span className="badge-neutral tabular-nums px-2 py-1 text-[11px]">
                    To Do: {todoCount}
                  </span>
                  <span className="badge-neutral tabular-nums px-2 py-1 text-[11px]">
                    Running: {runningCount}
                  </span>
                  <span className="badge-success tabular-nums px-2 py-1 text-[11px]">
                    Done: {doneCount}
                  </span>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </main>
  );
}
