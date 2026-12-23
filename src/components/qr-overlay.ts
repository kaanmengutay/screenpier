import { $ } from "../dom";
import { t } from "../i18n";
import { animate } from "../motion";
import { state } from "../state";
import type { Session } from "../types";

let shown = false;

/** The large QR code for adding one more device. */
export function renderQrOverlay(session: Session | undefined) {
  const box = $("#over");
  box.innerHTML =
    state.qrOpen && session
      ? `<div class="veil" data-act="unqr">
          <div class="sheet" role="dialog" aria-modal="true" aria-label="${t("Cihaz ekle", "Add a device")}">
            <h2>${t("Yeni cihazla bu kodu okut", "Scan this code with the new device")}</h2>
            <div class="qr">${session.qr_svg}</div>
            <button class="btn quiet" data-act="unqr">${t("Kapat", "Close")}</button>
          </div>
        </div>`
      : "";
  const veil = box.firstElementChild;
  if (veil && !shown) {
    animate(veil, [{ opacity: 0 }, { opacity: 1 }]);
    animate(veil.firstElementChild, [{ scale: 0.95 }, { scale: 1 }]);
  }
  shown = !!veil;
}
