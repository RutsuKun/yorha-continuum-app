import { getReleaseProfileByChannel } from "@/release-profiles";
import react from "@vitejs/plugin-react";
import { defineConfig } from "electron-vite";
import { resolve } from "path";
import { PluginOption } from "vite";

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

export default defineConfig(({ command, mode }) => {
  const isServe = command === "serve";
  // The profile module is plain Node ESM so it can also be used by release scripts.
  // eslint-disable-next-line @typescript-eslint/no-unsafe-call
  const releaseProfile = getReleaseProfileByChannel(process.env.APP_RELEASE_CHANNEL ?? "stable");

  console.log("CHANNEL: ", releaseProfile?.channel);
  console.log("MODE: ", mode);
  console.log("COMMAND: ", command);

  const rendererPlugins: PluginOption[] = [react()];

  // if (command === "build" && mode === "production") {
  //     rendererPlugins.push(sentryVitePlugin({
  //         release: {
  //             name: `Release ${packageJson.version}`,
  //             deploy: {
  //                 env: "production",
  //                 name: "Production",
  //             }
  //         },
  //         authToken: process.env.SENTRY_AUTH_TOKEN,
  //         org: "rutsudev",
  //         project: "nier-automata-online-app",
  //     }));
  // }

  return {
    main: {
      define: {
        "process.env.APP_RELEASE_CHANNEL": releaseProfile?.channel,
        "process.env.APP_RELEASE_PLATFORM": releaseProfile?.platform,
        "process.env.APP_RELEASE_PROFILE": JSON.stringify(JSON.stringify(releaseProfile)),
      },
      resolve: {
        alias,
      },
      build: {
        outDir: "dist/main",
        sourcemap: true,
        watch: isServe ? {} : null,
      },
    },
    preload: {
      define: {
        "process.env.APP_RELEASE_CHANNEL": releaseProfile?.channel,
        "process.env.APP_RELEASE_PLATFORM": releaseProfile?.platform,
        "process.env.APP_RELEASE_PROFILE": JSON.stringify(JSON.stringify(releaseProfile)),
      },
      resolve: {
        alias,
      },
      build: {
        outDir: "dist/preload",
      },
    },
    renderer: {
      define: {
        "process.env.APP_RELEASE_CHANNEL": releaseProfile?.channel,
        "process.env.APP_RELEASE_PLATFORM": releaseProfile?.platform,
        "process.env.APP_RELEASE_PROFILE": JSON.stringify(JSON.stringify(releaseProfile)),
      },
      resolve: {
        alias,
      },
      plugins: rendererPlugins,
      optimizeDeps: {
        esbuildOptions: {
          logOverride: { "this-is-undefined-in-esm": "silent" },
        },
      },
      build: {
        sourcemap: true,
        rollupOptions: {
          input: {
            splash: resolve(__dirname, "src/renderer/splash.html"),
            main: resolve(__dirname, "src/renderer/index.html"),
            auth: resolve(__dirname, "src/renderer/auth.html"),
          },
          onwarn(warning, warn) {
            if (warning.code === "MODULE_LEVEL_DIRECTIVE") {
              return;
            }

            if (
              warning.message.includes('"use client"') ||
              warning.message.includes("Module level directives")
            ) {
              return;
            }

            warn(warning);
          },
        },
        outDir: "dist/renderer",
      },
    },
  };
});
