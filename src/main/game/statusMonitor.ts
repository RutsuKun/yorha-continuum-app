import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { createWineTaskListCommand } from "../runGame";

export type GameStatus = "opened" | "closed";

export interface GameStatusMonitorOptions {
  onStatusChange: (status: GameStatus) => void;
  intervalMs?: number;
}

const DEFAULT_CHECK_INTERVAL_MS = 5000;
const GAME_PROCESS_NAMES = ["nams.exe", "NieRAutomata.exe"];
const WINE_RUNTIME_PROCESS_PATTERNS = [
  /(?:^|[/\s])wine(?:64)?(?:-preloader)?(?:\s|$)/,
  /(?:^|[/\s])wineserver(?:\s|$)/,
  /(?:^|[/\s])winedevice(?:\.exe)?(?:\s|$)/,
  /(?:^|[/\s])wineboot(?:\.exe)?(?:\s|$)/
];
const PROCESS_LIST_TIMEOUT_MS = 3000;
const execFileAsync = promisify(execFile);

export class GameStatusMonitor {
  private checkIntervalRef: NodeJS.Timeout | null = null;
  private lastStatus: GameStatus | null = null;
  private startTime: number | null = null;
  private gameExePath: string | null = null;
  private winePath: string | null = null;

  constructor(private readonly options: GameStatusMonitorOptions) {}

  setGameExePath(gameExePath: string | null, winePath?: string | null): void {
    this.gameExePath = gameExePath;
    if (winePath !== undefined) {
      this.winePath = winePath;
    }
  }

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

  async isGameOpened(gameExePath?: string | null, winePath?: string | null): Promise<boolean> {
    try {
      if (gameExePath !== undefined) {
        this.gameExePath = gameExePath;
      }
      if (winePath !== undefined) {
        this.winePath = winePath;
      }

      if (process.platform === "win32") {
        const { stdout } = await execFileAsync("tasklist", [], {
          timeout: PROCESS_LIST_TIMEOUT_MS,
          windowsHide: true
        });
        return this.hasGameProcess(stdout);
      }

      const wineTaskListCommand = createWineTaskListCommand(this.gameExePath, this.winePath);
      if (!wineTaskListCommand) {
        return false;
      }

      const isWineRuntimeRunning = await this.isWineRuntimeRunning()
      console.log("[GameStatusMonitor] isWineRuntimeRunning: ", isWineRuntimeRunning);

      if (!isWineRuntimeRunning) {
        return false;
      }

      const { stdout } = await execFileAsync(wineTaskListCommand.command, wineTaskListCommand.args, {
        cwd: wineTaskListCommand.cwd,
        env: wineTaskListCommand.env,
        timeout: PROCESS_LIST_TIMEOUT_MS,
        windowsHide: true
      });

      console.log("yesss?");

      return this.hasGameProcess(stdout);
    } catch {
      return false;
    }
  }

  private async isWineRuntimeRunning(): Promise<boolean> {
    try {
      const { stdout } = await execFileAsync("ps", ["-axo", "comm=,args="], {
        timeout: PROCESS_LIST_TIMEOUT_MS,
        windowsHide: true
      });
      return this.hasWineRuntimeProcess(stdout);
    } catch {
      return false;
    }
  }

  private hasGameProcess(output: string | Buffer): boolean {
    const lowerStdout = output.toString().toLowerCase();
    return GAME_PROCESS_NAMES.some((processName) => lowerStdout.includes(processName.toLowerCase()));
  }

  private hasWineRuntimeProcess(output: string | Buffer): boolean {
    return output
      .toString()
      .toLowerCase()
      .split(/\r?\n/)
      .some((line) => WINE_RUNTIME_PROCESS_PATTERNS.some((pattern) => pattern.test(line)));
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
