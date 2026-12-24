import { badge } from "../components/badge";
import { devicePanel } from "../components/device-panel";
import { soundButton } from "../components/sound-menu";
import { esc, icon } from "../dom";
import { t } from "../i18n";
import { livePicture, picture, sessionImage } from "../images";
import { watching } from "../state";
import type { Session, Tab } from "../types";

export function sessionPage(tab: Tab, session: Session) {
  if (!session.live) return endedPage(tab, session);
  return watching(session).length ? watchingPage(tab, session) : waitingPage(tab, session);
}

/** No device yet: a large QR code. */
function waitingPage(tab: Tab, session: Session) {
  const known = session.history.length > 0 || session.blocked.length > 0;
  return `
    <section class="sess waiting">
      <div>
        <div class="state"><span class="dot wait"></span>${t("Cihaz bekleniyor", "Waiting for a device")}</div>
        <h1>${t("Kodu telefonun ya da tabletinle okut", "Scan the code with your phone or tablet")}</h1>
        <p class="muted">${t("Cihazın bu bilgisayarla aynı ağda olmalı. Kodu okutamıyorsan yukarıdaki adresi kopyalayıp cihazına gönder.", "Your device must be on the same network as this computer. If you cannot scan the code, copy the address above and send it to your device.")}</p>
        ${known ? devicePanel(tab, session) : `<div class="frame">${livePicture(session.id)}</div>`}
      </div>
      <div class="qr">${session.qr_svg}</div>
    </section>`;
}

/** At least one device is watching: live preview and the device panel. */
const watchingPage = (tab: Tab, session: Session) => `
  <section class="sess watching">
    <div class="view">
      <div class="frame">${livePicture(session.id)}</div>
      <div class="under">
        ${badge(session.title, session.source_id, "big")}
        <h2 class="cut">${esc(session.title)}</h2>
        <span class="muted"><span data-fps="${session.id}">${session.frames}</span> ${t("kare/sn", "fps")}</span>
        ${soundButton(session)}
      </div>
    </div>
    <aside class="rail">
      <i class="sizer" title="${t("Genişliği ayarlamak için sürükle, sıfırlamak için çift tıkla", "Drag to resize, double-click to reset")}"></i>
      ${devicePanel(tab, session)}
    </aside>
  </section>`;

/** The shared window or monitor is gone. */
const endedPage = (tab: Tab, session: Session) => `
  <section class="ended">
    <div class="frame">${picture(sessionImage(session.id))}${icon("off")}</div>
    <div>
      <h1>${t(`“${esc(session.title)}” kapandı`, `“${esc(session.title)}” closed`)}</h1>
      <p class="muted">${t("Paylaşılan kaynak artık açık değil, bu yüzden görüntü durdu. Yeni bir kaynak seçtiğinde yeni bir QR kod oluşur; cihazların onu okutması gerekir.", "The shared source is no longer open, so the picture stopped. Picking a new source creates a new QR code, which your devices need to scan.")}</p>
      <div class="row">
        <button class="btn main" data-act="repick" data-id="${tab.id}">${t("Yeni kaynak seç", "Pick a new source")}</button>
        <button class="btn quiet" data-act="close" data-id="${tab.id}">${t("Sekmeyi kapat", "Close tab")}</button>
      </div>
    </div>
  </section>`;
