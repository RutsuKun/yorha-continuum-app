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
    clearScreen: false,
    server: {
      port: 5173,
      strictPort: true
    }
  }
});
