/** Starting and ending shares, and deciding about devices. */

import { invoke } from "@tauri-apps/api/core";
import { tooSoonToDecide } from "./components/approval";
import { confirmClose, confirmOpen } from "./components/confirm";
import { shrinkTab } from "./components/tab-strip";
import { fail, toast } from "./components/toast";
import { deviceCount, t } from "./i18n";
import { dropImage, sessionImage } from "./images";
import { go, render } from "./render";
import { loadSources } from "./sources";
import {
  createTab,
  findTab,
  HOME,
  isMonitor,
  sessionOf,
  SETTINGS,
  state,
  watching,
} from "./state";
import type { Right, Session, Sound, Tab } from "./types";

export async function refreshSessions() {
  state.sessions = await invoke<Session[]>("list_sessions");
  // If the UI was reloaded, open tabs for the sessions still running.
  for (const session of state.sessions) {
    if (!state.tabs.some((tab) => tab.session === session.id)) {
      const kind = isMonitor(session.source_id) ? "monitor" : "window";
      state.tabs.push(createTab({ kind, session: session.id }));
    }
  }
  // The frame count changes every second; it does not redraw the page.
  for (const session of state.sessions) {
    for (const element of document.querySelectorAll(`[data-fps="${session.id}"]`)) {
      element.textContent = String(session.frames);
    }
  }
  render();
}

/** Opens a tab where a source can be picked. */
export function newTab() {
  const tab = createTab();
  state.tabs.push(tab);
  go(tab.id);
  loadSources().catch(fail);
}

let starting = false;

export async function share(tab: Tab, sourceId: string, title: string) {
  if (starting) return;
  starting = true;
  try {
    const session = await invoke<Session>("create_session", { sourceId, title });
    state.sessions.push(session);
    tab.session = session.id;
    go(tab.id);
  } finally {
    starting = false;
  }
}

async function stop(sessionId: number) {
  await invoke("stop_session", { id: sessionId });
  state.sessions = state.sessions.filter((session) => session.id !== sessionId);
  dropImage(sessionImage(sessionId));
}

/** Ends the tab's session and shows the source list in its place. */
export async function repick(tab: Tab) {
  const old = tab.session;
  tab.session = null;
  if (old !== null) await stop(old);
  go(tab.id);
  await loadSources();
}

export async function closeTab(id: number) {
  // Do not ask again while a question is already open.
  if (confirmOpen()) return;
  if (!(await mayClose(sessionOf(findTab(id))))) return;

  await shrinkTab(id);
  // Look it up now: the tabs may have changed while waiting.
  const index = state.tabs.findIndex((tab) => tab.id === id);
  if (index < 0) return;
  const [tab] = state.tabs.splice(index, 1);
  if (id === SETTINGS) state.settings = null;
  if (state.active === id) {
    const neighbour = state.tabs[index] ?? state.tabs[index - 1];
    state.active = neighbour?.id ?? HOME;
  }
  state.qrOpen = false;

  const session = sessionOf(tab);
  if (session) await stop(session.id);
  render();
  if (session?.live) offerRestart(tab, session);
}

async function mayClose(session: Session | undefined) {
  const count = session?.live ? watching(session).length : 0;
  if (!session || !count) return true;
  return confirmClose(
    t("Paylaşımı kapatmak istiyor musun?", "Stop sharing?"),
    t(
      `"${session.title}" şu anda ${count} cihaz tarafından izleniyor. Kapatırsan görüntü kesilir.`,
      `"${session.title}" is being watched by ${deviceCount(count)}. Closing it cuts the picture.`,
    ),
    t("Kapat", "Close"),
  );
}

function offerRestart(closed: Tab, session: Session) {
  toast(
    t(`“${session.title}” paylaşımı bitti.`, `Stopped sharing “${session.title}”.`),
    t("Yeni kodla başlat", "Start with a new code"),
    () => {
      const tab = createTab({ kind: closed.kind });
      state.tabs.push(tab);
      go(tab.id);
      share(tab, session.source_id, session.title).catch((error) => {
        fail(error);
        loadSources().catch(fail);
      });
    },
  );
}

/** The device a button belongs to. */
interface DeviceRef {
  sessionId: number;
  deviceId: number;
}

/** Allows or blocks a device. Blocking a connected one disconnects it. */
export async function decide(device: DeviceRef, allow: boolean) {
  if (tooSoonToDecide()) return;
  const name = state.sessions
    .find((session) => session.id === device.sessionId)
    ?.devices.find(({ id }) => id === device.deviceId)?.name;
  await invoke("decide_device", { ...device, allow });
  await refreshSessions();
  if (allow || !name) return;
  toast(t(`${name} engellendi.`, `${name} is blocked.`), t("Geri al", "Undo"), () =>
    unblock(device).catch(fail),
  );
}

export async function disconnect(device: DeviceRef) {
  await invoke("disconnect_device", { ...device });
  await refreshSessions();
  toast(t("Bağlantı kesildi. Yeniden bağlanırsa sana sorulur.", "Disconnected. You are asked again if it reconnects."));
}

/** Shows the question about a right of a device, or gives or takes the right. */
export async function permit(device: DeviceRef, right: Right, step: string) {
  if (step === "allow" && tooSoonToDecide()) return;
  await invoke("permit_device", { ...device, right, step });
  await refreshSessions();
}

/** Chooses where the sound of a session comes out. */
export async function setSound(sessionId: number, output: Sound) {
  await invoke("set_sound", { sessionId, output });
  await refreshSessions();
}

export async function unblock(device: DeviceRef) {
  await invoke("unblock_device", { ...device });
  await refreshSessions();
  toast(t("Engel kaldırıldı. Cihazda “Tekrar dene”ye bas.", "Unblocked. Tap “Try again” on the device."));
}
