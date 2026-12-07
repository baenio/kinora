import { defineConfig } from "vite";
import { resolve } from "node:path";

export default defineConfig({
  publicDir: "public",
  build: {
    outDir: "dist",
    emptyOutDir: true,
    rollupOptions: {
      input: {
        main: resolve(__dirname, "index.html"),
        features: resolve(__dirname, "features.html"),
        gallery: resolve(__dirname, "gallery.html"),
        download: resolve(__dirname, "download.html"),
        guide: resolve(__dirname, "guide.html"),
      },
    },
  },
});
