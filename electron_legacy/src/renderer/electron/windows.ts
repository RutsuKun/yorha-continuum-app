import { LogicalSize } from "./geometry";
import { isElectron } from "./runtime";

type WindowEventCallback = (event: unknown) => void;

export class ElectronWindow {
  label: string;

  constructor(label: string, options?: { url?: string }) {
    this.label = label;
    if (isElectron() && options) {
      void window.electronAPI.createWindow(label, options);
      setTimeout(() => {
        void window.electronAPI.emit("electron:window-created", { label: this.label });
      }, 50);
    }
  }

  private action<T = void>(action: string, ...args: unknown[]) {
    if (!isElectron()) return Promise.resolve(undefined as T);
    return window.electronAPI.windowAction(this.label, action, ...args);
  }

  async show() {
    return this.action("show");
  }
  async hide() {
    return this.action("hide");
  }
  async isVisible() {
    return this.action<boolean>("isVisible");
  }
  async close() {
    return this.action("close");
  }
  async minimize() {
    return this.action("minimize");
  }
  async setFocus() {
    return this.action("focus");
  }
  async setTitle(title: string) {
    return this.action("setTitle", title);
  }
  async setResizable(value: boolean) {
    return this.action("setResizable", value);
  }
  async setSize(size: LogicalSize) {
    return this.action("setSize", size.width, size.height);
  }
  async center() {
    return this.action("center");
  }
  async setProgressBar(_state: unknown) {
    return Promise.resolve();
  }
  async openDevtools() {
    return Promise.resolve();
  }

  once(event: string, callback: WindowEventCallback): void {
    if (!isElectron()) return;
    window.electronAPI.once(event, callback);
  }
}
