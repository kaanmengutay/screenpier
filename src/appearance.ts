/** Theme and language of the window. */

import { invoke } from "@tauri-apps/api/core";
import { fail } from "./components/toast";
import { $ } from "./dom";
import { lang, t } from "./i18n";
import { state } from "./state";

const prefersLight = window.matchMedia("(prefers-color-scheme: light)");

export function applyTheme() {
  const light = state.theme === "light" || (state.theme === "system" && prefersLight.matches);
  document.documentElement.dataset.theme = light ? "light" : "dark";
}

/** Switches the fixed text in index.html and the Rust side to the chosen language. */
export function applyLang() {
  document.documentElement.lang = lang;
  const label = (selector: string, text: string, tooltip = false) => {
    $(selector).setAttribute("aria-label", text);
    if (tooltip) $(selector).title = text;
  };
  label("#tabs", t("Oturumlar", "Sessions"));
  label(".strip .plus", t("Yeni oturum", "New session"), true);
  label(".winbtns [data-act=settings]", t("Ayarlar", "Settings"), true);
  label("#minimize", t("Simge durumuna küçült", "Minimize"));
  label("#maximize", t("Ekranı kapla", "Maximize"));
  label("#quit", t("Kapat", "Close"));
  invoke("set_language", { lang }).catch(fail);
}

export function setupAppearance() {
  applyLang();
  applyTheme();
  prefersLight.addEventListener("change", applyTheme);
}
