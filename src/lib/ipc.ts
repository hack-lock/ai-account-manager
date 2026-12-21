import { invoke } from "@tauri-apps/api/core";
import type {
  AccountStatus,
  IpcErrorPayload,
  ProviderDescriptor,
  ProviderId,
  TaskStatus,
  ThemePreference,
  TierConfig,
} from "./types";

export interface AccountRecordDto {
  id: string;
  providerId: ProviderId;
  label: string;
  isolationMode: "named_profile" | "data_directory";
  sortOrder: number;
  isPinned: boolean;
  createdAt: string;
  updatedAt: string;
  lastOpenedAt: string | null;
}

export interface TaskRecordDto {
  id: string;
  accountId: string;
  title: string;
  note: string;
  status: TaskStatus;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface WebView2InfoDto {
  version: string | null;
  major: number | null;
  supportsNamedProfiles: boolean;
  activeMode: "named_profile" | "data_directory";
}

export interface AccountStatusEventDto {
  accountId: string;
  status: AccountStatus;
}

export interface AppLockStatusDto {
  locked: boolean;
  cooldownSecs: number;
}

export interface NetworkCheckDto {
  host: string;
  dnsOk: boolean;
  dnsMs: number;
  resolvedIp: string | null;
  tcpOk: boolean;
  tcpMs: number;
  message: string;
}

export interface ChromeLaunchDto {
  launchMs: number;
  pid: number;
}

export interface MemoryPolicyDto {
  totalMb: number;
  freeMb: number;
  modeLabel: string;
  recommendedMaxOpen: number;
  recommendedHibernateMinutes: number;
}

export interface UpdateCheckDto {
  available: boolean;
  currentVersion: string;
  version: string | null;
  notes: string | null;
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function extractIpcMessage(err: unknown): string {
  if (typeof err === "object" && err !== null && "message" in err) {
    const maybe = err as Partial<IpcErrorPayload>;
    if (typeof maybe.message === "string" && maybe.message.trim().length > 0) {
      return maybe.message;
    }
  }
  if (typeof err === "string" && err.trim().length > 0) {
    return err;
  }
  return "Operation failed. Please try again.";
}

export const ipc = {
  getAppLockStatus: () => invoke<AppLockStatusDto>("get_app_lock_status"),

  unlockApp: (code: string) => invoke<AppLockStatusDto>("unlock_app", { code }),

  lockApp: () => invoke<AppLockStatusDto>("lock_app"),

  listProviders: () => invoke<ProviderDescriptor[]>("list_providers"),

  listAccounts: (providerId: ProviderId) =>
    invoke<AccountRecordDto[]>("list_accounts", { providerId }),

  getTierInfo: (providerId: ProviderId) =>
    invoke<TierConfig>("get_tier_info", { providerId }),

  addAccount: (providerId: ProviderId, label: string) =>
    invoke<AccountRecordDto>("add_account", { providerId, label }),

  renameAccount: (id: string, label: string) =>
    invoke<AccountRecordDto>("rename_account", { id, label }),

  setAccountPinned: (id: string, isPinned: boolean) =>
    invoke<AccountRecordDto>("set_account_pinned", { id, isPinned }),

  removeAccount: async (id: string): Promise<void> => {
    await invoke("remove_account", { id });
  },

  openAccountWindow: (
    id: string,
    x: number,
    y: number,
    width: number,
    height: number
  ) => invoke<string>("open_account_window", { id, x, y, width, height }),

  syncAccountWebviewBounds: async (
    id: string,
    x: number,
    y: number,
    width: number,
    height: number,
    visible: boolean
  ): Promise<void> => {
    await invoke("sync_account_webview_bounds", {
      id,
      bounds: { x, y, width, height },
      visible,
    });
  },

  hideAllAccountWebviews: async (): Promise<void> => {
    await invoke("hide_all_account_webviews");
  },

  navigateAccountWebview: async (
    id: string,
    action: "back" | "forward" | "reload" | "home"
  ): Promise<void> => {
    await invoke("navigate_account_webview", { id, action });
  },

  hibernateAccountWindow: (id: string) =>
    invoke<boolean>("hibernate_account_window", { id }),

  hibernateAllWindows: () => invoke<number>("hibernate_all_windows"),

  getAccountStatuses: () =>
    invoke<Record<string, AccountStatus>>("get_account_statuses"),

  getWebView2Info: () => invoke<WebView2InfoDto>("get_webview2_runtime_info"),

  getThemePreference: () => invoke<ThemePreference>("get_theme_preference"),

  setThemePreference: async (theme: ThemePreference): Promise<void> => {
    await invoke("set_theme_preference", { theme });
  },

  getPlainSettings: () => invoke<Record<string, string>>("get_plain_settings"),

  setAppSetting: async (key: string, value: string): Promise<void> => {
    await invoke("set_app_setting", { key, value });
  },

  listTasks: (providerId: ProviderId) =>
    invoke<TaskRecordDto[]>("list_tasks", { providerId }),

  addTask: (accountId: string, title: string) =>
    invoke<TaskRecordDto>("add_task", { accountId, title }),

  updateTaskStatus: (taskId: string, status: TaskStatus) =>
    invoke<TaskRecordDto>("update_task_status", { taskId, status }),

  deleteTask: async (taskId: string): Promise<void> => {
    await invoke("delete_task", { taskId });
  },

  backupDatabase: async (destPath: string): Promise<void> => {
    await invoke("backup_database", { destPath });
  },

  restoreDatabase: async (srcPath: string): Promise<void> => {
    await invoke("restore_database", { srcPath });
  },

  checkNetworkConnectivity: (providerId: ProviderId) =>
    invoke<NetworkCheckDto>("check_network_connectivity", { providerId }),

  isChromeAvailable: () => invoke<boolean>("is_chrome_available"),

  openInChromeFallback: (id: string) =>
    invoke<ChromeLaunchDto>("open_account_in_chrome_fallback", { id }),

  getSystemMemoryInfo: () => invoke<MemoryPolicyDto>("get_system_memory_info"),

  checkForAppUpdate: () => invoke<UpdateCheckDto>("check_for_app_update"),

  installAppUpdate: () => invoke<boolean>("install_app_update"),
};
