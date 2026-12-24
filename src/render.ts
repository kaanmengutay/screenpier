/** Draws the window from `state`. */

import { addressBarHtml } from "./components/address-bar";
import { renderApproval, trackRequests } from "./components/approval";
import { renderQrOverlay } from "./components/qr-overlay";
import { slideTabs, tabPlaces } from "./components/tab-slide";
import { renderTabs } from "./components/tab-strip";
import { syncTips } from "./components/tips";
import { renderUpdateChip } from "./components/update-chip";
import { $ } from "./dom";
import { lang } from "./i18n";
import { animate, still } from "./motion";
import { homePage } from "./pages/home";
import { pickerPage } from "./pages/picker";
import { sessionPage } from "./pages/session";
import { settingsPage } from "./pages/settings";
import { currentTab, sessionOf, SETTINGS, state, watching } from "./state";

/** What was drawn last. */
let drawn = "";
let shownView = "";

/**
 * Everything that changes the picture. The frame count is updated on its own, and
 * the QR code never changes.
 */
const snapshot = () => {
  const sessions = state.sessions.map((session) => ({ ...session, frames: 0, qr_svg: "" }));
  return JSON.stringify([lang, { ...state, sessions }]);
};

/** Redraws the window if something visible changed. */
export function render() {
  trackRequests();
  renderApproval();
  const now = snapshot();
  if (now === drawn) return;
  drawn = now;

  const tab = currentTab();
  const session = sessionOf(tab);
  renderTabs();
  renderUpdateChip();
  $("#bar").innerHTML = tab && session?.live ? addressBarHtml(tab, session) : "";
  renderPage();
  renderQrOverlay(session);
  syncTips();
}

/** Makes the next `render` draw even if nothing changed. */
export const invalidate = () => (drawn = "");

/** Opens a tab, or the home page. */
export function go(id: number) {
  state.active = id;
  state.qrOpen = false;
  render();
  $("#page").scrollTop = 0;
}

function pageHtml() {
  if (state.active === SETTINGS && state.settings) return settingsPage(state.settings);
  const tab = currentTab();
  if (!tab) return homePage();
  const session = sessionOf(tab);
  return session ? sessionPage(tab, session) : pickerPage(tab);
}

/** Changes when another view opens, but not when the same view is redrawn. */
function viewKey() {
  const tab = currentTab();
  const session = sessionOf(tab);
  const mode = session ? `${session.live}:${watching(session).length > 0}` : "";
  return `${state.active}:${tab?.guide ?? false}:${mode}`;
}

function renderPage() {
  const page = $("#page");
  const scroll = page.scrollTop;
  const switches = switchStates();
  const places = tabPlaces();
  page.innerHTML = pageHtml();
  page.scrollTop = scroll;
  slideSwitches(switches);

  // Fade in only when switching to another view.
  const view = viewKey();
  if (view === shownView) {
    slideTabs(places);
    return;
  }
  shownView = view;
  animate(page, [
    { opacity: 0, translate: "0 6px" },
    { opacity: 1, translate: "0 0" },
  ]);
}

const allSwitches = () => [...document.querySelectorAll<HTMLElement>("#page .switch")];
const isOn = (element: HTMLElement) => element.getAttribute("aria-checked") === "true";
const switchStates = () =>
  new Map(allSwitches().map((element) => [element.dataset.act, isOn(element)]));

/** The page was just redrawn, so CSS transitions do not start; play the slide by hand. */
function slideSwitches(before: Map<string | undefined, boolean>) {
  if (still.matches) return;
  for (const element of allSwitches()) {
    const was = before.get(element.dataset.act);
    const on = isOn(element);
    if (was === undefined || was === on) continue;
    const style = getComputedStyle(element);
    const colours = [style.getPropertyValue("--hairline"), style.getPropertyValue("--beam")];
    const places = ["0px", "20px"];
    if (!on) {
      colours.reverse();
      places.reverse();
    }
    element.animate(
      places.map((translate) => ({ translate })),
      { pseudoElement: "::after", duration: 320, easing: "cubic-bezier(.5, .1, .3, 1.35)" },
    );
    element.animate({ backgroundColor: colours }, { duration: 220, easing: "ease" });
  }
}
