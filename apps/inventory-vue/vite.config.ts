import vue from "@vitejs/plugin-vue";
import orion from "@adoriona/orion-vite";
import { defineConfig } from "vite";

export default defineConfig({
  define: { __VUE_OPTIONS_API__: "false" },
  plugins: [
    vue(),
    orion({
      entry: "src/main.ts",
      fonts: ["../../packages/fonts/NotoSans-Regular.ttf"],
      host: "../demo/host.schema.json",
    }),
  ],
});
