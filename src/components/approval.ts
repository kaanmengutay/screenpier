/**
 * Approval requests. A request opens on its own tab. Elsewhere, the tab title and
 * the bar at the bottom point to it; the app switches tabs on its own only when
 * nobody is looking at it.
 */

import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { $, esc } from "../dom";
import { lang, t } from "../i18n";
import { currentTab, pending, sessionOf, state } from "../state";
import type { Device, Session } from "../types";

/** A window focused more recently than this was not being looked at. */
const JUST_FOCUSED_MS = 2000;
/** A click this soon after the card appears was meant for something else. */
const ACCIDENTAL_CLICK_MS = 500;

const requestKey = (session: Session, device: Device) => `${session.id}:${device.id}`;

/** Pending requests (`requestKey`) in the order they arrived. */
let queue: string[] = [];
let cardShownAt = 0;
let focusedSince = document.hasFocus() ? 0 : Infinity;

export const tooSoonToDecide = () => performance.now() - cardShownAt < ACCIDENTAL_CLICK_MS;

export function setupApproval() {
  window.addEventListener("focus", () => (focusedSince = performance.now()));
  window.addEventListener("blur", () => (focusedSince = Infinity));
}

/** Updates the queue; a new request alerts the user and may switch tabs. */
export function trackRequests() {
  const now = state.sessions.flatMap((session) =>
    pending(session).map((device) => requestKey(session, device)),
  );
  const fresh = now.filter((key) => !queue.includes(key));
  queue = [...queue.filter((key) => now.includes(key)), ...fresh];
  if (!fresh.length) return;

  // Alert in the taskbar if the window is in the background.
  getCurrentWindow()
    .requestUserAttention(UserAttentionType.Critical)
    .catch(() => {});

  const sessionId = Number(fresh[0].split(":")[0]);
  const tab = state.tabs.find((tab) => tab.session === sessionId);
  if (!tab) return;
  // If the window was hidden Rust has just shown it; that also counts as "not being looked at".
  if (performance.now() - focusedSince < JUST_FOCUSED_MS) {
    state.active = tab.id;
    state.qrOpen = false;
  }
  window.setTimeout(() =>
    document
      .querySelector(`#tabs [data-tab="${tab.id}"]`)
      ?.scrollIntoView({ inline: "nearest", block: "nearest" }),
  );
}

function cardHtml(session: Session, device: Device, waiting: number) {
  const ids = `data-session="${session.id}" data-device="${device.id}"`;
  const position = waiting > 1 ? ` · 1 / ${waiting}` : "";
  return `
    <div class="veil">
      <div class="sheet" role="alertdialog" aria-label="${t("Cihaz onayı", "Device approval")}">
        <h2>${t("Yeni bir cihaz bağlanmak istiyor", "A new device wants to connect")}</h2>
        <p>
          <strong>${esc(device.name)}</strong><br>
          <span class="muted">${esc(device.address)} · ${esc(session.title)}${position}</span>
        </p>
        <p class="code">${esc(device.code)}</p>
        <p class="muted">${t("Cihazda da bu kod yazıyorsa izin ver.", "Allow it only if the device shows this code too.")}</p>
        <div class="choice">
          <button class="btn stop lg" data-act="deny" ${ids}>${t("Reddet", "Deny")}</button>
          <button class="btn main lg" data-act="allow" ${ids}>${t("İzin ver", "Allow")}</button>
        </div>
      </div>
    </div>`;
}

/** Shows the card for this tab's first request. Returns whether there is one. */
function renderCard() {
  const session = sessionOf(currentTab());
  const mine = queue.filter((key) => key.startsWith(`${session?.id}:`));
  const device =
    session && pending(session).find((device) => requestKey(session, device) === mine[0]);

  // Redraw only for another request, or the focus and the click guard start over.
  const shown = session && device ? `${lang}:${mine[0]}:${mine.length}` : "";
  const box = $("#ask");
  if ((box.dataset.request ?? "") !== shown) {
    box.dataset.request = shown;
    box.innerHTML = session && device ? cardHtml(session, device, mine.length) : "";
    if (device) {
      cardShownAt = performance.now();
      // Pressing Enter by mistake must not allow.
      box.querySelector<HTMLButtonElement>("[data-act=deny]")!.focus();
    }
  }
  return !!device;
}

/** Bar at the bottom that leads to a request on another tab. */
function barHtml() {
  const [oldest] = queue;
  const session = state.sessions.find((session) => oldest?.startsWith(`${session.id}:`));
  const device =
    session && pending(session).find((device) => requestKey(session, device) === oldest);
  const tab = session && state.tabs.find((tab) => tab.session === session.id);
  if (!device || !tab) return "";
  const text =
    queue.length > 1
      ? t(`${queue.length} cihaz izin bekliyor`, `${queue.length} devices are waiting for approval`)
      : t(`${device.name} bağlanmak istiyor`, `${device.name} wants to connect`);
  return `
    <div class="askbar">
      <span class="dot ask"></span>
      <span class="cut">${esc(text)}</span>
      <button class="btn main" data-act="go" data-id="${tab.id}">${t("Göster", "Show")}</button>
    </div>`;
}

export function renderApproval() {
  const html = renderCard() ? "" : barHtml();
  const bar = $("#askbar");
  if (bar.dataset.html !== html) bar.innerHTML = bar.dataset.html = html;
}
