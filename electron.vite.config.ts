import { defineConfig } from "electron-vite";
import { resolve } from "path";

export default defineConfig({
    main: {
        build: {
            outDir: "dist/main"
        }
    },
    preload: {
        build: {
            outDir: "dist/preload"
        }
    },
    renderer: {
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
});