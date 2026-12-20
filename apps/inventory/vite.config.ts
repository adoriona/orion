import react from "@vitejs/plugin-react";
import orion from "@adoriona/orion-vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [
    react(),
    orion({
      entry: "src/main.tsx",
      fonts: ["../../packages/fonts/NotoSans-Regular.ttf"],
      host: "../demo/host.schema.json",
    }),
  ],
});
