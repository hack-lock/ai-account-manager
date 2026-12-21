export type ProviderId = "muse" | "claude" | "antigravity" | "other";

export interface ProviderDescriptor {
  id: ProviderId;
  name: string;
  enabled: boolean;
  statusLabel: string;
  entryUrl: string | null;
}

export type AccountStatus = "closed" | "open" | "hibernated";

export interface Account {
  id: string;
  providerId: ProviderId;
  label: string;
  isolationMode: "named_profile" | "data_directory";
  sortOrder: number;
  status: AccountStatus;
  isPinned: boolean;
  createdAt: string;
  updatedAt: string;
  lastOpenedAt: string | null;
}

export type TaskStatus = "waiting" | "running" | "done";

export interface TaskItem {
  id: string;
  accountId: string;
  title: string;
  status: TaskStatus;
  createdAt: string;
}

export interface TierConfig {
  tierMode: "free" | "paid";
  name: "Free" | "Paid";
  currentCount: number;
  maxAccounts: number;
  designCap: number;
}

export type ThemePreference = "auto" | "light" | "dark";
export type ResolvedTheme = "light" | "dark";

export interface IpcErrorPayload {
  code: string;
  message: string;
  current?: number;
  max?: number;
  tier?: string;
}
