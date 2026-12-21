import type {
  Account,
  ProviderDescriptor,
  TaskItem,
  TierConfig,
} from "./types";

export const PROVIDERS: ProviderDescriptor[] = [
  {
    id: "muse",
    name: "Muse",
    enabled: true,
    statusLabel: "Active",
    entryUrl: "https://muse.ai",
  },
  {
    id: "claude",
    name: "Claude",
    enabled: false,
    statusLabel: "Coming later",
    entryUrl: null,
  },
  {
    id: "antigravity",
    name: "Antigravity",
    enabled: false,
    statusLabel: "Coming later",
    entryUrl: null,
  },
  {
    id: "other",
    name: "Other AIs",
    enabled: false,
    statusLabel: "Coming later",
    entryUrl: null,
  },
];

export const DEFAULT_FREE_TIER: TierConfig = {
  tierMode: "free",
  name: "Free",
  currentCount: 0,
  maxAccounts: 5,
  designCap: 50,
};

export const INITIAL_PREVIEW_ACCOUNTS: Account[] = [];
export const INITIAL_PREVIEW_TASKS: TaskItem[] = [];
