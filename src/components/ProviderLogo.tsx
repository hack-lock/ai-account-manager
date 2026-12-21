import { Bot, Cpu, Layers } from "lucide-react";
import type { ProviderId } from "../lib/types";

interface ProviderLogoProps {
  providerId: ProviderId;
  size?: "sm" | "md" | "lg";
  selected?: boolean;
}

const SIZE_CLASSES: Record<"sm" | "md" | "lg", { box: string; img: string; icon: string }> = {
  sm: { box: "h-7 w-7 rounded-[var(--radius-sm)] p-1", img: "h-4.5 w-4.5", icon: "h-3.5 w-3.5" },
  md: { box: "h-8 w-8 rounded-[var(--radius-md)] p-1", img: "h-5 w-5", icon: "h-4 w-4" },
  lg: { box: "h-10 w-10 rounded-[var(--radius-md)] p-1.5", img: "h-6 w-6", icon: "h-5 w-5" },
};

export function ProviderLogo({
  providerId,
  size = "md",
  selected = false,
}: ProviderLogoProps) {
  const s = SIZE_CLASSES[size];
  const selectedRing = selected
    ? {
        borderColor: "var(--color-primary)",
        boxShadow: "0 0 0 2px rgba(37, 99, 235, 0.25)",
      }
    : undefined;

  if (providerId === "muse") {
    return (
      <span
        className={`muse-logo-badge flex shrink-0 items-center justify-center ${s.box}`}
        style={selectedRing}
      >
        <img
          src="/brand/muse-logo.png"
          alt="Muse"
          className={`${s.img} object-contain`}
          draggable={false}
        />
      </span>
    );
  }

  return (
    <span
      className={`flex shrink-0 items-center justify-center border ${s.box}`}
      style={{
        backgroundColor: "var(--color-surface-elevated)",
        borderColor: selected
          ? "var(--color-primary)"
          : "var(--color-border-strong)",
        color: "var(--color-text-secondary)",
        ...selectedRing,
      }}
    >
      {providerId === "claude" ? (
        <Bot className={s.icon} />
      ) : providerId === "antigravity" ? (
        <Cpu className={s.icon} />
      ) : (
        <Layers className={s.icon} />
      )}
    </span>
  );
}
