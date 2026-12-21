import { useState } from "react";
import {
  AlertCircle,
  LayoutGrid,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
} from "lucide-react";
import { ProviderLogo } from "./ProviderLogo";
import type { Account, TierConfig } from "../lib/types";

interface AccountSidebarProps {
  accounts: Account[];
  activeAccountId: string | null;
  tier: TierConfig;
  isCollapsed: boolean;
  onToggleCollapse: () => void;
  onSelectAccount: (accountId: string) => void;
  onAddAccount: (
    label: string
  ) => Promise<{ ok: true } | { ok: false; error: string }>;
  onGoHome: () => void;
}

function StatusDot({ status }: { status: Account["status"] }) {
  if (status === "open") {
    return (
      <span
        className="h-2 w-2 rounded-full border"
        style={{
          backgroundColor: "var(--color-success)",
          borderColor: "var(--color-surface)",
        }}
        title="Open"
      />
    );
  }
  if (status === "hibernated") {
    return (
      <span
        className="h-2 w-2 rounded-full border"
        style={{
          backgroundColor: "var(--color-warning)",
          borderColor: "var(--color-surface)",
        }}
        title="Hibernated"
      />
    );
  }
  return (
    <span
      className="h-2 w-2 rounded-full border"
      style={{
        backgroundColor: "var(--color-text-muted)",
        borderColor: "var(--color-surface)",
      }}
      title="Closed"
    />
  );
}

export function AccountSidebar({
  accounts,
  activeAccountId,
  tier,
  isCollapsed,
  onToggleCollapse,
  onSelectAccount,
  onAddAccount,
  onGoHome,
}: AccountSidebarProps) {
  const [isAdding, setIsAdding] = useState(false);
  const [newLabel, setNewLabel] = useState("");
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  const atLimit = accounts.length >= tier.maxAccounts;

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = newLabel.trim();
    if (!trimmed) {
      setErrorMessage("Enter a name.");
      return;
    }
    const result = await onAddAccount(trimmed);
    if (result.ok) {
      setNewLabel("");
      setIsAdding(false);
      setErrorMessage(null);
    } else {
      setErrorMessage(result.error);
    }
  };

  return (
    <aside
      aria-label="Muse accounts sidebar"
      className={`flex shrink-0 flex-col border-r p-2 transition-[width] duration-[180ms] ease-out ${
        isCollapsed ? "w-[62px]" : "w-[200px]"
      }`}
      style={{
        backgroundColor: "var(--color-surface)",
        borderColor: "var(--color-border)",
      }}
    >
      {/* Header + Collapse toggle */}
      <div
        className={`mb-2 flex items-center pt-0.5 ${
          isCollapsed ? "justify-center" : "justify-between px-1"
        }`}
      >
        {!isCollapsed && (
          <div className="flex min-w-0 items-center gap-1.5">
            <span className="muse-logo-badge flex h-5 w-5 shrink-0 items-center justify-center rounded-[5px] p-0.5">
              <img
                src="/brand/muse-logo.png"
                alt=""
                className="h-3.5 w-3.5 object-contain"
                draggable={false}
              />
            </span>
            <p
              className="truncate text-[10.5px] font-semibold tracking-[0.07em] uppercase"
              style={{ color: "var(--color-text-muted)" }}
            >
              Accounts
            </p>
          </div>
        )}
        <button
          type="button"
          onClick={onToggleCollapse}
          aria-label={
            isCollapsed ? "Expand accounts sidebar" : "Collapse accounts sidebar"
          }
          title={
            isCollapsed ? "Expand accounts sidebar" : "Collapse accounts sidebar"
          }
          className="flex h-7 w-7 items-center justify-center rounded-[var(--radius-sm)] transition-colors hover:bg-[var(--color-surface-hover)] hover:text-[var(--color-text-primary)]"
          style={{ color: "var(--color-text-muted)" }}
        >
          {isCollapsed ? (
            <PanelLeftOpen className="h-4 w-4" />
          ) : (
            <PanelLeftClose className="h-4 w-4" />
          )}
        </button>
      </div>

      {/* Back to Home & Master Task Board */}
      <button
        type="button"
        onClick={onGoHome}
        title="Home & Master Task Board"
        className={`btn-outline mb-2.5 h-8 w-full text-[12px] ${
          isCollapsed ? "px-0" : "justify-start px-2.5"
        }`}
      >
        <LayoutGrid
          className="h-3.5 w-3.5 shrink-0"
          style={{ color: "var(--color-accent-text)" }}
        />
        {!isCollapsed && <span className="truncate">Home &amp; Master</span>}
      </button>

      {/* Compact Account List */}
      <nav
        className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto pr-0.5"
        aria-label="Switch Muse account"
      >
        {accounts.map((account, index) => {
          const isSelected = account.id === activeAccountId;
          const slotNumber = index + 1;

          return (
            <button
              key={account.id}
              type="button"
              onClick={() => onSelectAccount(account.id)}
              title={`${account.label} (#${slotNumber}${
                slotNumber <= 9 ? ` · Ctrl+${slotNumber}` : ""
              })`}
              aria-current={isSelected ? "true" : undefined}
              className={`relative flex w-full items-center rounded-[var(--radius-md)] border text-left transition-all duration-[120ms] ${
                isCollapsed ? "justify-center p-1.5" : "gap-2 px-2 py-2"
              } ${
                isSelected
                  ? "surface-reflective"
                  : "border-transparent hover:bg-[var(--color-surface-hover)]"
              }`}
              style={
                isSelected
                  ? {
                      borderColor: "var(--color-primary-border)",
                      backgroundColor: "var(--color-secondary)",
                      color: "var(--color-text-primary)",
                    }
                  : {
                      color: "var(--color-text-secondary)",
                    }
              }
            >
              <div className="relative shrink-0">
                <ProviderLogo
                  providerId={account.providerId}
                  size="sm"
                  selected={isSelected}
                />
                <span className="absolute -right-0.5 -bottom-0.5">
                  <StatusDot status={account.status} />
                </span>
              </div>

              {!isCollapsed && (
                <div className="min-w-0 flex-1">
                  <p className="truncate text-[12px] font-semibold leading-tight">
                    {account.label}
                  </p>
                  <p
                    className="tabular-nums mt-0.5 flex items-center gap-1 text-[10px]"
                    style={{ color: "var(--color-text-muted)" }}
                  >
                    <span>#{slotNumber}</span>
                    {account.status === "hibernated" && (
                      <>
                        <span>·</span>
                        <Moon className="h-2.5 w-2.5" />
                        <span>Sleep</span>
                      </>
                    )}
                    {account.status === "open" && (
                      <>
                        <span>·</span>
                        <span style={{ color: "var(--color-success-text)" }}>
                          Active
                        </span>
                      </>
                    )}
                  </p>
                </div>
              )}
            </button>
          );
        })}
      </nav>

      {/* Compact Add Account control */}
      <div
        className="mt-2 border-t pt-2"
        style={{ borderColor: "var(--color-border)" }}
      >
        {errorMessage && !isCollapsed && (
          <div
            role="alert"
            className="mb-2 flex items-start gap-1.5 rounded-[var(--radius-sm)] border px-2 py-1.5 text-[10.5px]"
            style={{
              borderColor: "var(--color-warning-border)",
              backgroundColor: "var(--color-warning-soft)",
              color: "var(--color-warning-text)",
            }}
          >
            <AlertCircle className="mt-0.5 h-3 w-3 shrink-0" />
            <span>{errorMessage}</span>
          </div>
        )}

        {isAdding && !isCollapsed ? (
          <form
            onSubmit={(e) => void handleCreate(e)}
            className="flex flex-col gap-1.5"
          >
            <input
              type="text"
              autoFocus
              maxLength={60}
              value={newLabel}
              onChange={(e) => setNewLabel(e.target.value)}
              placeholder="Account name..."
              aria-label="New account name"
              className="input-field h-7 w-full px-2 text-[11.5px]"
            />
            <div className="flex gap-1">
              <button
                type="submit"
                className="btn-primary h-7 flex-1 text-[11px]"
              >
                Add
              </button>
              <button
                type="button"
                onClick={() => {
                  setIsAdding(false);
                  setNewLabel("");
                  setErrorMessage(null);
                }}
                className="btn-outline h-7 px-2 text-[11px]"
              >
                Cancel
              </button>
            </div>
          </form>
        ) : (
          <button
            type="button"
            disabled={atLimit}
            onClick={() => {
              if (isCollapsed) {
                onToggleCollapse();
              }
              setErrorMessage(null);
              setIsAdding(true);
            }}
            title={
              atLimit
                ? `Tier limit reached (${tier.maxAccounts} max)`
                : "Add Muse account"
            }
            className={`btn-secondary h-8 w-full text-[12px] ${
              isCollapsed ? "px-0" : "px-2.5"
            }`}
          >
            <Plus className="h-3.5 w-3.5 shrink-0" />
            {!isCollapsed && (
              <span className="truncate">
                {atLimit
                  ? `Limit (${accounts.length}/${tier.maxAccounts})`
                  : `Add (${accounts.length}/${tier.maxAccounts})`}
              </span>
            )}
          </button>
        )}
      </div>
    </aside>
  );
}
