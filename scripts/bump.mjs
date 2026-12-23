// Sets the version everywhere: `npm run bump 0.1.1`. docs/versioning.md says which number to pick.
// The notes in docs/releases/next.md become the notes of that version.

import { existsSync, readFileSync, writeFileSync } from "node:fs";

const NEXT = "docs/releases/next.md";
const EMPTY = "<!-- One line per change that users notice. See docs/versioning.md. -->\n";

const stop = (message) => {
  console.error(message);
  process.exit(1);
};

const version = process.argv[2] ?? "";
if (!/^\d+\.\d+\.\d+$/.test(version)) stop("Usage: npm run bump 0.1.1");

const current = JSON.parse(readFileSync("package.json", "utf8")).version;
const [now, next] = [current, version].map((text) => text.split(".").map(Number));
const changed = next.findIndex((part, i) => part !== now[i]);
if (changed < 0 || next[changed] < now[changed]) stop(`${version} is not newer than ${current}.`);

const lines = existsSync(NEXT) ? readFileSync(NEXT, "utf8").split("\n") : [];
// The template's comment is not part of the notes.
const notes = lines.filter((line) => !line.startsWith("<!--")).join("\n").trim();
if (!notes) stop(`Write what changed in ${NEXT} first.`);
const target = `docs/releases/${version}.md`;
if (existsSync(target)) stop(`${target} already exists.`);

// The first match in each file is the app itself, except in the lock files.
const places = [
  ["package.json", /("version": ")[^"]+/],
  ["package-lock.json", /("name": "screenpier",\s+"version": ")[^"]+/g],
  ["src-tauri/tauri.conf.json", /("version": ")[^"]+/],
  ["src-tauri/Cargo.toml", /(\nversion = ")[^"]+/],
  ["src-tauri/Cargo.lock", /(name = "screenpier"\r?\nversion = ")[^"]+/],
];
const edits = places.map(([file, pattern]) => {
  const text = readFileSync(file, "utf8");
  if (text.search(pattern) < 0) stop(`No version found in ${file}.`);
  return [file, text.replace(pattern, `$1${version}`)];
});

for (const [file, text] of edits) writeFileSync(file, text);
writeFileSync(target, `${notes}\n`);
writeFileSync(NEXT, EMPTY);
console.log(`${current} -> ${version}. Check ${target}.`);
