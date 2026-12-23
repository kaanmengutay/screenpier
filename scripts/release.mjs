// Builds and signs the installer, then collects what a GitHub release needs in `release`.
// Run it with `npm run release`; docs/releasing.md has all the steps.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";

const REPO = "https://github.com/kaanmengutay/screenpier";
const BUILT = "src-tauri/target/release/bundle/nsis";
const OUT = "release";

const { version } = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
const installer = `ScreenPier_${version}_x64-setup.exe`;
const notes = readFileSync(`docs/releases/${version}.md`, "utf8").trim();

// Rust puts the paths of source files into the program, for panic messages. Shorten them, or
// everyone who downloads it can read the name of the user folder it was built in.
const flags = [`${homedir()}=~`, `${process.cwd()}=screenpier`].map((map) => `--remap-path-prefix=${map}`);
const build = spawnSync(
  process.execPath,
  ["node_modules/@tauri-apps/cli/tauri.js", "build", "--config", "src-tauri/tauri.release.json"],
  { stdio: "inherit", env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") } },
);
if (build.status !== 0) process.exit(build.status ?? 1);

const program = readFileSync("src-tauri/target/release/screenpier.exe");
for (const encoding of ["latin1", "utf16le"]) {
  if (program.includes(Buffer.from(homedir(), encoding))) {
    throw new Error("The program still contains the path of your user folder");
  }
}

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
