import { $ } from "../dom";
import { t } from "../i18n";
import { state } from "../state";

/** Small button next to the window buttons while a newer version is waiting. */
export function renderUpdateChip() {
  const waiting = state.update.phase === "available" || state.update.phase === "downloading";
  $("#update").innerHTML = waiting
    ? `<button data-act="showupdate" title="${t("Yeni sürümü gör", "See the new version")}">${t("Yeni sürüm", "New version")}</button>`
    : "";
}
