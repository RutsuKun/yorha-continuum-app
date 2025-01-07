import { defineConfig, PluginOption } from "vite";
import react from "@vitejs/plugin-react";
import { sentryVitePlugin } from "@sentry/vite-plugin";

import packageJson from "./package.json";

// https://vitejs.dev/config/

export default defineConfig(async (config) => {
  const mode = config.mode;
  const command = config.command;

  let plugins: PluginOption[] = [
    react(),
  ];

  console.log("MODE: ", mode);
  console.log("COMMAND: ", command);

  if (command === "build" && mode === "production") {
    plugins.push(sentryVitePlugin({
      release: {
        name: `Release ${packageJson.version}`,
        deploy: {
          env: "production",
          name: "Production",
        }
      },
      authToken: process.env.SENTRY_AUTH_TOKEN,
      org: "rutsudev",
      project: "nier-automata-online-app",
    }));
  }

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
