import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "electron-vite";
import { resolve } from "path";
import { PluginOption } from "vite";

import packageJson from "./package.json";
import profileDefinitions from "./release-profiles.json";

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

  const defaultChannel = isServe ? "dev" : "stable";
  const platform =
    process.platform === "win32" ? "win" : process.platform === "darwin" ? "mac" : "linux";
  const rawReleaseProfile =
    profileDefinitions.find(
      (p) => p.channel === (process.env.APP_RELEASE_CHANNEL ?? defaultChannel)
    ) ?? profileDefinitions[0];
  const isNexusRelease = rawReleaseProfile?.distribution === "nexus";
  const nexusVersion =
    process.env.NEXUS_APP_VERSION?.trim() || rawReleaseProfile?.nexusMods?.version?.trim();
  const effectiveAppVersion = isNexusRelease && nexusVersion ? nexusVersion : packageJson.version;

  const releaseProfile = rawReleaseProfile
    ? {
        ...rawReleaseProfile,
        updateUrl: rawReleaseProfile.updateUrl.replace("{platform}", platform),
        ...(isNexusRelease && rawReleaseProfile.nexusMods
          ? {
              nexusMods: {
                ...rawReleaseProfile.nexusMods,
                version: effectiveAppVersion,
              },
            }
          : {}),
      }
    : undefined;

  const releaseDefines = {
    __APP_RELEASE_CHANNEL__: JSON.stringify(releaseProfile?.channel),
    __APP_RELEASE_PLATFORM__: JSON.stringify(platform),
    __APP_RELEASE_PROFILE__: JSON.stringify(JSON.stringify(releaseProfile)),
    __APP_VERSION__: JSON.stringify(effectiveAppVersion),
  };

  console.log("CHANNEL: ", releaseProfile?.channel);
  console.log("VERSION: ", effectiveAppVersion);
  console.log("MODE: ", mode);
  console.log("COMMAND: ", command);

  const appName = releaseProfile?.appName ?? "YoRHa: Continuum";

  const htmlAppNamePlugin: PluginOption = {
    name: "html-app-name",
    transformIndexHtml: {
      order: "pre",
      handler(html) {
        return html.replace(/%APP_NAME%/g, appName);
      },
    },
  };

  const rendererPlugins: PluginOption[] = [react(), tailwindcss(), htmlAppNamePlugin];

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
      define: releaseDefines,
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
      define: releaseDefines,
      resolve: {
        alias,
      },
      build: {
        outDir: "dist/preload",
      },
    },
    renderer: {
      define: releaseDefines,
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
