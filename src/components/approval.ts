/**
 * Questions about devices: whether they may watch, or control. A question opens on its own tab. Elsewhere, the tab title and
 * the bar at the bottom point to it; the app switches tabs on its own only when
 * nobody is looking at it.
 */

import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { $, esc, icon } from "../dom";
import { lang, t } from "../i18n";
import { controller, currentTab, pending, sessionOf, state } from "../state";
import type { Device, Session } from "../types";

/** A window focused more recently than this was not being looked at. */
const JUST_FOCUSED_MS = 2000;
/** A click this soon after the card appears was meant for something else. */
const ACCIDENTAL_CLICK_MS = 500;

const requestKey = (session: Session, device: Device) =>
  `${session.id}:${device.id}:${device.pending ? "watch" : "control"}`;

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

function controlCardHtml(session: Session, device: Device) {
  const ids = `data-session="${session.id}" data-device="${device.id}"`;
  const title = t(`${device.name} bu bilgisayarı kontrol etsin mi?`, `Let ${device.name} control this computer?`);
  const warning = session.url.startsWith("https:")
    ? ""
    : `<p class="caution">${t("Ortak bir ağdaysan önce Ayarlar’dan güvenli modu aç.", "On a shared network, turn on secure mode in Settings first.")}</p>`;
  return `
    <div class="veil">
      <div class="sheet" role="alertdialog" aria-label="${esc(title)}">
        <span class="emblem">${icon("hand")}</span>
        <h2>${esc(title)}</h2>
        <p class="muted">${t("Bu ekranda tıklayabilir, bilgisayarda klavyeyle yazabilir. İzin, bağlantı kopunca biter.", "It can click on this screen and type on the computer. The permission ends when the connection does.")}</p>
        ${warning}
        <div class="choice">
          <button class="btn quiet lg" data-act="control" data-step="stop" ${ids}>${t("Vazgeç", "Cancel")}</button>
          <button class="btn main lg" data-act="control" data-step="allow" ${ids}>${t("Kontrole izin ver", "Allow control")}</button>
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
    if (!session || !device) box.innerHTML = "";
    else if (device.pending) box.innerHTML = cardHtml(session, device, mine.length);
    else box.innerHTML = controlCardHtml(session, device);
    if (device) {
      cardShownAt = performance.now();
      // Pressing Enter by mistake must not allow.
      box.querySelector<HTMLButtonElement>(".choice button")!.focus();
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
      : device.pending
        ? t(`${device.name} bağlanmak istiyor`, `${device.name} wants to connect`)
        : t(`${device.name} kontrol etmek istiyor`, `${device.name} wants to control`);
  return `
    <div class="askbar">
      <span class="dot ask"></span>
      <span class="cut">${esc(text)}</span>
      <button class="btn main" data-act="go" data-id="${tab.id}">${t("Göster", "Show")}</button>
    </div>`;
}

/** Bar at the bottom while a device of another tab controls the computer. */
function controlledHtml() {
  const session = state.sessions.find((session) => controller(session));
  const device = session && controller(session);
  if (!device || session === sessionOf(currentTab())) return "";
  return `
    <div class="askbar">
      ${icon("hand")}
      <span class="cut">${esc(t(`${device.name} kontrol ediyor`, `${device.name} is in control`))}</span>
      <button class="btn main" data-act="control" data-step="stop" data-session="${session.id}" data-device="${device.id}">${t("Kapat", "Stop")}</button>
    </div>`;
}

export function renderApproval() {
  const html = renderCard() ? "" : barHtml() || controlledHtml();
  const bar = $("#askbar");
  if (bar.dataset.html !== html) bar.innerHTML = bar.dataset.html = html;
}
