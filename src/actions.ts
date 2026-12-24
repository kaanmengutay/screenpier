/**
 * What the buttons do. A button says `data-act="name"`; the function with that
 * name below gets the button's other `data-*` values.
 */

import { openUrl } from "@tauri-apps/plugin-opener";
import { openSoundMenu } from "./components/sound-menu";
import { finishTip, forgetTips, nextTip, skipTips, syncTips, tipOpen } from "./components/tips";
import { fail, toast } from "./components/toast";
import { $ } from "./dom";
import { t, type Lang } from "./i18n";
import { go, render } from "./render";
import { closeTab, decide, disconnect, newTab, permit, repick, setSound, share, unblock } from "./sessions";
import {
  chooseLang,
  openSettings,
  setFrameRate,
  setPhoneBar,
  setTheme,
  toggleSecure,
  toggleTray,
} from "./settings";
import { loadSources, refreshList } from "./sources";
import { currentTab, findTab, HOME, sessionOf, SETTINGS, state, watching } from "./state";
import { checkNow, installUpdate, showUpdate, toggleAutoUpdate } from "./updates";
import type { Kind, Panel, PhoneBar, Right, Sound, Theme } from "./types";

// Each address also has to be allowed in src-tauri/capabilities/default.json.
const REPO_URL = "https://github.com/kaanmengutay/screenpier";
const DRIVER_URL = "https://github.com/VirtualDrivers/Virtual-Display-Driver/releases/latest";
const CABLE_URL = "https://vb-audio.com/Cable/";

const deviceRef = (data: DOMStringMap) => ({
  sessionId: Number(data.session),
  deviceId: Number(data.device),
});

function closeQr() {
  state.qrOpen = false;
  render();
}

function showGuide(open: boolean) {
  currentTab()!.guide = open;
  render();
  $("#page").scrollTop = 0;
}

const actions: Record<string, (data: DOMStringMap) => unknown> = {
  // Tabs
  go: ({ id }) => {
    go(Number(id));
    const tab = currentTab();
    if (tab && tab.id !== SETTINGS && tab.session === null) return loadSources();
  },
  new: () => newTab(),
  close: ({ id }) => closeTab(Number(id)),
  pin: ({ id }) => {
    const index = state.tabs.findIndex((tab) => tab.id === Number(id));
    const [tab] = state.tabs.splice(index, 1);
    tab.pinned = !tab.pinned;
    // In both cases it goes right after the pinned ones.
    state.tabs.splice(state.tabs.filter((tab) => tab.pinned).length, 0, tab);
    render();
  },

  // Picking a source
  kind: ({ kind }) => {
    currentTab()!.kind = kind as Kind;
    render();
  },
  refresh: () => refreshList(),
  share: ({ src }) => {
    const source = state.sources.find((source) => source.id === src);
    if (source) return share(currentTab()!, source.id, source.name);
  },
  repick: ({ id }) => repick(findTab(Number(id))!),
  guide: () => showGuide(!currentTab()!.guide),
  guidedone: () => {
    showGuide(false);
    return loadSources();
  },

  // Session
  copy: async () => {
    await navigator.clipboard.writeText(sessionOf(currentTab())!.url);
    toast(t("Adres kopyalandı.", "Address copied."));
  },
  qr: ({ id }) => {
    state.active = Number(id);
    // While waiting for a device the QR code is already large on the page.
    const session = sessionOf(currentTab());
    state.qrOpen = !!session && watching(session).length > 0;
    render();
  },
  unqr: () => closeQr(),
  panel: ({ panel }) => {
    currentTab()!.panel = panel as Panel;
    render();
  },
  allow: (data) => decide(deviceRef(data), true),
  deny: (data) => decide(deviceRef(data), false),
  disconnect: (data) => disconnect(deviceRef(data)),
  unblock: (data) => unblock(deviceRef(data)),
  permit: (data) => permit(deviceRef(data), data.right as Right, data.step!),
  // The same click closes any open menu, so this one opens right after it.
  soundmenu: ({ session }) => setTimeout(() => openSoundMenu(Number(session))),
  sound: ({ session, output }) => setSound(Number(session), output as Sound),

  // Settings
  settings: () => openSettings(),
  lang: ({ lang }) => chooseLang(lang as Lang),
  theme: ({ themeValue }) => setTheme(themeValue as Theme),
  fps: ({ fpsValue }) => setFrameRate(Number(fpsValue)),
  bar: ({ barValue }) => setPhoneBar(barValue as PhoneBar),
  secure: () => toggleSecure(),
  tray: () => toggleTray(),

  // Updates
  showupdate: () => showUpdate(),
  checkupdate: () => checkNow(),
  autoupdate: () => toggleAutoUpdate(),
  installupdate: () => installUpdate(),
  release: ({ version }) => openUrl(`${REPO_URL}/releases/tag/v${version}`),

  // Tips
  tour: () => {
    forgetTips();
    go(HOME);
    syncTips();
  },
  tipnext: () => nextTip(),
  tipdone: () => finishTip(),
  tipskip: () => skipTips(),

  // Links
  repo: () => openUrl(REPO_URL),
  driver: () => openUrl(DRIVER_URL),
  cable: () => openUrl(CABLE_URL),
};

export function setupActions() {
  document.addEventListener("click", async (event) => {
    // A click inside the large QR card must not close the overlay behind it.
    const element = (event.target as Element).closest<HTMLElement>("[data-act], .sheet");
    const action = element?.dataset.act;
    if (!element || !action) return;
    try {
      await actions[action](element.dataset);
    } catch (error) {
      fail(error);
    }
  });

  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    if (tipOpen()) finishTip();
    else if (state.qrOpen) closeQr();
  });
}
