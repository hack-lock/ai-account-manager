import { useState } from "react";
import {
  ArrowRight,
  CheckCircle2,
  Circle,
  PanelRightClose,
  PanelRightOpen,
  PlayCircle,
  Plus,
  Trash2,
} from "lucide-react";
import type { Account, TaskItem, TaskStatus } from "../lib/types";

interface TaskBoardProps {
  mode: "master" | "account";
  accounts: Account[];
  activeAccount: Account | null;
  tasks: TaskItem[];
  isCollapsed: boolean;
  onToggleCollapse: () => void;
  onAddTask: (accountId: string, title: string) => void;
  onMoveTask: (taskId: string, nextStatus: TaskStatus) => void;
  onDeleteTask: (taskId: string) => void;
  onSelectAccountWorkspace?: (accountId: string) => void;
}

const COLUMNS: {
  status: TaskStatus;
  label: string;
  nextStatus: TaskStatus;
  nextLabel: string;
  labelColor: string;
}[] = [
  {
    status: "waiting",
    label: "To Do",
    nextStatus: "running",
    nextLabel: "Start",
    labelColor: "var(--color-text-secondary)",
  },
  {
    status: "running",
    label: "Running",
    nextStatus: "done",
    nextLabel: "Done",
    labelColor: "var(--color-accent-text)",
  },
  {
    status: "done",
    label: "Done",
    nextStatus: "waiting",
    nextLabel: "Reopen",
    labelColor: "var(--color-success-text)",
  },
];

function StatusIcon({ status }: { status: TaskStatus }) {
  switch (status) {
    case "waiting":
      return (
        <Circle
          className="h-3.5 w-3.5"
          style={{ color: "var(--color-text-muted)" }}
        />
      );
    case "running":
      return (
        <PlayCircle
          className="h-3.5 w-3.5"
          style={{ color: "var(--color-accent-text)" }}
        />
      );
    case "done":
      return (
        <CheckCircle2
          className="h-3.5 w-3.5"
          style={{ color: "var(--color-success)" }}
        />
      );
  }
}

export function TaskBoard({
  mode,
  accounts,
  activeAccount,
  tasks,
  isCollapsed,
  onToggleCollapse,
  onAddTask,
  onMoveTask,
  onDeleteTask,
  onSelectAccountWorkspace,
}: TaskBoardProps) {
  const [newTaskTitle, setNewTaskTitle] = useState("");
  const [targetAccountId, setTargetAccountId] = useState<string>("");

  const isMaster = mode === "master";

  const resolvedTargetId = isMaster
    ? accounts.some((a) => a.id === targetAccountId)
      ? targetAccountId
      : (activeAccount?.id ?? accounts[0]?.id ?? "")
    : (activeAccount?.id ?? "");

  const accountMap = new Map(accounts.map((a) => [a.id, a]));

  const todoCount = tasks.filter((t) => t.status === "waiting").length;
  const runningCount = tasks.filter((t) => t.status === "running").length;
  const doneCount = tasks.filter((t) => t.status === "done").length;
  const totalCount = tasks.length;
  const donePercent =
    totalCount > 0 ? Math.round((doneCount / totalCount) * 100) : 0;

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!resolvedTargetId) return;
    const trimmed = newTaskTitle.trim();
    if (!trimmed) return;
    onAddTask(resolvedTargetId, trimmed);
    setNewTaskTitle("");
  };

  // Collapsed compact vertical rail — keeps task summary accessible
  if (isCollapsed) {
    return (
      <aside
        aria-label={isMaster ? "Master Task Board (collapsed)" : "Account Task Board (collapsed)"}
        className="flex w-[48px] shrink-0 flex-col items-center gap-3 border-l py-2.5 transition-[width] duration-[180ms] ease-out"
        style={{
          backgroundColor: "var(--color-surface)",
          borderColor: "var(--color-border)",
        }}
      >
        <button
          type="button"
          onClick={onToggleCollapse}
          aria-label="Expand task board"
          title={`Expand ${isMaster ? "Master Task Board" : "Task Board"}`}
          className="flex h-7 w-7 items-center justify-center rounded-[var(--radius-sm)] transition-colors hover:bg-[var(--color-surface-hover)] hover:text-[var(--color-text-primary)]"
          style={{ color: "var(--color-text-muted)" }}
        >
          <PanelRightOpen className="h-4 w-4" />
        </button>

        <span
          className="h-px w-6"
          style={{ backgroundColor: "var(--color-border)" }}
        />

        {/* Compact summary count pills */}
        <button
          type="button"
          onClick={onToggleCollapse}
          title={`To Do: ${todoCount}`}
          className="badge-neutral tabular-nums flex h-7 w-7 flex-col items-center justify-center text-[10px] font-bold"
        >
          {todoCount}
        </button>
        <button
          type="button"
          onClick={onToggleCollapse}
          title={`Running: ${runningCount}`}
          className="tabular-nums flex h-7 w-7 flex-col items-center justify-center rounded-[var(--radius-sm)] border text-[10px] font-bold"
          style={{
            borderColor: "var(--color-accent-border)",
            backgroundColor: "var(--color-accent-soft)",
            color: "var(--color-accent-text)",
          }}
        >
          {runningCount}
        </button>
        <button
          type="button"
          onClick={onToggleCollapse}
          title={`Done: ${doneCount}`}
          className="badge-success tabular-nums flex h-7 w-7 flex-col items-center justify-center text-[10px] font-bold"
        >
          {doneCount}
        </button>

        <div className="mt-auto">
          <span
            className="block [writing-mode:vertical-rl] rotate-180 text-[10px] font-semibold tracking-[0.1em] uppercase"
            style={{ color: "var(--color-text-muted)" }}
          >
            {isMaster ? "Master" : "Tasks"}
          </span>
        </div>
      </aside>
    );
  }

  return (
    <aside
      aria-label={isMaster ? "Master Task Board" : "Account Task Board"}
      className="flex w-[280px] shrink-0 flex-col border-l transition-[width] duration-[180ms] ease-out"
      style={{
        backgroundColor: "var(--color-surface)",
        borderColor: "var(--color-border)",
      }}
    >
      {/* Header + Collapse toggle */}
      <div
        className="flex items-start justify-between gap-2 border-b px-3.5 py-3"
        style={{ borderColor: "var(--color-border)" }}
      >
        <div className="min-w-0">
          <p
            className="text-[10.5px] font-semibold tracking-[0.07em] uppercase"
            style={{ color: "var(--color-text-muted)" }}
          >
            {isMaster ? "Master Task Board" : "Account Task Board"}
          </p>
          <p
            className="mt-0.5 truncate text-[13.5px] font-semibold"
            style={{ color: "var(--color-text-primary)" }}
          >
            {isMaster
              ? `All Muse Accounts (${accounts.length})`
              : activeAccount
                ? activeAccount.label
                : "No account selected"}
          </p>
        </div>

        <button
          type="button"
          onClick={onToggleCollapse}
          aria-label="Collapse task board"
          title="Collapse task board"
          className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[var(--radius-sm)] transition-colors hover:bg-[var(--color-surface-hover)] hover:text-[var(--color-text-primary)]"
          style={{ color: "var(--color-text-muted)" }}
        >
          <PanelRightClose className="h-4 w-4" />
        </button>
      </div>

      {/* Real task progress summary */}
      <div
        className="border-b px-3.5 py-2.5"
        style={{ borderColor: "var(--color-border)" }}
      >
        <div className="mb-1.5 flex items-center justify-between text-[11px]">
          <span style={{ color: "var(--color-text-secondary)" }}>
            Completion
          </span>
          <span
            className="tabular-nums font-semibold"
            style={{ color: "var(--color-text-primary)" }}
          >
            {doneCount}/{totalCount} ({donePercent}%)
          </span>
        </div>
        <div
          className="h-1.5 w-full overflow-hidden rounded-full"
          style={{ backgroundColor: "var(--color-surface-inset)" }}
        >
          <div
            className="h-full rounded-full transition-[width] duration-[180ms]"
            style={{
              width: `${donePercent}%`,
              backgroundColor: "var(--color-accent)",
            }}
          />
        </div>

        {!isMaster && activeAccount && (
          <p
            className="mt-2 text-[11px]"
            style={{ color: "var(--color-text-muted)" }}
          >
            Window:{" "}
            <strong
              style={{
                color:
                  activeAccount.status === "open"
                    ? "var(--color-success-text)"
                    : activeAccount.status === "hibernated"
                      ? "var(--color-warning-text)"
                      : "var(--color-text-secondary)",
              }}
            >
              {activeAccount.status === "open"
                ? "Active"
                : activeAccount.status === "hibernated"
                  ? "Hibernated"
                  : "Closed"}
            </strong>{" "}
            · {runningCount} running
          </p>
        )}
      </div>

      {/* Add Task */}
      <form
        onSubmit={handleSubmit}
        className="border-b p-3"
        style={{ borderColor: "var(--color-border)" }}
      >
        {isMaster && accounts.length > 0 && (
          <select
            value={resolvedTargetId}
            onChange={(e) => setTargetAccountId(e.target.value)}
            aria-label="Assign task to account"
            className="input-field mb-2 h-7 w-full px-2 text-[11.5px]"
          >
            {accounts.map((acct) => (
              <option key={acct.id} value={acct.id}>
                Assign to: {acct.label}
              </option>
            ))}
          </select>
        )}

        <div className="flex gap-2">
          <input
            type="text"
            maxLength={120}
            disabled={!resolvedTargetId}
            value={newTaskTitle}
            onChange={(e) => setNewTaskTitle(e.target.value)}
            placeholder={
              resolvedTargetId ? "Add a task..." : "Create an account first"
            }
            aria-label="New task title"
            className="input-field h-8 min-w-0 flex-1 px-2.5 text-[12.5px] disabled:opacity-50"
          />
          <button
            type="submit"
            disabled={!resolvedTargetId || !newTaskTitle.trim()}
            aria-label="Add task"
            className="btn-primary h-8 w-8 shrink-0"
          >
            <Plus className="h-4 w-4" />
          </button>
        </div>
      </form>

      {/* Columns */}
      <div className="flex flex-1 flex-col gap-4 overflow-y-auto p-3">
        {!isMaster && !activeAccount ? (
          <p
            className="px-2 py-8 text-center text-[12.5px]"
            style={{ color: "var(--color-text-muted)" }}
          >
            Select an account to manage its tasks.
          </p>
        ) : (
          COLUMNS.map((col) => {
            const items = tasks.filter((t) => t.status === col.status);

            return (
              <section key={col.status} aria-label={col.label}>
                <div className="mb-2 flex items-center justify-between px-0.5">
                  <div className="flex items-center gap-1.5">
                    <StatusIcon status={col.status} />
                    <h3
                      className="text-[11px] font-semibold tracking-[0.06em] uppercase"
                      style={{ color: col.labelColor }}
                    >
                      {col.label}
                    </h3>
                  </div>
                  <span className="badge-neutral tabular-nums px-1.5 py-0.5 text-[10px] font-semibold">
                    {items.length}
                  </span>
                </div>

                {items.length === 0 ? (
                  <p
                    className="rounded-[var(--radius-md)] border border-dashed px-3 py-2 text-[11.5px]"
                    style={{
                      borderColor: "var(--color-border)",
                      color: "var(--color-text-muted)",
                    }}
                  >
                    No tasks
                  </p>
                ) : (
                  <ul className="flex flex-col gap-2">
                    {items.map((task) => {
                      const owner = accountMap.get(task.accountId);

                      return (
                        <li key={task.id} className="card-panel p-2.5">
                          {isMaster && owner && (
                            <button
                              type="button"
                              onClick={() =>
                                onSelectAccountWorkspace?.(owner.id)
                              }
                              title={`Open ${owner.label} workspace`}
                              className="mb-1.5 inline-flex items-center rounded-[5px] border px-1.5 py-0.5 text-[10px] font-semibold transition-colors hover:border-[var(--color-primary-border)]"
                              style={{
                                borderColor: "var(--color-border-strong)",
                                backgroundColor: "var(--color-surface-inset)",
                                color: "var(--color-accent-text)",
                              }}
                            >
                              {owner.label}
                            </button>
                          )}

                          <p
                            className={`text-[12.5px] font-medium leading-snug ${
                              task.status === "done" ? "line-through" : ""
                            }`}
                            style={{
                              color:
                                task.status === "done"
                                  ? "var(--color-text-muted)"
                                  : "var(--color-text-primary)",
                            }}
                          >
                            {task.title}
                          </p>
                          <div className="mt-2 flex items-center justify-between gap-2">
                            <button
                              type="button"
                              onClick={() =>
                                onMoveTask(task.id, col.nextStatus)
                              }
                              className="btn-outline h-6 px-2 text-[10.5px] font-semibold"
                            >
                              {col.nextLabel}
                              <ArrowRight className="h-2.5 w-2.5" />
                            </button>

                            <button
                              type="button"
                              onClick={() => onDeleteTask(task.id)}
                              aria-label={`Delete task ${task.title}`}
                              className="btn-icon-danger h-6 w-6 border-transparent bg-transparent"
                            >
                              <Trash2 className="h-3 w-3" />
                            </button>
                          </div>
                        </li>
                      );
                    })}
                  </ul>
                )}
              </section>
            );
          })
        )}
      </div>

      <div
        className="border-t px-3.5 py-2"
        style={{ borderColor: "var(--color-border)" }}
      >
        <p
          className="text-[11px]"
          style={{ color: "var(--color-text-muted)" }}
        >
          {isMaster
            ? "Showing tasks across all Muse accounts."
            : "Isolated board — selected account only."}
        </p>
      </div>
    </aside>
  );
}
