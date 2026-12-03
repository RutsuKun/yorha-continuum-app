import { RankedMode } from "@hooks/use-api";

export const PVP_PAGE_SIZE = 20;

export interface SelectedPvpPlayer {
  id: string;
  name: string;
}

export function formatModeLabel(mode: string | null | undefined): string {
  if (!mode) {
    return "All Modes";
  }

  switch (mode.toLowerCase()) {
    case "duel":
      return "Duel";
    case "battle_royale":
    case "battleroyale":
      return "Battle Royale";
    default:
      return mode;
  }
}

export function formatUnixTimestamp(timestampSeconds: number): string {
  if (!timestampSeconds || timestampSeconds <= 0) {
    return "—";
  }

  return new Intl.DateTimeFormat(undefined, {
    year: "numeric",
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(timestampSeconds * 1000));
}

export function formatDuration(durationSecs: number): string {
  if (!Number.isFinite(durationSecs) || durationSecs < 0) {
    return "—";
  }

  const totalSeconds = Math.floor(durationSecs);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;

  if (hours > 0) {
    return `${hours}h ${minutes}m ${seconds}s`;
  }

  if (minutes > 0) {
    return `${minutes}m ${seconds}s`;
  }

  return `${seconds}s`;
}

export function isRankedMode(value: unknown): value is RankedMode {
  return value === "DUEL" || value === "BATTLE_ROYALE";
}
