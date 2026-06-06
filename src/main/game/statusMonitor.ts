import { execFile } from "node:child_process";
import { promisify } from "node:util";

export type GameStatus = "opened" | "closed";

export interface GameStatusMonitorOptions {
  onStatusChange: (status: GameStatus) => void;
  intervalMs?: number;
}

const DEFAULT_CHECK_INTERVAL_MS = 5000;
const GAME_PROCESS_NAME = "nams.exe";
const execFileAsync = promisify(execFile);

export class GameStatusMonitor {
  private checkIntervalRef: NodeJS.Timeout | null = null;
  private lastStatus: GameStatus | null = null;
  private startTime: number | null = null;

  constructor(private readonly options: GameStatusMonitorOptions) {}

  start(): void {
    if (this.checkIntervalRef) {
      clearInterval(this.checkIntervalRef);
    }

    this.checkIntervalRef = setInterval(() => {
      void this.check();
    }, this.options.intervalMs ?? DEFAULT_CHECK_INTERVAL_MS);
  }

  stop(): void {
    if (this.checkIntervalRef) {
      clearInterval(this.checkIntervalRef);
      this.checkIntervalRef = null;
    }
  }

  async isGameOpened(): Promise<boolean> {
    if (process.platform !== "win32") {
      return false;
    }

    try {
      const { stdout } = await execFileAsync("tasklist", ["/FI", `IMAGENAME eq ${GAME_PROCESS_NAME}`]);
      return stdout.toLowerCase().includes(GAME_PROCESS_NAME);
    } catch {
      return false;
    }
  }

  private async check(): Promise<void> {
    const running = await this.isGameOpened();
    const status: GameStatus = running ? "opened" : "closed";

    if (running && this.startTime === null) {
      this.startTime = Math.floor(Date.now() / 1000);
    }

    if (!running) {
      this.startTime = null;
    }

    if (this.lastStatus !== status) {
      this.lastStatus = status;
      this.options.onStatusChange(status);
    }
  }
}
