// Collects what a GitHub release needs in the `release` folder, after `tauri build`.
// Run it with `npm run release`; docs/releasing.md has all the steps.

import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";

const REPO = "https://github.com/kaanmengutay/screenpier";
const BUILT = "src-tauri/target/release/bundle/nsis";
const OUT = "release";

const { version } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const installer = `ScreenPier_${version}_x64-setup.exe`;
const notes = readFileSync(`docs/releases/${version}.md`, "utf8").trim();

rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT);
copyFileSync(`${BUILT}/${installer}`, `${OUT}/${installer}`);

// Installed copies read this file to learn about the new version.
const latest = {
  version,
  notes,
  pub_date: new Date().toISOString(),
  platforms: {
    "windows-x86_64": {
      signature: readFileSync(`${BUILT}/${installer}.sig`, "utf8"),
      url: `${REPO}/releases/download/v${version}/${installer}`,
    },
  },
};
writeFileSync(`${OUT}/latest.json`, JSON.stringify(latest, null, 2));

const hash = createHash("sha256").update(readFileSync(`${OUT}/${installer}`)).digest("hex");
writeFileSync(`${OUT}/SHA256SUMS.txt`, `${hash}  ${installer}\n`);
console.log(`Ready in ${OUT}/ for the tag v${version}\nSHA-256 ${hash}`);
