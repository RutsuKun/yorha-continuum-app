import { defineConfig, PluginOption } from "vite";
import react from "@vitejs/plugin-react";
import { sentryVitePlugin } from "@sentry/vite-plugin";
import { resolve } from "path";

import packageJson from "./package.json";

// https://vitejs.dev/config/

const alias = {
  "@": resolve(__dirname, "src"),
  "@main": resolve(__dirname, "src/main"),
  "@preload": resolve(__dirname, "src/preload"),
  "@renderer": resolve(__dirname, "src/renderer"),
  "@assets": resolve(__dirname, "src/renderer/assets"),
  "@components": resolve(__dirname, "src/renderer/components"),
  "@config": resolve(__dirname, "src/renderer/config.ts"),
  "@electron": resolve(__dirname, "src/renderer/electron"),
  "@hooks": resolve(__dirname, "src/renderer/hooks"),
  "@screens": resolve(__dirname, "src/renderer/screens"),
  "@services": resolve(__dirname, "src/renderer/services"),
  "@shared": resolve(__dirname, "src/types"),
  "@styles": resolve(__dirname, "src/renderer/styles"),
  "@utils": resolve(__dirname, "src/renderer/utils"),
};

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
    resolve: {
      alias,
    },
    clearScreen: false,
    server: {
      port: 5173,
      strictPort: true
    }
  }
});
