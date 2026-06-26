import { app, Menu, type MenuItemConstructorOptions } from "electron";

import type { WindowRegistry } from "./events";
import { checkForUpdates } from "./updater";

function buildDarwinApplicationMenu(windows: WindowRegistry): Menu {
  const template: MenuItemConstructorOptions[] = [
    {
      label: app.name,
      submenu: [
        { role: "about" },
        { type: "separator" },
        {
          label: "Check for updates",
          click: () => checkForUpdates(app, windows, false),
        },
        { type: "separator" },
        { role: "hide" },
        { role: "hideOthers" },
        { role: "unhide" },
        { type: "separator" },
        { role: "quit" },
      ],
    },
    {
      label: "View",
      submenu: [
        { role: "reload" },
        { role: "forceReload" },
        { role: "toggleDevTools" },
        // { type: "separator" },
        // { role: "resetZoom" },
        // { role: "zoomIn" },
        // { role: "zoomOut" },
        // { type: "separator" },
        // { role: "togglefullscreen" }
      ],
    },
    {
      label: "Window",
      submenu: [
        { role: "minimize" },
        // { role: "zoom" },
        // { type: "separator" },
        { role: "front" },
      ],
    },
  ];

  return Menu.buildFromTemplate(template);
}

export function configureApplicationMenu(windows: WindowRegistry): void {
  if (process.platform !== "darwin") {
    return;
  }

  Menu.setApplicationMenu(buildDarwinApplicationMenu(windows));
}
