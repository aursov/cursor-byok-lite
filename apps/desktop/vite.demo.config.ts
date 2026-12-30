import { fileURLToPath } from "node:url";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { staticI18nPlugin } from "./plugins/static-i18n-plugin.ts";

const desktopRoot = fileURLToPath(new URL("./", import.meta.url));

export default defineConfig({
  root: desktopRoot,
  base: "/",
  plugins: [staticI18nPlugin(), react()],
  publicDir: false,
  server: {
    port: 4173,
    strictPort: true,
    host: "127.0.0.1",
    open: "/demo/index.html",
  },
});
