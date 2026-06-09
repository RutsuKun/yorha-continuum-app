export interface RuntimeCommand {
  command: string;
  args: string[];
  cwd: string;
  env?: NodeJS.ProcessEnv;
  label: string;
}

export interface LaunchCommand extends RuntimeCommand {}

export interface CrossOverBottle {
  name: string;
  path: string;
  gamePath?: string;
}

export interface WineRuntimeInfo {
  path: string | null;
  label: string | null;
  source: string | null;
}
