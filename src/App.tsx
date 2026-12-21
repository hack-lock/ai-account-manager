import { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import { TitleBar } from "./components/TitleBar";
import { AiSidebar } from "./components/AiSidebar";
import { AccountSidebar } from "./components/AccountSidebar";
import { AccountsView } from "./components/AccountsView";
import { AccountWorkspace } from "./components/AccountWorkspace";
import { AccountSwitcher } from "./components/AccountSwitcher";
import { CommandPalette } from "./components/CommandPalette";
import { LockScreen } from "./components/LockScreen";
import { SettingsModal } from "./components/SettingsModal";
import { TaskBoard } from "./components/TaskBoard";
import { DEFAULT_FREE_TIER, PROVIDERS } from "./lib/previewData";
import {
  extractIpcMessage,
  ipc,
  isTauriRuntime,
  type AccountRecordDto,
  type AccountStatusEventDto,
  type TaskRecordDto,
} from "./lib/ipc";
import {
  applyResolvedTheme,
  getStoredThemePreference,
  resolveTheme,
  saveThemePreference,
  subscribeToSystemTheme,
} from "./lib/theme";
import type {
  Account,
  ProviderDescriptor,
  ProviderId,
  ResolvedTheme,
  TaskItem,
  TaskStatus,
  ThemePreference,
  TierConfig,
} from "./lib/types";

type ViewMode = "home" | "workspace";

function dtoToAccount(
  dto: AccountRecordDto,
  existingStatus?: Account["status"]
): Account {
  return {
    id: dto.id,
    providerId: dto.providerId,
    label: dto.label,
    isolationMode: dto.isolationMode,
    sortOrder: dto.sortOrder,
    status: existingStatus ?? "closed",
    isPinned: dto.isPinned,
    createdAt: dto.createdAt,
    updatedAt: dto.updatedAt,
    lastOpenedAt: dto.lastOpenedAt,
  };
}

function dtoToTask(dto: TaskRecordDto): TaskItem {
  return {
    id: dto.id,
    accountId: dto.accountId,
    title: dto.title,
    status: dto.status,
    createdAt: dto.createdAt,
  };
}

export default function App() {
  const [providers, setProviders] = useState<ProviderDescriptor[]>(PROVIDERS);
  const [activeProviderId, setActiveProviderId] = useState<ProviderId>("muse");
  const [viewMode, setViewMode] = useState<ViewMode>("home");
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [tier, setTier] = useState<TierConfig>(DEFAULT_FREE_TIER);
  const [settings, setSettings] = useState<Record<string, string>>({});
  const [isLoadingAccounts, setIsLoadingAccounts] = useState<boolean>(true);
  const [globalError, setGlobalError] = useState<string | null>(null);
  const [tasks, setTasks] = useState<TaskItem[]>([]);
  const [activeAccountId, setActiveAccountId] = useState<string | null>(null);
  const [isSwitcherOpen, setIsSwitcherOpen] = useState(false);
  const [isPaletteOpen, setIsPaletteOpen] = useState(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const [isLocked, setIsLocked] = useState<boolean>(true);
  const [lockCooldownSecs, setLockCooldownSecs] = useState<number>(0);
  const [isAiSidebarCollapsed, setIsAiSidebarCollapsed] = useState(false);
  const [isAccountSidebarCollapsed, setIsAccountSidebarCollapsed] =
    useState(false);
  const [isTaskBoardCollapsed, setIsTaskBoardCollapsed] = useState(false);
  const [themePreference, setThemePreference] = useState<ThemePreference>(() =>
    getStoredThemePreference()
  );
  const [resolvedTheme, setResolvedTheme] = useState<ResolvedTheme>(() =>
    resolveTheme(getStoredThemePreference())
  );

  const isOverlayOpen = isSwitcherOpen || isPaletteOpen || isSettingsOpen;

  // Sync resolved theme immediately and follow OS/device changes when set to "auto"
  useEffect(() => {
    const next = resolveTheme(themePreference);
    setResolvedTheme(next);
    applyResolvedTheme(next);

    if (themePreference !== "auto") return;

    return subscribeToSystemTheme((systemTheme) => {
      setResolvedTheme(systemTheme);
      applyResolvedTheme(systemTheme);
    });
  }, [themePreference]);

  const maybeNotify = useCallback(
    async (title: string, body: string) => {
      if (!isTauriRuntime()) return;
      if ((settings["notifications_enabled"] ?? "true") !== "true") return;
      try {
        let granted = await isPermissionGranted();
        if (!granted) {
          granted = (await requestPermission()) === "granted";
        }
        if (granted) {
          sendNotification({ title, body });
        }
      } catch {
        // Non-critical OS notification error
      }
    },
    [settings]
  );

  const refreshProviderData = useCallback(async (providerId: ProviderId) => {
    if (!isTauriRuntime()) {
      setIsLoadingAccounts(false);
      return;
    }

    try {
      const [dbAccounts, dbTier, liveStatuses, dbTasks, dbSettings] =
        await Promise.all([
          ipc.listAccounts(providerId),
          ipc.getTierInfo(providerId),
          ipc.getAccountStatuses(),
          ipc.listTasks(providerId),
          ipc.getPlainSettings(),
        ]);

      setAccounts((prev) => {
        const others = prev.filter((a) => a.providerId !== providerId);
        const mapped = dbAccounts.map((dto) =>
          dtoToAccount(dto, liveStatuses[dto.id] ?? "closed")
        );
        return [...others, ...mapped];
      });
      setTasks(dbTasks.map(dtoToTask));
      setSettings(dbSettings);
      setTier(dbTier);
      setActiveAccountId((prevId) => {
        if (prevId && dbAccounts.some((a) => a.id === prevId)) return prevId;
        return dbAccounts[0]?.id ?? null;
      });
      setGlobalError(null);
    } catch (err) {
      setGlobalError(extractIpcMessage(err));
    } finally {
      setIsLoadingAccounts(false);
    }
  }, []);

  // Check startup lock status + load saved theme preference safely before unlock
  useEffect(() => {
    if (!isTauriRuntime()) {
      setIsLoadingAccounts(false);
      return;
    }

    let active = true;
    Promise.all([ipc.getAppLockStatus(), ipc.getThemePreference()])
      .then(([lockStatus, dbTheme]) => {
        if (!active) return;
        setIsLocked(lockStatus.locked);
        setLockCooldownSecs(lockStatus.cooldownSecs);
        setThemePreference(dbTheme);
        saveThemePreference(dbTheme);
      })
      .catch((err) => {
        if (!active) return;
        setGlobalError(extractIpcMessage(err));
      });

    return () => {
      active = false;
    };
  }, []);

  // Load provider registry once unlocked
  useEffect(() => {
    if (isLocked || !isTauriRuntime()) return;

    let active = true;
    ipc
      .listProviders()
      .then((dbProviders) => {
        if (!active) return;
        setProviders(dbProviders);
      })
      .catch((err) => {
        if (!active) return;
        setGlobalError(extractIpcMessage(err));
      });

    return () => {
      active = false;
    };
  }, [isLocked]);

  // Listen for tray/backend lock events
  useEffect(() => {
    if (!isTauriRuntime()) return;

    let active = true;
    let unlisten: (() => void) | undefined;

    listen<boolean>("app-lock-changed", (event) => {
      if (!active) return;
      const locked = Boolean(event.payload);
      setIsLocked(locked);
      if (locked) {
        setIsSwitcherOpen(false);
        setIsPaletteOpen(false);
        setIsSettingsOpen(false);
        setViewMode("home");
        setAccounts([]);
        setTasks([]);
        setSettings({});
      }
    })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => {
        // Ignore listener errors outside desktop runtime
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  // Subscribe to real-time WebView lifecycle events from Rust
  useEffect(() => {
    if (!isTauriRuntime()) return;

    let active = true;
    let unlisten: (() => void) | undefined;

    listen<AccountStatusEventDto>("account-status-changed", (event) => {
      if (!active) return;
      const { accountId, status } = event.payload;
      setAccounts((prev) =>
        prev.map((acct) =>
          acct.id === accountId ? { ...acct, status } : acct
        )
      );
    })
      .then((fn) => {
        if (active) {
          unlisten = fn;
        } else {
          fn();
        }
      })
      .catch(() => {
        // Ignore listener errors outside desktop runtime
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  // Load accounts, tasks, tier info & settings only after unlock
  useEffect(() => {
    if (isLocked) return;
    void refreshProviderData(activeProviderId);
  }, [isLocked, activeProviderId, refreshProviderData]);

  const handleChangeTheme = (pref: ThemePreference) => {
    setThemePreference(pref);
    saveThemePreference(pref);
    if (isTauriRuntime()) {
      void ipc.setThemePreference(pref).catch((err) => {
        setGlobalError(extractIpcMessage(err));
      });
    }
  };

  const handleUpdateSetting = async (key: string, value: string) => {
    setSettings((prev) => ({ ...prev, [key]: value }));
    if (!isTauriRuntime()) return;
    try {
      await ipc.setAppSetting(key, value);
    } catch (err) {
      setGlobalError(extractIpcMessage(err));
    }
  };

  const activeProvider = useMemo<ProviderDescriptor>(
    () =>
      providers.find((p) => p.id === activeProviderId) ?? {
        id: "muse",
        name: "Muse",
        enabled: true,
        statusLabel: "Active",
        entryUrl: "https://muse.ai",
      },
    [providers, activeProviderId]
  );

  const providerAccounts = useMemo(
    () => accounts.filter((a) => a.providerId === activeProvider.id),
    [accounts, activeProvider.id]
  );

  const activeAccount = useMemo(
    () => providerAccounts.find((a) => a.id === activeAccountId) ?? null,
    [providerAccounts, activeAccountId]
  );

  const activeAccountSlot = useMemo(() => {
    if (!activeAccount) return 1;
    const idx = providerAccounts.findIndex((a) => a.id === activeAccount.id);
    return idx >= 0 ? idx + 1 : 1;
  }, [providerAccounts, activeAccount]);

  const providerAccountIds = useMemo(
    () => new Set(providerAccounts.map((a) => a.id)),
    [providerAccounts]
  );

  const displayedTasks = useMemo(() => {
    if (viewMode === "home") {
      return tasks.filter((t) => providerAccountIds.has(t.accountId));
    }
    return activeAccount
      ? tasks.filter((t) => t.accountId === activeAccount.id)
      : [];
  }, [viewMode, tasks, providerAccountIds, activeAccount]);

  const enterAccountWorkspace = (accountId: string, markOpen: boolean) => {
    setActiveAccountId(accountId);
    if (markOpen) {
      setAccounts((prev) =>
        prev.map((acct) =>
          acct.id === accountId ? { ...acct, status: "open" } : acct
        )
      );
    }
    if (viewMode === "home") {
      setIsTaskBoardCollapsed(true);
    }
    setViewMode("workspace");
  };

  const handleGoHome = () => {
    if (isTauriRuntime()) {
      void ipc.hideAllAccountWebviews().catch(() => {
        // Ignore transient hide errors
      });
    }
    setViewMode("home");
    setIsTaskBoardCollapsed(false);
  };

  const handleLockApp = useCallback(async () => {
    setIsSwitcherOpen(false);
    setIsPaletteOpen(false);
    setIsSettingsOpen(false);
    setViewMode("home");
    setIsLocked(true);
    setLockCooldownSecs(0);
    setAccounts([]);
    setTasks([]);
    setSettings({});
    if (isTauriRuntime()) {
      try {
        await ipc.lockApp();
      } catch {
        // Already locked locally and backend hides/locks on best effort
      }
    }
  }, []);

  // Global in-app shortcuts (disabled while locked): Ctrl+K, Ctrl+L, Ctrl+1..9
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (isLocked) return;
      if (!e.ctrlKey || e.altKey || e.shiftKey || e.metaKey) return;

      const keyLower = e.key.toLowerCase();
      if (keyLower === "k") {
        e.preventDefault();
        setIsSwitcherOpen(false);
        setIsSettingsOpen(false);
        setIsPaletteOpen((prev) => !prev);
        return;
      }

      if (keyLower === "l") {
        e.preventDefault();
        void handleLockApp();
        return;
      }

      const digit = Number.parseInt(e.key, 10);
      if (Number.isNaN(digit) || digit < 1 || digit > 9) return;
      const target = providerAccounts[digit - 1];
      if (!target) return;
      e.preventDefault();
      setIsPaletteOpen(false);
      setIsSwitcherOpen(false);
      setIsSettingsOpen(false);
      setActiveAccountId(target.id);
      if (viewMode === "home") {
        setIsTaskBoardCollapsed(true);
      }
      setViewMode("workspace");
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isLocked, providerAccounts, viewMode, handleLockApp]);

  const handleAddAccount = async (
    label: string
  ): Promise<{ ok: true } | { ok: false; error: string }> => {
    if (!isTauriRuntime()) {
      if (providerAccounts.length >= tier.maxAccounts) {
        return {
          ok: false,
          error: `${tier.name} tier limit reached (${tier.maxAccounts} accounts).`,
        };
      }
      const now = new Date().toISOString();
      const newAccount: Account = {
        id: crypto.randomUUID(),
        providerId: activeProvider.id,
        label,
        isolationMode: "named_profile",
        sortOrder: providerAccounts.length,
        status: "closed",
        isPinned: false,
        createdAt: now,
        updatedAt: now,
        lastOpenedAt: null,
      };
      setAccounts((prev) => [...prev, newAccount]);
      setActiveAccountId(newAccount.id);
      return { ok: true };
    }

    try {
      const created = await ipc.addAccount(activeProvider.id, label);
      const nextAccount = dtoToAccount(created);
      setAccounts((prev) => [...prev, nextAccount]);
      setActiveAccountId(nextAccount.id);
      setTier((prev) => ({
        ...prev,
        currentCount: prev.currentCount + 1,
      }));
      setGlobalError(null);
      return { ok: true };
    } catch (err) {
      return { ok: false, error: extractIpcMessage(err) };
    }
  };

  const handleRenameAccount = async (
    accountId: string,
    label: string
  ): Promise<{ ok: true } | { ok: false; error: string }> => {
    if (!isTauriRuntime()) {
      setAccounts((prev) =>
        prev.map((acct) =>
          acct.id === accountId ? { ...acct, label } : acct
        )
      );
      return { ok: true };
    }

    try {
      const updated = await ipc.renameAccount(accountId, label);
      setAccounts((prev) =>
        prev.map((acct) =>
          acct.id === accountId ? dtoToAccount(updated, acct.status) : acct
        )
      );
      setGlobalError(null);
      return { ok: true };
    } catch (err) {
      return { ok: false, error: extractIpcMessage(err) };
    }
  };

  const handleQuickAddFromSwitcher = () => {
    const nextNumber = providerAccounts.length + 1;
    void handleAddAccount(`Account ${nextNumber}`).then((result) => {
      if (!result.ok) {
        setGlobalError(result.error);
      }
    });
  };

  const handleOpenAccount = (accountId: string) => {
    enterAccountWorkspace(accountId, !isTauriRuntime());
    setAccounts((prev) =>
      prev.map((acct) =>
        acct.id === accountId && acct.status === "hibernated"
          ? { ...acct, status: "closed" }
          : acct
      )
    );
  };

  const handleAccountModeUpdated = useCallback(
    (accountId: string, mode: "named_profile" | "data_directory") => {
      setAccounts((prev) =>
        prev.map((acct) =>
          acct.id === accountId
            ? { ...acct, isolationMode: mode, status: "open" }
            : acct
        )
      );
      setGlobalError(null);
    },
    []
  );

  const handleWorkspaceError = useCallback((message: string) => {
    setGlobalError(message);
  }, []);

  const handleHibernateAccount = (accountId: string) => {
    if (!isTauriRuntime()) {
      setAccounts((prev) =>
        prev.map((acct) =>
          acct.id === accountId ? { ...acct, status: "hibernated" } : acct
        )
      );
      return;
    }

    void ipc
      .hibernateAccountWindow(accountId)
      .then(() => {
        setAccounts((prev) =>
          prev.map((acct) =>
            acct.id === accountId ? { ...acct, status: "hibernated" } : acct
          )
        );
      })
      .catch((err) => {
        setGlobalError(extractIpcMessage(err));
      });
  };

  const handleHibernateAll = () => {
    if (!isTauriRuntime()) {
      setAccounts((prev) =>
        prev.map((acct) =>
          acct.status === "open" ? { ...acct, status: "hibernated" } : acct
        )
      );
      return;
    }

    void ipc
      .hibernateAllWindows()
      .then((count) => {
        if (count > 0) {
          void maybeNotify(
            "Sessions Hibernated",
            `Hibernated ${count} active session(s) to free RAM.`
          );
        }
      })
      .catch((err) => {
        setGlobalError(extractIpcMessage(err));
      });
  };

  const handleRemoveAccount = async (
    accountId: string
  ): Promise<{ ok: true } | { ok: false; error: string }> => {
    if (isTauriRuntime()) {
      try {
        await ipc.removeAccount(accountId);
      } catch (err) {
        return { ok: false, error: extractIpcMessage(err) };
      }
    }

    setAccounts((prev) => {
      const next = prev.filter((acct) => acct.id !== accountId);
      if (activeAccountId === accountId) {
        const nextForProvider = next.find(
          (acct) => acct.providerId === activeProvider.id
        );
        setActiveAccountId(nextForProvider?.id ?? null);
        if (!nextForProvider) {
          setViewMode("home");
          setIsTaskBoardCollapsed(false);
        }
      }
      return next;
    });
    setTier((prev) => ({
      ...prev,
      currentCount: Math.max(0, prev.currentCount - 1),
    }));
    setTasks((prev) => prev.filter((task) => task.accountId !== accountId));
    setGlobalError(null);
    return { ok: true };
  };

  const handleAddTask = (accountId: string, title: string) => {
    if (!isTauriRuntime()) {
      setTasks((prev) => [
        ...prev,
        {
          id: `task-${crypto.randomUUID()}`,
          accountId,
          title,
          status: "waiting",
          createdAt: new Date().toISOString(),
        },
      ]);
      return;
    }

    void ipc
      .addTask(accountId, title)
      .then((dto) => {
        setTasks((prev) => [...prev, dtoToTask(dto)]);
      })
      .catch((err) => {
        setGlobalError(extractIpcMessage(err));
      });
  };

  const handleMoveTask = (taskId: string, nextStatus: TaskStatus) => {
    if (!isTauriRuntime()) {
      setTasks((prev) =>
        prev.map((task) =>
          task.id === taskId ? { ...task, status: nextStatus } : task
        )
      );
      return;
    }

    void ipc
      .updateTaskStatus(taskId, nextStatus)
      .then((dto) => {
        setTasks((prev) =>
          prev.map((task) => (task.id === taskId ? dtoToTask(dto) : task))
        );
        if (nextStatus === "done") {
          void maybeNotify("Task Completed", dto.title);
        }
      })
      .catch((err) => {
        setGlobalError(extractIpcMessage(err));
      });
  };

  const handleDeleteTask = (taskId: string) => {
    if (!isTauriRuntime()) {
      setTasks((prev) => prev.filter((task) => task.id !== taskId));
      return;
    }

    void ipc
      .deleteTask(taskId)
      .then(() => {
        setTasks((prev) => prev.filter((task) => task.id !== taskId));
      })
      .catch((err) => {
        setGlobalError(extractIpcMessage(err));
      });
  };

  const isInWorkspace = viewMode === "workspace" && activeAccount !== null;

  return (
    <div
      className="flex h-full w-full flex-col"
      style={{
        backgroundColor: "var(--color-bg)",
        color: "var(--color-text-primary)",
      }}
    >
      <TitleBar
        activeAccount={activeAccount}
        accountCount={providerAccounts.length}
        isLocked={isLocked}
        themePreference={themePreference}
        resolvedTheme={resolvedTheme}
        onChangeTheme={handleChangeTheme}
        onLockApp={() => void handleLockApp()}
        onOpenSwitcher={() => {
          setIsPaletteOpen(false);
          setIsSettingsOpen(false);
          setIsSwitcherOpen(true);
        }}
        onOpenPalette={() => {
          setIsSwitcherOpen(false);
          setIsSettingsOpen(false);
          setIsPaletteOpen(true);
        }}
        onOpenSettings={() => {
          setIsSwitcherOpen(false);
          setIsPaletteOpen(false);
          setIsSettingsOpen(true);
        }}
      />

      {isLocked ? (
        <LockScreen
          resolvedTheme={resolvedTheme}
          initialCooldownSecs={lockCooldownSecs}
          onUnlocked={() => {
            setLockCooldownSecs(0);
            setIsLocked(false);
          }}
        />
      ) : (
        <>
          <div className="flex min-h-0 flex-1 overflow-hidden">
        {isInWorkspace ? (
          <>
            <AccountSidebar
              accounts={providerAccounts}
              activeAccountId={activeAccountId}
              tier={tier}
              isCollapsed={isAccountSidebarCollapsed}
              onToggleCollapse={() =>
                setIsAccountSidebarCollapsed((prev) => !prev)
              }
              onSelectAccount={(id) => enterAccountWorkspace(id, false)}
              onAddAccount={handleAddAccount}
              onGoHome={handleGoHome}
            />

            <AccountWorkspace
              account={activeAccount}
              slotNumber={activeAccountSlot}
              tasks={displayedTasks}
              isTaskBoardCollapsed={isTaskBoardCollapsed}
              isOverlayOpen={isOverlayOpen}
              workspaceError={globalError}
              onDismissError={() => setGlobalError(null)}
              onExpandTaskBoard={() => setIsTaskBoardCollapsed(false)}
              onHibernateAccount={handleHibernateAccount}
              onAccountModeUpdated={handleAccountModeUpdated}
              onWorkspaceError={handleWorkspaceError}
              onGoHome={handleGoHome}
            />

            <TaskBoard
              mode="account"
              accounts={providerAccounts}
              activeAccount={activeAccount}
              tasks={displayedTasks}
              isCollapsed={isTaskBoardCollapsed}
              onToggleCollapse={() => setIsTaskBoardCollapsed((prev) => !prev)}
              onAddTask={handleAddTask}
              onMoveTask={handleMoveTask}
              onDeleteTask={handleDeleteTask}
            />
          </>
        ) : (
          <>
            <AiSidebar
              providers={providers}
              activeProviderId={activeProvider.id}
              activeAccountCount={providerAccounts.length}
              isCollapsed={isAiSidebarCollapsed}
              onToggleCollapse={() => setIsAiSidebarCollapsed((prev) => !prev)}
              onSelectProvider={(id) => {
                setActiveProviderId(id);
                handleGoHome();
              }}
              onOpenSwitcher={() => setIsSwitcherOpen(true)}
            />

            <AccountsView
              provider={activeProvider}
              accounts={providerAccounts}
              activeAccountId={activeAccountId}
              tier={tier}
              isLoading={isLoadingAccounts}
              globalError={globalError}
              onDismissGlobalError={() => setGlobalError(null)}
              onSelectAccount={(id) => setActiveAccountId(id)}
              onAddAccount={handleAddAccount}
              onRenameAccount={handleRenameAccount}
              onOpenAccount={handleOpenAccount}
              onHibernateAccount={handleHibernateAccount}
              onRemoveAccount={handleRemoveAccount}
              onOpenSwitcher={() => setIsSwitcherOpen(true)}
            />

            <TaskBoard
              mode="master"
              accounts={providerAccounts}
              activeAccount={activeAccount}
              tasks={displayedTasks}
              isCollapsed={isTaskBoardCollapsed}
              onToggleCollapse={() => setIsTaskBoardCollapsed((prev) => !prev)}
              onAddTask={handleAddTask}
              onMoveTask={handleMoveTask}
              onDeleteTask={handleDeleteTask}
              onSelectAccountWorkspace={(id) => enterAccountWorkspace(id, false)}
            />
          </>
        )}
      </div>

      <AccountSwitcher
        isOpen={isSwitcherOpen}
        accounts={providerAccounts}
        activeAccountId={activeAccountId}
        tier={tier}
        onClose={() => setIsSwitcherOpen(false)}
        onSelectAccount={(id) => enterAccountWorkspace(id, false)}
        onQuickAddAccount={handleQuickAddFromSwitcher}
      />

      <CommandPalette
        isOpen={isPaletteOpen}
        accounts={providerAccounts}
        onClose={() => setIsPaletteOpen(false)}
        onSelectAccount={(id) => enterAccountWorkspace(id, false)}
        onGoHome={handleGoHome}
        onHibernateAll={handleHibernateAll}
        onLockApp={() => void handleLockApp()}
        onOpenSettings={() => setIsSettingsOpen(true)}
        onChangeTheme={handleChangeTheme}
      />

      <SettingsModal
        isOpen={isSettingsOpen}
        tier={tier}
        settings={settings}
        onClose={() => setIsSettingsOpen(false)}
        onUpdateSetting={handleUpdateSetting}
        onDatabaseRestored={async () => {
          await refreshProviderData(activeProviderId);
        }}
        onNotify={maybeNotify}
      />
        </>
      )}
    </div>
  );
}
