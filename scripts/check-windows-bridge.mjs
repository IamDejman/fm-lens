// Checks that the Windows app just built carries the bridge library built beside it. Without the bridge the app works,
// but hides everything the game does itself: transfers, loans, work permits, injuries. `npm run release:windows` runs it.
import { readFileSync } from "node:fs";

const built = (name) => new URL(`../target/release/${encodeURIComponent(name)}`, import.meta.url);

if (!readFileSync(built("FM Lens.exe")).includes(readFileSync(built("fmlens_bridge.dll")))) {
  console.error("FM Lens.exe does not carry fmlens_bridge.dll (see app/src-tauri/build.rs)");
  process.exit(1);
}
console.log("FM Lens.exe carries the bridge");
