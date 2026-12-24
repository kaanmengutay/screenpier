/**
 * Questions about devices: whether they may watch, control, speak or listen. A question
 * opens on its own tab. Elsewhere, the tab title and the bar at the bottom point to it; the app switches tabs on its own only when
 * nobody is looking at it.
 */

import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { $, esc, icon } from "../dom";
import { lang, t } from "../i18n";
import { controller, currentTab, isMonitor, pending, sessionOf, state, type Question } from "../state";
import type { Device, Right, Session } from "../types";

/** A window focused more recently than this was not being looked at. */
const JUST_FOCUSED_MS = 2000;
/** A click this soon after the card appears was meant for something else. */
const ACCIDENTAL_CLICK_MS = 500;

const requestKey = (session: Session, { device, about }: Question) =>
  `${session.id}:${device.id}:${about}`;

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
    pending(session).map((question) => requestKey(session, question)),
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

interface RightCard {
  icon: string;
  title: string;
  text: string;
  /** Shown in yellow. */
  caution?: string;
  allow: string;
}

const secure = (session: Session) => session.url.startsWith("https:");

function rightCard(session: Session, name: string, right: Right): RightCard {
  if (right === "control") {
    return {
      icon: "hand",
      title: t(`${name} bu bilgisayarı kontrol etsin mi?`, `Let ${name} control this computer?`),
      text: t("Bu ekranda tıklayabilir, bilgisayarda klavyeyle yazabilir. İzin, bağlantı kopunca biter.", "It can click on this screen and type on the computer. The permission ends when the connection does."),
      caution: secure(session)
        ? undefined
        : t("Ortak bir ağdaysan önce Ayarlar’dan güvenli modu aç.", "On a shared network, turn on secure mode in Settings first."),
      allow: t("Kontrole izin ver", "Allow control"),
    };
  }
  if (right === "microphone") {
    return {
      icon: "mic",
      title: t(`${name} mikrofon olsun mu?`, `Use ${name} as a microphone?`),
      text: t("Bilgisayardaki programlar bu cihazın mikrofonunu kullanabilir. İzin, bağlantı kopunca biter.", "Programs on the computer can use this device’s microphone. The permission ends when the connection does."),
      caution: t("Discord veya Zoom’da mikrofon olarak “CABLE Output”u seç.", "In Discord or Zoom, choose “CABLE Output” as the microphone."),
      allow: t("Mikrofona izin ver", "Allow microphone"),
    };
  }
  return {
    icon: "speaker",
    title: t(`${name} sesi duysun mu?`, `Let ${name} hear the sound?`),
    text: isMonitor(session.source_id)
      ? t("Bildirimler ve görüşmeler dahil bilgisayarın bütün sesi gider.", "All sound of the computer is sent, notifications and calls included.")
      : t("Yalnızca paylaştığın programın sesi gider.", "Only the sound of the program you share is sent."),
    allow: t("Sesi gönder", "Send the sound"),
  };
}

function rightCardHtml(session: Session, device: Device, right: Right) {
  const ids = `data-session="${session.id}" data-device="${device.id}" data-right="${right}"`;
  const card = rightCard(session, device.name, right);
  let allow = `<button class="btn main lg" data-act="permit" data-step="allow" ${ids}>${card.allow}</button>`;
  if (right === "microphone" && !session.microphone_ready) {
    card.title = t("Önce ses sürücüsü gerekiyor", "A sound driver is needed first");
    card.text = t("Windows’un başka bir cihazı mikrofon olarak görmesi için VB-CABLE adlı sanal ses sürücüsünü kurman gerekir. ScreenPier bunu kendisi kurmaz.", "For Windows to see another device as a microphone, you need to install a virtual sound driver called VB-CABLE. ScreenPier does not install it for you.");
    card.caution = undefined;
    allow = `<button class="btn main lg" data-act="cable">${t("İndirme sayfasını aç", "Open the download page")}</button>`;
  }
  return `
    <div class="veil">
      <div class="sheet" role="alertdialog" aria-label="${esc(card.title)}">
        <span class="emblem">${icon(card.icon)}</span>
        <h2>${esc(card.title)}</h2>
        <p class="muted">${card.text}</p>
        ${card.caution ? `<p class="caution">${card.caution}</p>` : ""}
        <div class="choice">
          <button class="btn quiet lg" data-act="permit" data-step="stop" ${ids}>${t("Vazgeç", "Cancel")}</button>
          ${allow}
        </div>
      </div>
    </div>`;
}

/** Shows the card for this tab's first request. Returns whether there is one. */
function renderCard() {
  const session = sessionOf(currentTab());
  const mine = queue.filter((key) => key.startsWith(`${session?.id}:`));
  const question =
    session && pending(session).find((question) => requestKey(session, question) === mine[0]);

  // Redraw only for another request, or the focus and the click guard start over.
  const shown =
    session && question ? `${lang}:${mine[0]}:${mine.length}:${session.microphone_ready}` : "";
  const box = $("#ask");
  if ((box.dataset.request ?? "") !== shown) {
    box.dataset.request = shown;
    if (!session || !question) box.innerHTML = "";
    else if (question.about === "watch")
      box.innerHTML = cardHtml(session, question.device, mine.length);
    else box.innerHTML = rightCardHtml(session, question.device, question.about);
    if (question) {
      cardShownAt = performance.now();
      // Pressing Enter by mistake must not allow.
      box.querySelector<HTMLButtonElement>(".choice button")!.focus();
    }
  }
  return !!question;
}

/** Bar at the bottom that leads to a request on another tab. */
function barHtml() {
  const [oldest] = queue;
  const session = state.sessions.find((session) => oldest?.startsWith(`${session.id}:`));
  const question =
    session && pending(session).find((question) => requestKey(session, question) === oldest);
  const tab = session && state.tabs.find((tab) => tab.session === session.id);
  if (!question || !tab) return "";
  const { name } = question.device;
  const wish = {
    watch: t(`${name} bağlanmak istiyor`, `${name} wants to connect`),
    control: t(`${name} kontrol etmek istiyor`, `${name} wants to control`),
    microphone: t(`${name} mikrofon olmak istiyor`, `${name} wants to be the microphone`),
    sound: t(`${name} sesi duymak istiyor`, `${name} wants to hear the sound`),
  };
  const text =
    queue.length > 1
      ? t(`${queue.length} cihaz izin bekliyor`, `${queue.length} devices are waiting for approval`)
      : wish[question.about];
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
      <button class="btn main" data-act="permit" data-right="control" data-step="stop" data-session="${session.id}" data-device="${device.id}">${t("Kapat", "Stop")}</button>
    </div>`;
}

export function renderApproval() {
  const html = renderCard() ? "" : barHtml() || controlledHtml();
  const bar = $("#askbar");
  if (bar.dataset.html !== html) bar.innerHTML = bar.dataset.html = html;
}
