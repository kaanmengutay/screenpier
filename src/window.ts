/** Window buttons, hiding to the system tray and quitting. */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { confirmClose, confirmOpen } from "./components/confirm";
import { fitTabs } from "./components/tab-strip";
import { syncTips } from "./components/tips";
import { fail } from "./components/toast";
import { $ } from "./dom";
import { deviceCount, t } from "./i18n";
import { refreshSessions } from "./sessions";
import { state, watching } from "./state";

const hide = () => invoke("hide_window").catch(fail);

export function setupWindow() {
  const appWindow = getCurrentWindow();

  $("#minimize").onclick = () => (state.toTray ? hide() : appWindow.minimize().catch(fail));
  $("#maximize").onclick = () => appWindow.toggleMaximize();
  $("#quit").onclick = () => appWindow.close();

  // The window's close button and Alt+F4 go through here too. With "run in the
  // background" on, the window is only hidden; quit from the system tray menu.
  appWindow.onCloseRequested(async (event) => {
    if (state.toTray) {
      event.preventDefault();
      await hide();
    } else if (!(await mayQuit())) {
      event.preventDefault();
    }
  });

  // "Quit" in the system tray menu.
  listen("quit-requested", async () => {
    // The list may be stale if the window was hidden.
    await refreshSessions().catch(fail);
    if (await mayQuit()) await appWindow.destroy();
  }).catch(fail);

  window.addEventListener("resize", () => {
    fitTabs();
    syncTips();
  });

  // Decorative animations stop while another app is in use.
  const markAway = () => document.documentElement.classList.toggle("away", !document.hasFocus());
  window.addEventListener("focus", markAway);
  window.addEventListener("blur", markAway);
}

/** Asks before closing if a device is connected. */
async function mayQuit() {
  const count = state.sessions
    .filter((session) => session.live)
    .reduce((sum, session) => sum + watching(session).length, 0);
  if (!count) return true;
  // Do not ask twice if the question is already open.
  if (confirmOpen()) return false;
  return confirmClose(
    t("Uygulamayı kapatmak istiyor musun?", "Quit the app?"),
    t(
      `${count} cihaz bağlı. Kapatırsan tüm paylaşımlar durur.`,
      `${deviceCount(count)} connected. Quitting stops all sharing.`,
    ),
    t("Uygulamayı kapat", "Quit"),
  );
}
