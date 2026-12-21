import {
  Bot,
  Clock,
  Cpu,
  Layers,
  PanelLeftClose,
  PanelLeftOpen,
} from "lucide-react";
import type { ProviderDescriptor, ProviderId } from "../lib/types";

interface AiSidebarProps {
  providers: ProviderDescriptor[];
  activeProviderId: ProviderId;
  activeAccountCount: number;
  isCollapsed: boolean;
  onToggleCollapse: () => void;
  onSelectProvider: (id: ProviderId) => void;
  onOpenSwitcher: () => void;
}

function ProviderIcon({ id }: { id: ProviderId }) {
  switch (id) {
    case "muse":
      return (
        <img
          src="/brand/muse-logo.png"
          alt="Muse"
          className="h-5 w-5 object-contain"
          draggable={false}
        />
      );
    case "claude":
      return <Bot className="h-4 w-4" />;
    case "antigravity":
      return <Cpu className="h-4 w-4" />;
    case "other":
      return <Layers className="h-4 w-4" />;
  }
}

export function AiSidebar({
  providers,
  activeProviderId,
  activeAccountCount,
  isCollapsed,
  onToggleCollapse,
  onSelectProvider,
  onOpenSwitcher,
}: AiSidebarProps) {
  return (
    <aside
      className={`flex shrink-0 flex-col border-r p-2.5 transition-[width] duration-[180ms] ease-out ${
        isCollapsed ? "w-[68px]" : "w-[220px]"
      }`}
      style={{
        backgroundColor: "var(--color-surface)",
        borderColor: "var(--color-border)",
      }}
    >
      {/* Header + collapse toggle */}
      <div
        className={`mb-2.5 flex items-center pt-1 ${
          isCollapsed ? "justify-center" : "justify-between px-1.5"
        }`}
      >
        {!isCollapsed && (
          <p
            className="text-[11px] font-semibold tracking-[0.08em] uppercase"
            style={{ color: "var(--color-text-muted)" }}
          >
            Workspaces
          </p>
        )}
        <button
          type="button"
          onClick={onToggleCollapse}
          aria-label={isCollapsed ? "Expand sidebar" : "Collapse sidebar"}
          title={isCollapsed ? "Expand sidebar" : "Collapse sidebar"}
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

      {/* Provider list */}
      <nav className="flex flex-1 flex-col gap-1.5" aria-label="AI providers">
        {providers.map((provider) => {
          const isSelected = provider.id === activeProviderId;
          const isMuse = provider.id === "muse";

          return (
            <button
              key={provider.id}
              type="button"
              disabled={!provider.enabled}
              title={
                isCollapsed
                  ? `${provider.name}${provider.enabled ? "" : " — Coming later"}`
                  : undefined
              }
              onClick={() => {
                if (provider.enabled) {
                  onSelectProvider(provider.id);
                }
              }}
              aria-current={isSelected ? "page" : undefined}
              className={`flex w-full items-center rounded-[var(--radius-lg)] border text-left transition-all duration-[120ms] ${
                isCollapsed ? "justify-center p-2" : "gap-2.5 px-2.5 py-2.5"
              } ${
                isSelected
                  ? "surface-reflective"
                  : provider.enabled
                    ? "border-transparent hover:bg-[var(--color-surface-hover)]"
                    : "cursor-not-allowed border-transparent opacity-65"
              }`}
              style={
                isSelected
                  ? {
                      borderColor: "var(--color-primary-border)",
                      backgroundColor: "var(--color-secondary)",
                      color: "var(--color-text-primary)",
                    }
                  : {
                      color: provider.enabled
                        ? "var(--color-text-secondary)"
                        : "var(--color-text-muted)",
                    }
              }
            >
              <div
                className={`flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-md)] ${
                  isMuse ? "muse-logo-badge p-1" : ""
                }`}
                style={
                  isMuse
                    ? undefined
                    : {
                        backgroundColor: "var(--color-surface-elevated)",
                        border: "1px solid var(--color-border)",
                        color: "var(--color-text-muted)",
                      }
                }
              >
                <ProviderIcon id={provider.id} />
              </div>

              {!isCollapsed && (
                <div className="min-w-0 flex-1">
                  <p className="truncate text-[13.5px] font-semibold leading-tight">
                    {provider.name}
                  </p>
                  {provider.enabled ? (
                    <p
                      className="tabular-nums mt-0.5 flex items-center gap-1.5 text-[11px] font-medium"
                      style={{ color: "var(--color-accent-text)" }}
                    >
                      <span
                        className="h-1.5 w-1.5 rounded-full"
                        style={{ backgroundColor: "var(--color-accent-text)" }}
                      />
                      {activeAccountCount}{" "}
                      {activeAccountCount === 1 ? "account" : "accounts"}
                    </p>
                  ) : (
                    <p
                      className="mt-0.5 flex items-center gap-1 text-[11px]"
                      style={{ color: "var(--color-text-muted)" }}
                    >
                      <Clock className="h-3 w-3 shrink-0" />
                      {provider.statusLabel}
                    </p>
                  )}
                </div>
              )}
            </button>
          );
        })}
      </nav>

      {/* Bottom switcher hint */}
      {!isCollapsed && (
        <button
          type="button"
          onClick={onOpenSwitcher}
          className="card-panel mt-3 p-3 text-left"
        >
          <p
            className="text-[12.5px] font-semibold"
            style={{ color: "var(--color-text-primary)" }}
          >
            Quick Switcher
          </p>
          <p
            className="mt-1 flex items-center gap-1.5 text-[11px]"
            style={{ color: "var(--color-text-muted)" }}
          >
            <span>Click logo or</span>
            <kbd className="kbd-chip">Ctrl+1–9</kbd>
          </p>
        </button>
      )}
    </aside>
  );
}
