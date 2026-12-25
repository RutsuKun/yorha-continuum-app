import type { DiscordIpcConnection, DiscordUser } from "./discordIpc";
import { startDiscordIpcClient } from "./discordIpc";

export interface DiscordPresenceServiceOptions {
  onUser: (user: DiscordUser | null) => void;
  presenceUpdateMs?: number;
  rebroadcastMs?: number;
}

const DEFAULT_PRESENCE_UPDATE_INTERVAL_MS = 10000;
const DEFAULT_REBROADCAST_INTERVAL_MS = 5000;

export class DiscordPresenceService {
  private connection: DiscordIpcConnection | null = null;
  private presenceIntervalRef: NodeJS.Timeout | null = null;
  private rebroadcastIntervalRef: NodeJS.Timeout | null = null;
  private currentUser: DiscordUser | null | undefined;
  private isActive = false;
  private startTime: number | null = null;

  constructor(private readonly options: DiscordPresenceServiceOptions) {}

  getCurrentUser(): DiscordUser | null | undefined {
    return this.currentUser;
  }

  setGameActivity(isActive: boolean, startTime: number | null): void {
    this.isActive = isActive;
    this.startTime = startTime;
    this.setPresence();
  }

  start(): void {
    if (this.connection) {
      return;
    }

    this.connection = startDiscordIpcClient((user) => this.emitUser(user));
    this.restartPresenceInterval();
    this.restartRebroadcastInterval();
    this.setPresence();
  }

  stop(): void {
    this.connection?.clearActivity();
    this.connection?.stop();
    this.connection = null;

    if (this.presenceIntervalRef) {
      clearInterval(this.presenceIntervalRef);
      this.presenceIntervalRef = null;
    }

    if (this.rebroadcastIntervalRef) {
      clearInterval(this.rebroadcastIntervalRef);
      this.rebroadcastIntervalRef = null;
    }
  }

  private emitUser(user: DiscordUser | null): void {
    this.currentUser = user;
    this.options.onUser(user);
  }

  private setPresence(): void {
    this.connection?.setActivity({
      state: this.isActive ? "Playing the game" : "Browsing mods",
      largeImageKey: "logo-new",
      startTimestamp: this.isActive ? this.startTime : null,
    });
  }

  private restartPresenceInterval(): void {
    if (this.presenceIntervalRef) {
      clearInterval(this.presenceIntervalRef);
    }

    this.presenceIntervalRef = setInterval(() => {
      this.setPresence();
    }, this.options.presenceUpdateMs ?? DEFAULT_PRESENCE_UPDATE_INTERVAL_MS);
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
