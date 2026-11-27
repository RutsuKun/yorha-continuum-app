import { execFile } from "node:child_process";
import path from "node:path";
import { promisify } from "node:util";

export type GameStatus = "opened" | "closed";

export interface GameStatusMonitorOptions {
  onStatusChange: (status: GameStatus) => void;
  intervalMs?: number;
}

const DEFAULT_CHECK_INTERVAL_MS = 5000;
const GAME_PROCESS_NAMES = [
  "nams.exe",
  // "NieRAutomata.exe"
];
const PROCESS_LIST_TIMEOUT_MS = 3000;
const execFileAsync = promisify(execFile);

export class GameStatusMonitor {
  private checkIntervalRef: NodeJS.Timeout | null = null;
  private lastStatus: GameStatus | null = null;
  private startTime: number | null = null;
  // private gameExePath: string | null = null;

  constructor(private readonly options: GameStatusMonitorOptions) { }

  // setGameExePath(gameExePath: string | null, _winePath?: string | null): void {
  //   this.gameExePath = gameExePath;
  // }

  getStartTime(): number | null {
    return this.startTime;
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

  // @ts-ignore
  async isGameOpened(gameExePath?: string | null, _winePath?: string | null): Promise<boolean> {
    try {
      // if (gameExePath !== undefined) {
      //   this.gameExePath = gameExePath;
      // }

      if (process.platform === "win32") {
        const { stdout } = await execFileAsync("tasklist", [], {
          timeout: PROCESS_LIST_TIMEOUT_MS,
          windowsHide: true,
        });
        return this.hasGameProcess(stdout);
      }

      const { stdout } = await execFileAsync("ps", ["-axo", "comm=,args="], {
        timeout: PROCESS_LIST_TIMEOUT_MS,
        windowsHide: true,
      });

      return this.hasGameProcess(stdout);
    } catch {
      return false;
    }
  }

  private hasGameProcess(output: string | Buffer): boolean {
    const lowerStdout = output.toString().toLowerCase();
    return this.getGameProcessNames().some((processName) =>
      lowerStdout.includes(processName.toLowerCase())
    );
  }

  private getGameProcessNames(): string[] {
    // const configuredProcessName = this.gameExePath ? path.basename(this.gameExePath) : null;
    return [
      ...new Set(
        [
          ...GAME_PROCESS_NAMES,
          // configuredProcessName
        ].filter((name): name is string =>
          Boolean(name)
        )
      ),
    ];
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
