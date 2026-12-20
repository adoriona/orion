import orion from "@adoriona/orion-vite";
import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

export default defineConfig({
  plugins: [
    solid({ solid: { generate: "universal", moduleName: "@adoriona/orion-solid" } }),
    orion({
      entry: "src/main.tsx",
      fonts: ["../../packages/fonts/NotoSans-Regular.ttf"],
    }),
  ],
});
