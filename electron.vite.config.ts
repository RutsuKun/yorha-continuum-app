import { defineConfig } from "electron-vite";
import { resolve } from "path";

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

export default defineConfig(({ command }) => {
    const isServe = command === "serve";

    return {
        main: {
            resolve: {
                alias,
            },
            build: {
                outDir: "dist/main",
                sourcemap: true,
                watch: isServe ? {} : null
            }
        },
        preload: {
            resolve: {
                alias,
            },
            build: {
                outDir: "dist/preload"
            }
        },
        renderer: {
            resolve: {
                alias,
            },
            build: {
                rollupOptions: {
                    input: {
                        splash: resolve(__dirname, "src/renderer/splash.html"),
                        main: resolve(__dirname, "src/renderer/index.html"),
                        auth: resolve(__dirname, "src/renderer/auth.html"),
                    },
                },
                outDir: "dist/renderer",
            }
        }
    };
});
