import { execFile } from "node:child_process";
import { promisify } from "node:util";

export type GameStatus = "opened" | "closed";

export interface GameStatusMonitorOptions {
  onStatusChange: (status: GameStatus) => void;
  intervalMs?: number;
}

const DEFAULT_CHECK_INTERVAL_MS = 5000;
const GAME_PROCESS_NAMES = ["nams.exe", "NieRAutomata.exe"];
const execFileAsync = promisify(execFile);

export class GameStatusMonitor {
  private checkIntervalRef: NodeJS.Timeout | null = null;
  private lastStatus: GameStatus | null = null;
  private startTime: number | null = null;

  constructor(private readonly options: GameStatusMonitorOptions) {}

  start(): void {
    console.log("[GameStatusMonitor] start");
    if (this.checkIntervalRef) {
      clearInterval(this.checkIntervalRef);
    }

    this.checkIntervalRef = setInterval(() => {
      void this.check();
    }, this.options.intervalMs ?? DEFAULT_CHECK_INTERVAL_MS);
  }

  stop(): void {
    console.log("[GameStatusMonitor] stop");
    if (this.checkIntervalRef) {
      clearInterval(this.checkIntervalRef);
      this.checkIntervalRef = null;
    }
  }

  async isGameOpened(): Promise<boolean> {
    try {
      if (process.platform !== "win32") {
        const { stdout } = await execFileAsync("ps", ["-axo", "comm=,args="]);
        const lowerStdout = stdout.toLowerCase();
        return GAME_PROCESS_NAMES.some((processName) => lowerStdout.includes(processName.toLowerCase()));
      }

      const { stdout } = await execFileAsync("tasklist");
      const lowerStdout = stdout.toLowerCase();
      return GAME_PROCESS_NAMES.some((processName) => lowerStdout.includes(processName.toLowerCase()));
    } catch {
      return false;
    }
  }

  private async check(): Promise<void> {
    const running = await this.isGameOpened();
    const status: GameStatus = running ? "opened" : "closed";

    console.log("[GameStatusMonitor] check ", running, status);

    if (running && this.startTime === null) {
      this.startTime = Math.floor(Date.now() / 1000);
    }

    if (!running) {
      this.startTime = null;
    }

    if (this.lastStatus !== status) {
      this.lastStatus = status;
      console.log("[GameStatusMonitor] onStatusChange ", status);
      this.options.onStatusChange(status);
    }
  }
}
