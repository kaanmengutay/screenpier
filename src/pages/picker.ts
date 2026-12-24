import { badge } from "../components/badge";
import { refreshButton } from "../components/refresh-button";
import { thumb } from "../components/tab-slide";
import { esc, icon } from "../dom";
import { t } from "../i18n";
import { picture } from "../images";
import { state } from "../state";
import type { Kind, Source, Tab } from "../types";
import { guidePage } from "./guide";

/** List of screens and windows, shown in a tab that has no source yet. */
export function pickerPage(tab: Tab) {
  if (tab.guide) return guidePage();
  const monitors = tab.kind === "monitor";
  const sources = state.sources.filter((source) => source.kind === tab.kind);
  return `
    <section class="pad">
      <h1 style="margin-bottom:16px">${t("Ne paylaşmak istiyorsun?", "What do you want to share?")}</h1>
      <div class="tools open">
        <div class="seg folders">
          ${folder(tab, "monitor", t("Ekranlar", "Screens"))}
          ${folder(tab, "window", t("Uygulamalar", "Apps"))}
        </div>
        ${refreshButton()}
      </div>
      <div class="panel">
        <ul class="grid ${monitors ? "wide" : ""}">
          ${sources.map(sourceCard).join("")}
          ${monitors ? guideCard() : ""}
        </ul>
        ${monitors ? "" : browserTabNote()}
      </div>
    </section>`;
}

function folder(tab: Tab, kind: Kind, label: string) {
  const count = state.sources.filter((source) => source.kind === kind).length;
  const chosen = tab.kind === kind;
  return `
    <button data-act="kind" data-kind="${kind}" aria-pressed="${chosen}">
      ${chosen ? thumb : ""}${icon(kind === "monitor" ? "monitor" : "apps")}${label}<span class="muted">${count}</span>
    </button>`;
}

function sourceCard(source: Source) {
  const shared = state.sessions.some(
    (session) => session.source_id === source.id && session.live,
  );
  // A minimized window has no picture.
  const art = source.minimized
    ? `<div class="mini"><svg class="ic" style="width:34px;height:34px"><use href="#min"/></svg></div>`
    : picture(source.id);
  const flag = shared
    ? `<span class="flag">${t("Zaten paylaşılıyor", "Already shared")}</span>`
    : "";
  return `
    <li>
      <button class="src" data-act="share" data-src="${esc(source.id)}">
        <div class="pic">${art}${flag}<span class="go">${t("Paylaş", "Share")}</span></div>
        <div class="cap">
          ${badge(source.name, source.id, "big")}
          <div>
            <strong class="cut">${esc(source.name)}</strong>
            <small class="cut">${esc(source.detail)}</small>
          </div>
        </div>
      </button>
    </li>`;
}

const guideCard = () => `
  <li>
    <button class="src soon" data-act="guide">
      <div class="pic">${icon("plus")}</div>
      <div class="cap">
        <div>
          <strong>${t("İkinci monitör olarak kullan", "Use as a second monitor")}</strong>
          <small>${t("Nasıl yapılacağını gör", "See how to set it up")}</small>
        </div>
      </div>
    </button>
  </li>`;

const browserTabNote = () => `
  <p class="note">
    <span class="tag">${t("Yakında", "Soon")}</span>
    <span>${t("Tek bir tarayıcı sekmesini paylaşma. Şimdilik tarayıcı penceresinin tamamını seçebilirsin.", "Sharing a single browser tab. For now you can pick the whole browser window.")}</span>
  </p>`;
