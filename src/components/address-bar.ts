import { esc, icon } from "../dom";
import { t } from "../i18n";
import { controller } from "../state";
import type { Session, Tab } from "../types";
import { status } from "./status";

/** Address of the open session, with copy and stop buttons. */
export function addressBarHtml(tab: Tab, session: Session) {
  const device = controller(session);
  const chip = device
    ? `<div class="controlled">
        ${icon("hand")}
        <span class="cut">${esc(t(`${device.name} kontrol ediyor`, `${device.name} is in control`))}</span>
        <button data-act="permit" data-right="control" data-step="stop" data-session="${session.id}" data-device="${device.id}">${t("Kapat", "Stop")}</button>
      </div>`
    : "";
  return `
    <div class="bar">
      <div class="addr">
        <span class="dot ${status(session).dot}"></span>
        <span class="cut">${esc(session.url)}</span>
        <button data-act="copy">${icon("copy")}${t("Adresi kopyala", "Copy address")}</button>
      </div>
      ${chip}
      <button class="btn stop" data-act="close" data-id="${tab.id}">${t("Paylaşımı durdur", "Stop sharing")}</button>
    </div>`;
}
