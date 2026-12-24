import { badge } from "../components/badge";
import { deviceIcon, esc, icon } from "../dom";
import { deviceCount, t } from "../i18n";
import { livePicture, picture, sessionImage } from "../images";
import { sessionOf, state, watching } from "../state";
import type { Session, Tab } from "../types";

interface Row {
  tab: Tab;
  session: Session;
}

export function homePage() {
  const rows: Row[] = state.tabs.flatMap((tab) => {
    const session = sessionOf(tab);
    return session ? [{ tab, session }] : [];
  });
  return rows.length ? overview(rows) : welcome();
}

/** App name, version and repository link at the bottom. */
const footer = () => `
  <footer class="brand">
    <strong>ScreenPier</strong>
    <span>${state.version && `v${esc(state.version)}`}</span>
    <button data-act="repo" title="${t("Kaynak kodunu aç", "Open the source code")}">${icon("github")}GitHub</button>
  </footer>`;

/** A monitor sending a beam to a phone. */
const drawing = `
  <svg viewBox="0 0 440 300" aria-hidden="true">
    <path d="M232 52L352 122V258L232 206z" fill="var(--beam-soft)"/>
    <rect class="tv" x="10" y="40" width="256" height="172" rx="12" fill="var(--raised)" stroke="var(--line)"/>
    <path d="M108 212h60l8 34H100z" fill="var(--raised)"/>
    <rect x="78" y="244" width="120" height="8" rx="4" fill="var(--raised)"/>
    <path class="ray" d="M270 132h74" stroke="var(--beam)" stroke-width="6" stroke-dasharray="12 10"/>
    <rect class="phone" x="346" y="104" width="84" height="160" rx="14" fill="var(--raised)" stroke="var(--line)"/>
  </svg>`;

const welcome = () => `
  <section class="empty">
    <div class="glow" aria-hidden="true"><i></i><i></i><i></i></div>
    <div>
      <h1>${t("Ekranını yanındaki cihaza taşı", "Put your screen on the device next to you")}</h1>
      <p class="muted">${t("Bir ekran ya da uygulama seç, çıkan kodu tabletin ya da telefonunla okut. Boştaki bir bilgisayarda adresi tarayıcıda aç.", "Pick a screen or an app and scan the code with your tablet or phone. On a spare computer, open the address in a browser.")}</p>
      <button class="btn main lg" data-act="new">${icon("plus")}${t("Yeni oturum başlat", "Start a new session")}</button>
    </div>
    ${drawing}
    ${footer()}
  </section>`;

function overview(rows: Row[]) {
  const total = rows.reduce((sum, { session }) => sum + watching(session).length, 0);
  const title = total
    ? t(`${total} cihaz ekranını izliyor`, `${deviceCount(total)} watching your screen`)
    : t("Henüz izleyen cihaz yok", "No device is watching yet");
  return `
    <section class="pad home">
      <div class="head">
        <div>
          <h1>${title}</h1>
          <p class="muted">${t(`${rows.length} oturum açık`, `Open sessions: ${rows.length}`)}</p>
        </div>
        <button class="btn main" data-act="new">${icon("plus")}${t("Yeni oturum", "New session")}</button>
      </div>
      <ul>${rows.map(rowHtml).join("")}</ul>
      ${footer()}
    </section>`;
}

/** One session: picture, name, connected devices and buttons. */
function rowHtml({ tab, session }: Row) {
  const title = esc(session.title);
  const button = (action: string, label: string, style = "quiet") =>
    `<button class="btn ${style}" data-act="${action}" data-id="${tab.id}">${label}</button>`;
  const buttons = session.live
    ? button("qr", t("QR göster", "Show QR")) + button("close", t("Durdur", "Stop"), "stop")
    : button("repick", t("Kaynak seç", "Pick a source")) + button("close", t("Kapat", "Close"));
  const detail = session.live
    ? `<span data-fps="${session.id}">${session.frames}</span> ${t("kare/sn", "fps")}`
    : t("Paylaşılan kaynak kapandı", "The shared source closed");
  const moving = session.live && watching(session).length > 0;
  return `
    <li>
      <article class="flow">
        <button class="open frame" data-act="go" data-id="${tab.id}" aria-label="${t(`${title} oturumunu aç`, `Open the ${title} session`)}">${session.live ? livePicture(session.id) : picture(sessionImage(session.id))}</button>
        <div class="mid">
          <div>
            <div class="name">${badge(session.title, session.source_id)}<h2 class="cut">${title}</h2></div>
            <p class="muted" style="margin-top:3px">${detail}</p>
          </div>
          <div class="route">
            <i class="beam ${moving ? "" : "idle"}"></i>
            <div class="devs">${deviceChips(session)}</div>
          </div>
        </div>
        <div class="acts">${buttons}</div>
      </article>
    </li>`;
}

function deviceChips(session: Session) {
  if (!session.live) {
    return `<span class="dev none">${t("Kaynak kapandı, görüntü gitmiyor", "Source closed, nothing is being sent")}</span>`;
  }
  const devices = watching(session);
  if (!devices.length) {
    return `<span class="dev none">${icon("device")}${t("Cihaz bekleniyor", "Waiting for a device")}</span>`;
  }
  const visible = 4;
  const chips = devices
    .slice(0, visible)
    .map((device) => `<span class="dev">${deviceIcon(device.form)}${esc(device.name)}</span>`)
    .join("");
  const more = devices.length - visible;
  return chips + (more > 0 ? `<span class="dev">+${more}</span>` : "");
}
