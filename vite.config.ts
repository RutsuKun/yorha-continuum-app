import { defineConfig, PluginOption } from "vite";
import react from "@vitejs/plugin-react";
import { sentryVitePlugin } from "@sentry/vite-plugin";
import path from "node:path";
import { fileURLToPath } from "node:url";

import packageJson from "./package.json";

// https://vitejs.dev/config/

export default defineConfig(async (config) => {
  const rootDir = path.dirname(fileURLToPath(import.meta.url));
  const mode = config.mode;
  const command = config.command;

  let plugins: PluginOption[] = [
    react(),
  ];

  console.log("MODE: ", mode);
  console.log("COMMAND: ", command);

  // if (command === "build" && mode === "production") {
  //   plugins.push(sentryVitePlugin({
  //     release: {
  //       name: `Release ${packageJson.version}`,
  //       deploy: {
  //         env: "production",
  //         name: "Production",
  //       }
  //     },
  //     authToken: process.env.SENTRY_AUTH_TOKEN,
  //     org: "rutsudev",
  //     project: "nier-automata-online-app",
  //   }));
  // }

  if (command === "build" && mode === "beta") {
    plugins.push(sentryVitePlugin({
      release: {
        name: `Release ${packageJson.version} - Beta`,
        deploy: {
          env: "beta",
          name: "Beta",
        }
      },
      authToken: process.env.SENTRY_AUTH_TOKEN,
      org: "rutsudev",
      project: "nier-automata-online-app",
    }));
  }

  return {
    build: {
      sourcemap: true
    },
    plugins,
    resolve: {
      alias: [
        { find: /^@tauri-apps\/api\/core$/, replacement: path.resolve(rootDir, "src/tauri-compat/core.ts") },
        { find: /^@tauri-apps\/api\/event$/, replacement: path.resolve(rootDir, "src/tauri-compat/event.ts") },
        { find: /^@tauri-apps\/api\/path$/, replacement: path.resolve(rootDir, "src/tauri-compat/path.ts") },
        { find: /^@tauri-apps\/api\/dpi$/, replacement: path.resolve(rootDir, "src/tauri-compat/dpi.ts") },
        { find: /^@tauri-apps\/api\/window$/, replacement: path.resolve(rootDir, "src/tauri-compat/window.ts") },
        { find: /^@tauri-apps\/api\/webviewWindow$/, replacement: path.resolve(rootDir, "src/tauri-compat/webviewWindow.ts") },
        { find: /^@tauri-apps\/api$/, replacement: path.resolve(rootDir, "src/tauri-compat/api.ts") },
        { find: /^@tauri-apps\/plugin-dialog$/, replacement: path.resolve(rootDir, "src/tauri-compat/plugin-dialog.ts") },
        { find: /^@tauri-apps\/plugin-updater$/, replacement: path.resolve(rootDir, "src/tauri-compat/plugin-updater.ts") },
        { find: /^@tauri-apps\/plugin-shell$/, replacement: path.resolve(rootDir, "src/tauri-compat/plugin-shell.ts") },
        { find: /^@tauri-apps\/plugin-process$/, replacement: path.resolve(rootDir, "src/tauri-compat/plugin-process.ts") },
        { find: /^@tauri-apps\/plugin-http$/, replacement: path.resolve(rootDir, "src/tauri-compat/plugin-http.ts") },
        { find: /^@tauri-apps\/plugin-os$/, replacement: path.resolve(rootDir, "src/tauri-compat/plugin-os.ts") },
        { find: /^@tauri-apps\/plugin-fs$/, replacement: path.resolve(rootDir, "src/tauri-compat/plugin-fs.ts") }
      ]
    },

    // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
    //
    // 1. prevent vite from obscuring rust errors
    clearScreen: false,
    // 2. tauri expects a fixed port, fail if that port is not available
    server: {
      port: 1420,
      strictPort: true,
      watch: {
        // 3. tell vite to ignore watching `src-tauri`
        ignored: ["**/src-tauri/**"],
      },
    },
  }
});
