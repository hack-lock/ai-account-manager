import { useState } from "react";
import {
  AlertCircle,
  Check,
  ExternalLink,
  Info,
  Moon,
  Pencil,
  Plus,
  ShieldCheck,
  Trash2,
  X,
} from "lucide-react";
import { ProviderLogo } from "./ProviderLogo";
import type {
  Account,
  AccountStatus,
  ProviderDescriptor,
  TierConfig,
} from "../lib/types";

type ActionResult = { ok: true } | { ok: false; error: string };

interface AccountsViewProps {
  provider: ProviderDescriptor;
  accounts: Account[];
  activeAccountId: string | null;
  tier: TierConfig;
  isLoading: boolean;
  globalError: string | null;
  onDismissGlobalError: () => void;
  onSelectAccount: (accountId: string) => void;
  onAddAccount: (label: string) => Promise<ActionResult>;
  onRenameAccount: (accountId: string, label: string) => Promise<ActionResult>;
  onOpenAccount: (accountId: string) => void;
  onHibernateAccount: (accountId: string) => void;
  onRemoveAccount: (accountId: string) => Promise<ActionResult>;
  onOpenSwitcher: () => void;
}

function StatusBadge({ status }: { status: AccountStatus }) {
  switch (status) {
    case "open":
      return (
        <span className="badge-success px-2 py-0.5 text-[11px] font-medium">
          <span
            className="h-1.5 w-1.5 rounded-full"
            style={{ backgroundColor: "var(--color-success)" }}
          />
          Open
        </span>
      );
    case "hibernated":
      return (
        <span className="badge-warning px-2 py-0.5 text-[11px] font-medium">
          <Moon className="h-3 w-3" />
          Hibernated
        </span>
      );
    case "closed":
      return (
        <span className="badge-neutral px-2 py-0.5 text-[11px] font-medium">
          Closed
        </span>
      );
  }
}

export function AccountsView({
  provider,
  accounts,
  activeAccountId,
  tier,
  isLoading,
  globalError,
  onDismissGlobalError,
  onSelectAccount,
  onAddAccount,
  onRenameAccount,
  onOpenAccount,
  onHibernateAccount,
  onRemoveAccount,
  onOpenSwitcher,
}: AccountsViewProps) {
  const [isAdding, setIsAdding] = useState(false);
  const [newLabel, setNewLabel] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editLabel, setEditLabel] = useState("");
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);

  const atLimit = accounts.length >= tier.maxAccounts;
  const visibleError = errorMessage ?? globalError;

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = newLabel.trim();
    if (!trimmed) {
      setErrorMessage("Please enter a name for the account.");
      return;
    }
    setIsBusy(true);
    const result = await onAddAccount(trimmed);
    setIsBusy(false);
    if (result.ok) {
      setNewLabel("");
      setIsAdding(false);
      setErrorMessage(null);
    } else {
      setErrorMessage(result.error);
    }
  };

  const handleStartRename = (account: Account) => {
    setEditingId(account.id);
    setEditLabel(account.label);
    setErrorMessage(null);
  };

  const handleConfirmRename = async (e: React.FormEvent, accountId: string) => {
    e.preventDefault();
    const trimmed = editLabel.trim();
    if (!trimmed) {
      setErrorMessage("Account name cannot be empty.");
      return;
    }
    setIsBusy(true);
    const result = await onRenameAccount(accountId, trimmed);
    setIsBusy(false);
    if (result.ok) {
      setEditingId(null);
      setEditLabel("");
      setErrorMessage(null);
    } else {
      setErrorMessage(result.error);
    }
  };

  const handleRemove = async (accountId: string) => {
    setIsBusy(true);
    const result = await onRemoveAccount(accountId);
    setIsBusy(false);
    if (!result.ok) {
      setErrorMessage(result.error);
    } else {
      setErrorMessage(null);
    }
  };

  return (
    <main
      className="flex min-w-0 flex-1 flex-col overflow-y-auto px-6 py-5"
      style={{ backgroundColor: "var(--color-bg)" }}
    >
      {/* Page Header */}
      <div className="mb-5 flex flex-wrap items-start justify-between gap-4">
        <div>
          <h1
            className="text-[22px] font-semibold tracking-[-0.02em]"
            style={{ color: "var(--color-text-primary)" }}
          >
            {provider.name} Accounts
          </h1>
          <p
            className="mt-1 text-[13px]"
            style={{ color: "var(--color-text-secondary)" }}
          >
            Add, rename, or remove accounts. Press{" "}
            <strong style={{ color: "var(--color-text-primary)" }}>Open</strong>{" "}
            to enter an account&apos;s isolated workspace.
          </p>
        </div>

        <div className="flex items-center gap-2.5">
          <div className="surface-reflective rounded-[var(--radius-md)] px-3 py-1.5 text-right">
            <p
              className="text-[10px] font-semibold tracking-[0.06em] uppercase"
              style={{ color: "var(--color-text-muted)" }}
            >
              {tier.name} Plan
            </p>
            <p
              className="tabular-nums text-[13px] font-semibold"
              style={{ color: "var(--color-text-primary)" }}
            >
              {accounts.length} / {tier.maxAccounts}
            </p>
          </div>

          <button
            type="button"
            disabled={isBusy}
            onClick={() => {
              if (atLimit) {
                setErrorMessage(
                  `${tier.name} tier limit reached (${tier.maxAccounts} accounts). Remove an account or upgrade to add more.`
                );
                return;
              }
              setErrorMessage(null);
              setIsAdding(true);
            }}
            className="btn-primary h-10 px-4 text-[13px]"
          >
            <Plus className="h-4 w-4" />
            Add Account
          </button>
        </div>
      </div>

      {/* Phase 4 status note */}
      <div
        className="mb-4 flex items-start gap-2.5 rounded-[var(--radius-md)] border px-3.5 py-2.5 text-[12px]"
        style={{
          borderColor: "var(--color-info-border)",
          backgroundColor: "var(--color-info-soft)",
          color: "var(--color-info-text)",
        }}
      >
        <Info className="mt-0.5 h-4 w-4 shrink-0" />
        <span>
          <strong>Offline-First SQLite Active:</strong> Accounts, tasks &amp;
          settings persist locally with zero passwords or cookies stored. Each
          account runs in its own isolated <code>muse.ai</code> session inside
          the Workspace.
        </span>
      </div>

      {/* Error / Tier limit alert */}
      {visibleError && (
        <div
          role="alert"
          className="mb-4 flex items-center justify-between gap-3 rounded-[var(--radius-md)] border px-4 py-2.5 text-[13px]"
          style={{
            borderColor: "var(--color-warning-border)",
            backgroundColor: "var(--color-warning-soft)",
            color: "var(--color-warning-text)",
          }}
        >
          <div className="flex items-center gap-2">
            <AlertCircle className="h-4 w-4 shrink-0" />
            <span>{visibleError}</span>
          </div>
          <button
            type="button"
            onClick={() => {
              setErrorMessage(null);
              onDismissGlobalError();
            }}
            className="rounded px-2 py-0.5 text-xs font-semibold hover:bg-[var(--color-surface-hover)]"
          >
            Dismiss
          </button>
        </div>
      )}

      {/* Inline Add Account Form */}
      {isAdding && (
        <form
          onSubmit={(e) => void handleCreate(e)}
          className="surface-reflective mb-4 flex flex-wrap items-center gap-2.5 rounded-[var(--radius-lg)] p-3.5"
          style={{ borderColor: "var(--color-primary-border)" }}
        >
          <input
            type="text"
            autoFocus
            maxLength={60}
            value={newLabel}
            onChange={(e) => setNewLabel(e.target.value)}
            placeholder="Account name (e.g. Work Muse, Personal)"
            aria-label="New account name"
            className="input-field h-9 min-w-[220px] flex-1 px-3 text-[13px]"
          />
          <button
            type="submit"
            disabled={isBusy}
            className="btn-primary h-9 px-4 text-[13px]"
          >
            Create
          </button>
          <button
            type="button"
            onClick={() => {
              setIsAdding(false);
              setNewLabel("");
              setErrorMessage(null);
            }}
            className="btn-outline h-9 px-3.5 text-[13px]"
          >
            Cancel
          </button>
        </form>
      )}

      {/* Accounts List */}
      <div className="flex flex-col gap-2.5">
        {isLoading ? (
          <div
            className="rounded-[var(--radius-lg)] border p-8 text-center text-[13px]"
            style={{
              borderColor: "var(--color-border)",
              backgroundColor: "var(--color-surface)",
              color: "var(--color-text-muted)",
            }}
          >
            Loading local accounts...
          </div>
        ) : accounts.length === 0 ? (
          <div
            className="rounded-[var(--radius-lg)] border border-dashed p-10 text-center"
            style={{
              borderColor: "var(--color-border-strong)",
              backgroundColor: "var(--color-surface)",
            }}
          >
            <p
              className="text-[15px] font-semibold"
              style={{ color: "var(--color-text-primary)" }}
            >
              No accounts saved yet
            </p>
            <p
              className="mt-1 text-[13px]"
              style={{ color: "var(--color-text-secondary)" }}
            >
              Click <strong>Add Account</strong> to create your first isolated{" "}
              {provider.name} profile. It will be saved locally in SQLite.
            </p>
          </div>
        ) : (
          accounts.map((account, index) => {
            const isSelected = account.id === activeAccountId;
            const isEditing = editingId === account.id;
            const shortcutLabel = index < 9 ? `Ctrl+${index + 1}` : null;

            return (
              <div
                key={account.id}
                onClick={() => onSelectAccount(account.id)}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (isEditing) return;
                  if (e.key === "Enter" || e.key === " ") {
                    e.preventDefault();
                    onSelectAccount(account.id);
                  }
                }}
                className={`flex flex-wrap items-center justify-between gap-4 px-4 py-3.5 ${
                  isSelected ? "card-panel-active" : "card-panel"
                }`}
              >
                <div className="flex min-w-0 flex-1 items-center gap-3">
                  <ProviderLogo
                    providerId={account.providerId}
                    size="lg"
                    selected={isSelected}
                  />

                  <div className="min-w-0 flex-1">
                    {isEditing ? (
                      <form
                        onSubmit={(e) => void handleConfirmRename(e, account.id)}
                        onClick={(e) => e.stopPropagation()}
                        className="flex flex-wrap items-center gap-2"
                      >
                        <input
                          type="text"
                          autoFocus
                          maxLength={60}
                          value={editLabel}
                          onChange={(e) => setEditLabel(e.target.value)}
                          aria-label="Rename account"
                          className="input-field h-8 min-w-[160px] flex-1 px-2.5 text-[13px]"
                        />
                        <button
                          type="submit"
                          disabled={isBusy}
                          aria-label="Save account name"
                          className="btn-primary h-8 w-8"
                        >
                          <Check className="h-3.5 w-3.5" />
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            setEditingId(null);
                            setEditLabel("");
                          }}
                          aria-label="Cancel rename"
                          className="btn-outline h-8 w-8"
                        >
                          <X className="h-3.5 w-3.5" />
                        </button>
                      </form>
                    ) : (
                      <>
                        <div className="flex flex-wrap items-center gap-2">
                          <h2
                            className="truncate text-[14.5px] font-semibold"
                            style={{ color: "var(--color-text-primary)" }}
                          >
                            {account.label}
                          </h2>
                          <StatusBadge status={account.status} />
                          {shortcutLabel && (
                            <kbd className="kbd-chip">{shortcutLabel}</kbd>
                          )}
                        </div>
                        <p
                          className="mt-0.5 text-[12px]"
                          style={{ color: "var(--color-text-muted)" }}
                        >
                          {account.status === "open"
                            ? "Isolated browser window is open"
                            : account.status === "hibernated"
                              ? "Hibernated to save RAM — session restores on open"
                              : `Saved locally · ${
                                  account.isolationMode === "named_profile"
                                    ? "Named profile"
                                    : "Dedicated folder"
                                }`}
                        </p>
                      </>
                    )}
                  </div>
                </div>

                {/* Actions */}
                {!isEditing && (
                  <div
                    className="flex items-center gap-1.5"
                    onClick={(e) => e.stopPropagation()}
                  >
                    {account.status === "open" && (
                      <button
                        type="button"
                        onClick={() => onHibernateAccount(account.id)}
                        className="btn-warning-soft h-8 px-3 text-[12px]"
                      >
                        <Moon className="h-3.5 w-3.5" />
                        Hibernate
                      </button>
                    )}

                    <button
                      type="button"
                      onClick={() => onOpenAccount(account.id)}
                      className="btn-secondary h-8 px-3.5 text-[12px]"
                    >
                      <ExternalLink className="h-3.5 w-3.5" />
                      {account.status === "open" ? "Focus" : "Open"}
                    </button>

                    <button
                      type="button"
                      onClick={() => handleStartRename(account)}
                      title={`Rename ${account.label}`}
                      aria-label={`Rename ${account.label}`}
                      className="btn-outline h-8 w-8"
                    >
                      <Pencil className="h-3.5 w-3.5" />
                    </button>

                    <button
                      type="button"
                      disabled={isBusy}
                      onClick={() => void handleRemove(account.id)}
                      title={`Remove ${account.label}`}
                      aria-label={`Remove ${account.label}`}
                      className="btn-icon-danger h-8 w-8"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                )}
              </div>
            );
          })
        )}
      </div>

      {/* Isolated virtual browser info card */}
      <div className="surface-reflective mt-5 rounded-[var(--radius-lg)] p-4">
        <div className="flex items-start justify-between gap-4">
          <div className="flex items-start gap-3">
            <div
              className="mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-md)] border"
              style={{
                backgroundColor: "var(--color-accent-soft)",
                borderColor: "var(--color-accent-border)",
                color: "var(--color-accent-text)",
              }}
            >
              <ShieldCheck className="h-4 w-4" />
            </div>
            <div>
              <h3
                className="text-[13.5px] font-semibold"
                style={{ color: "var(--color-text-primary)" }}
              >
                Isolated Pop-Up Virtual Browser
              </h3>
              <p
                className="mt-1 text-[12px] leading-relaxed"
                style={{ color: "var(--color-text-secondary)" }}
              >
                Each account uses its own separate WebView session and profile
                folder on official{" "}
                <code style={{ color: "var(--color-text-primary)" }}>
                  muse.ai
                </code>{" "}
                pages. Removing an account wipes its profile folder completely.
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={onOpenSwitcher}
            className="btn-outline h-8 shrink-0 px-3 text-[12px]"
          >
            Switch
          </button>
        </div>
      </div>

      {/* Required short VPN note */}
      <div className="mt-auto pt-5">
        <p
          className="text-[12px]"
          style={{ color: "var(--color-text-muted)" }}
        >
          Note: A system-wide Windows VPN works automatically with this app.
        </p>
      </div>
    </main>
  );
}
