/** Changing the choices on the settings page. */

import { invoke } from "@tauri-apps/api/core";
import { applyLang, applyTheme } from "./appearance";
import { renderTip } from "./components/tips";
import { setLang, type Lang } from "./i18n";
import { go, render } from "./render";
import { loadSources } from "./sources";
import { createTab, findTab, save, SETTINGS, state } from "./state";
import type { PhoneBar, Settings, Theme } from "./types";

const load = async () => {
  state.settings = await invoke<Settings>("get_settings");
};

export async function openSettings() {
  await load();
  if (!findTab(SETTINGS)) state.tabs.push(createTab({ id: SETTINGS }));
  go(SETTINGS);
}

export function setTheme(theme: Theme) {
  state.theme = theme;
  save("theme", theme);
  applyTheme();
  render();
}

export function chooseLang(lang: Lang) {
  setLang(lang);
  applyLang();
  // Redraw an open tip in the new language.
  renderTip();
  render();
  // Monitor names are produced on the Rust side.
  return loadSources();
}

export async function setPhoneBar(style: PhoneBar) {
  state.phoneBar = style;
  save("phoneBar", style);
  await invoke("set_phone_bar", { style });
  render();
}

export async function setFrameRate(fps: number) {
  state.fps = fps;
  save("fps", fps);
  await invoke("set_frame_rate", { fps });
  render();
}

export function toggleTray() {
  state.toTray = !state.toTray;
  save("tray", state.toTray ? "on" : "off");
  render();
}

export async function toggleSecure() {
  await invoke("set_secure", { secure: !state.settings!.secure });
  await load();
  render();
}

/** Rust does not remember these; tell it at every start. */
export const sendSavedChoices = () =>
  Promise.all([
    invoke("set_frame_rate", { fps: state.fps }),
    invoke("set_phone_bar", { style: state.phoneBar }),
  ]);
