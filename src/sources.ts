/** Screens and windows that can be shared. */

import { invoke } from "@tauri-apps/api/core";
import { spinLeft, startSpin } from "./components/refresh-button";
import { wait } from "./dom";
import { loadImage } from "./images";
import { render } from "./render";
import { state } from "./state";
import type { Source } from "./types";

let run = 0;

/** `listed` is called as soon as the list arrives, without waiting for thumbnails. */
export async function loadSources(listed?: () => void) {
  const mine = ++run;
  state.sources = await invoke<Source[]>("list_sources");
  render();
  listed?.();
  // Thumbnails are fetched one by one; a new list request abandons this pass.
  for (const source of state.sources) {
    if (mine !== run) return;
    if (source.minimized) continue;
    await loadImage(source.id, "source_thumbnail", { sourceId: source.id }).catch(() => {});
  }
}

/** The "Refresh list" button: loads the list again and shows that it did. */
export async function refreshList() {
  if (state.refreshing !== "idle") return;
  state.refreshing = "busy";
  startSpin();
  render();
  try {
    await new Promise<void>((resolve, reject) => {
      loadSources(resolve).catch(reject);
    });
    // Spin once even if the list arrives at once, or it looks like nothing happened.
    await wait(spinLeft());
    state.refreshing = "done";
    render();
    await wait(1500);
  } finally {
    state.refreshing = "idle";
    render();
  }
}
