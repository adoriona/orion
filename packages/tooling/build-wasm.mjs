// Builds the preview core (orion-wasm) and its JS glue into packages/orion-preview/wasm.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, stdio: "inherit" });

run("cargo", ["build", "-p", "orion-wasm", "--target", "wasm32-unknown-unknown", "--release"]);
run("wasm-bindgen", [
  "--target",
  "web",
  "--out-dir",
  "packages/orion-preview/wasm",
  "target/wasm32-unknown-unknown/release/orion_wasm.wasm",
]);
