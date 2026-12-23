import { esc, icon } from "../dom";
import { t } from "../i18n";
import type { Session, Tab } from "../types";
import { status } from "./status";

/** Address of the open session, with copy and stop buttons. */
export function addressBarHtml(tab: Tab, session: Session) {
  return `
    <div class="bar">
      <div class="addr">
        <span class="dot ${status(session).dot}"></span>
        <span class="cut">${esc(session.url)}</span>
        <button data-act="copy">${icon("copy")}${t("Adresi kopyala", "Copy address")}</button>
      </div>
      <button class="btn stop" data-act="close" data-id="${tab.id}">${t("Paylaşımı durdur", "Stop sharing")}</button>
    </div>`;
}
