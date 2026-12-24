/** Thumbnails and live previews, fetched from Rust as JPEG. */

import { invoke } from "@tauri-apps/api/core";
import { esc, icon } from "./dom";
import { t } from "./i18n";

/** Latest picture (object URL) by key: a source id, or `sessionImage(id)`. */
const images = new Map<string, string>();

export const sessionImage = (sessionId: number) => `session:${sessionId}`;
export const hasImage = (key: string) => images.has(key);

/** `<img>` that `loadImage` keeps up to date. */
export function picture(key: string) {
  const src = images.get(key);
  return `<img class="shot" alt="" data-image="${esc(key)}" ${src ? `src="${src}"` : ""}>`;
}

/** The live preview of a session, with a note until its first picture arrives. */
export const livePicture = (sessionId: number) => `
  ${picture(sessionImage(sessionId))}
  <span class="coming">${icon("monitor")}<span>${t("Görüntü bekleniyor…", "Waiting for the picture…")}</span></span>`;

/** Runs a command that returns a JPEG. An empty answer keeps the old picture. */
export async function loadImage(key: string, command: string, args: Record<string, unknown>) {
  const data = await invoke<ArrayBuffer>(command, args);
  if (!data.byteLength) return;
  const previous = images.get(key);
  const url = URL.createObjectURL(new Blob([data], { type: "image/jpeg" }));
  images.set(key, url);
  for (const image of document.querySelectorAll<HTMLImageElement>("img")) {
    if (image.dataset.image === key) image.src = url;
  }
  if (previous) URL.revokeObjectURL(previous);
}

export function dropImage(key: string) {
  URL.revokeObjectURL(images.get(key) ?? "");
  images.delete(key);
}
