/** Telling about a new version, and installing it when the user says so. */

import { Channel, invoke } from "@tauri-apps/api/core";
import { confirmClose } from "./components/confirm";
import { fail, toast } from "./components/toast";
import { $ } from "./dom";
import { deviceCount, t } from "./i18n";
import { render } from "./render";
import { openSettings } from "./settings";
import { save, state, watchingCount } from "./state";
import type { Update, UpdateInfo } from "./types";

const DAY = 24 * 60 * 60 * 1000;

const show = (update: Update) => {
  state.update = update;
  render();
};

/** Checks at the start and once a day, unless this is turned off in Settings. */
export function setupUpdates() {
  const checkQuietly = () => {
    // A missing connection is not worth a message that nobody asked for.
    if (state.autoUpdate) check().catch(() => show({ phase: "idle" }));
  };
  checkQuietly();
  window.setInterval(checkQuietly, DAY);
}

async function check() {
  const { phase } = state.update;
  if (phase === "checking" || phase === "downloading") return;
  show({ phase: "checking" });
  const info = await invoke<UpdateInfo | null>("check_update");
  show(info ? { phase: "available", info } : { phase: "current" });
}

export const checkNow = () => check().catch(() => show({ phase: "failed" }));

export function toggleAutoUpdate() {
  state.autoUpdate = !state.autoUpdate;
  save("updates", state.autoUpdate ? "on" : "off");
  render();
}

export async function showUpdate() {
  await openSettings();
  $("#updates").scrollIntoView({ block: "center" });
}

export async function installUpdate() {
  if (state.update.phase !== "available") return;
  const { info } = state.update;
  if (!(await mayInterrupt())) return;
  show({ phase: "downloading", info, percent: 0 });
  const progress = new Channel<number>();
  progress.onmessage = (percent) => show({ phase: "downloading", info, percent });
  try {
    // If this works, the installer closes the app and nothing below runs.
    await invoke("install_update", { progress });
  } catch (error) {
    progress.onmessage = () => {};
    show({ phase: "available", info });
    fail(error);
  }
}

/** Asks first if updating would cut off a connected device. */
async function mayInterrupt() {
  const count = watchingCount();
  if (!count) return true;
  return confirmClose(
    t("Şimdi güncellensin mi?", "Update now?"),
    t(
      `${count} cihaz bağlı. Güncelleme uygulamayı yeniden başlatır ve tüm paylaşımlar durur.`,
      `${deviceCount(count)} connected. Updating restarts the app and stops all sharing.`,
    ),
    t("Güncelle", "Update"),
  );
}

/** Says so on the first start after an update. */
export function announceVersion(version: string) {
  const before = localStorage.getItem("version");
  save("version", version);
  if (before && before !== version) {
    toast(t(`ScreenPier ${version} sürümüne geçildi.`, `ScreenPier is now version ${version}.`));
  }
}
