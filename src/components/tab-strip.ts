import { $, esc, icon, wait } from "../dom";
import { t } from "../i18n";
import { animate, DURATION, EASE, still } from "../motion";
import { HOME, pending, sessionOf, SETTINGS, state } from "../state";
import type { Tab } from "../types";
import { badge } from "./badge";
import { status, type Status } from "./status";

/** Length of the "Approval needed" blink in the stylesheet. */
const BLINK_MS = 4000;

const homeHtml = () => {
  const name = t("Ana sayfa", "Home");
  return `
    <div class="tab home ${state.active === HOME ? "on" : ""}">
      <button class="pick" data-act="go" data-id="${HOME}" aria-label="${name}" title="${name}">
        <svg width="20" height="20" aria-hidden="true"><use href="#logo"/></svg>
      </button>
    </div>`;
};

interface TabContent {
  tooltip: string;
  content: string;
  closeLabel: string;
}

const tabHtml = (tab: Tab, { tooltip, content, closeLabel }: TabContent) => `
  <div class="tab ${tab.id === state.active ? "on" : ""} ${tab.pinned ? "pinned" : ""}" title="${tooltip}" data-tab="${tab.id}">
    <button class="pick" data-act="go" data-id="${tab.id}">${content}</button>
    <button class="x" data-act="close" data-id="${tab.id}" aria-label="${closeLabel}">${icon("close")}</button>
  </div>`;

const label = (text: string) => `<span class="cut label" style="flex:1">${text}</span>`;

/** Two texts that take turns. The delay keeps their place when the strip is redrawn. */
const blinkingLabel = (first: string, second: string) => `
  <span class="label blink" style="flex:1;--delay:-${Date.now() % BLINK_MS}ms">
    <span class="cut">${first}</span>
    <span class="cut">${second}</span>
  </span>`;

function settingsTab(tab: Tab) {
  const name = t("Ayarlar", "Settings");
  return tabHtml(tab, {
    tooltip: name,
    content: icon("gear") + label(name),
    closeLabel: t("Ayarlar sekmesini kapat", "Close the settings tab"),
  });
}

function sessionTab(tab: Tab) {
  const session = sessionOf(tab);
  const name = esc(session?.title ?? t("Yeni oturum", "New session"));
  const asking = !!session && pending(session).length > 0;
  const approval = t("İzin isteniyor", "Approval needed");
  const shown: Status | undefined = asking
    ? { dot: "ask", text: approval }
    : session && status(session);
  const dot = shown
    ? `<span class="dot ${shown.dot}" role="img" aria-label="${shown.text}"></span>`
    : "";
  return tabHtml(tab, {
    tooltip: shown ? `${name} · ${shown.text}` : name,
    content:
      (session ? badge(session.title, session.source_id) : icon("monitor")) +
      (asking ? blinkingLabel(approval, name) : label(name)) +
      dot,
    closeLabel: t(`${name} sekmesini kapat`, `Close the ${name} tab`),
  });
}

const stripHtml = () =>
  homeHtml() +
  state.tabs.map((tab) => (tab.id === SETTINGS ? settingsTab(tab) : sessionTab(tab))).join("");

let drawn = "";
let knownTabs = new Set<string>();
/** The strip is not redrawn while a tab is being dragged. */
let frozen = false;

export const freezeTabs = (on: boolean) => (frozen = on);

export function renderTabs() {
  // Leave the tabs alone if unchanged, or a running animation is cut off.
  const html = stripHtml();
  if (html === drawn || frozen) return;
  drawn = html;
  $("#tabs").innerHTML = html;
  fitTabs();
  growNewTabs();
}

/** Hides the text of inactive tabs when they get too narrow, and shows the open one. */
export function fitTabs() {
  const strip = $("#tabs");
  const other = strip.querySelector<HTMLElement>(".tab:not(.on):not(.home):not(.pinned)");
  strip.classList.remove("tight");
  if (other && other.offsetWidth < 104) strip.classList.add("tight");
  strip.querySelector(".on")?.scrollIntoView({ inline: "nearest", block: "nearest" });
}

const growing = (width: number): Keyframe[] => [
  { maxWidth: "0px", minWidth: "0px", opacity: 0 },
  { maxWidth: `${width}px`, minWidth: "0px", opacity: 1 },
];

function growNewTabs() {
  const elements = [...document.querySelectorAll<HTMLElement>("#tabs [data-tab]")];
  for (const element of elements) {
    if (!knownTabs.has(element.dataset.tab!)) animate(element, growing(element.offsetWidth));
  }
  knownTabs = new Set(elements.map((element) => element.dataset.tab!));
}

/** A tab shrinks before it is removed. */
export async function shrinkTab(id: number) {
  const element = document.querySelector<HTMLElement>(`[data-tab="${id}"]`);
  if (!element || still.matches) return;
  element.animate(growing(element.offsetWidth).reverse(), {
    duration: DURATION,
    easing: EASE,
    fill: "forwards",
  });
  // Not the animation's own promise: that never settles if a redraw removes the element.
  await wait(DURATION);
}
