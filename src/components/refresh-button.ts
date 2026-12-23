import { icon } from "../dom";
import { t } from "../i18n";
import { state } from "../state";

/** One turn of the icon; same as `spin` in the stylesheet. */
const SPIN_MS = 600;
let startedAt = 0;

export const startSpin = () => (startedAt = Date.now());
/** Time left until the icon has turned once. */
export const spinLeft = () => Math.max(0, SPIN_MS - (Date.now() - startedAt));

export function refreshButton() {
  const label = {
    idle: t("Listeyi yenile", "Refresh list"),
    busy: t("Yenileniyor…", "Refreshing…"),
    done: t("Liste güncellendi", "List updated"),
  }[state.refreshing];
  // Do not restart the spin if the page is redrawn.
  const spin =
    state.refreshing === "busy"
      ? ` style="animation-delay:-${(Date.now() - startedAt) % SPIN_MS}ms"`
      : "";
  const mark = icon(state.refreshing === "done" ? "check" : "refresh");
  return `
    <button class="btn quiet refresh ${state.refreshing}" data-act="refresh" aria-live="polite">
      <span class="mark"${spin}>${mark}</span>${label}
    </button>`;
}
