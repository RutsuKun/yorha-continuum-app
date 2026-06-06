import type { DiscordUser } from "./discordIpc";
import { startDiscordIpcListener } from "./discordIpc";

export interface DiscordPresenceServiceOptions {
  onUser: (user: DiscordUser | null) => void;
  rebroadcastMs?: number;
}

const DEFAULT_REBROADCAST_INTERVAL_MS = 5000;

export class DiscordPresenceService {
  private stopListener: (() => void) | null = null;
  private rebroadcastIntervalRef: NodeJS.Timeout | null = null;
  private currentUser: DiscordUser | null | undefined;

  constructor(private readonly options: DiscordPresenceServiceOptions) {}

  getCurrentUser(): DiscordUser | null | undefined {
    return this.currentUser;
  }

  start(): void {
    if (this.stopListener) {
      return;
    }

    this.stopListener = startDiscordIpcListener((user) => this.emitUser(user));
    this.restartRebroadcastInterval();
  }

  stop(): void {
    this.stopListener?.();
    this.stopListener = null;

    if (this.rebroadcastIntervalRef) {
      clearInterval(this.rebroadcastIntervalRef);
      this.rebroadcastIntervalRef = null;
    }
  }

  private emitUser(user: DiscordUser | null): void {
    this.currentUser = user;
    this.options.onUser(user);
  }

  private restartRebroadcastInterval(): void {
    if (this.rebroadcastIntervalRef) {
      clearInterval(this.rebroadcastIntervalRef);
    }

    this.rebroadcastIntervalRef = setInterval(() => {
      if (this.currentUser !== undefined) {
        this.options.onUser(this.currentUser);
      }
    }, this.options.rebroadcastMs ?? DEFAULT_REBROADCAST_INTERVAL_MS);
  }
}
