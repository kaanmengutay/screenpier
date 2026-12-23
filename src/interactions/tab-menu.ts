import { fail } from "../components/toast";
import { $, icon } from "../dom";
import { t } from "../i18n";
import { closeTab } from "../sessions";
import { findTab } from "../state";
import type { Tab } from "../types";

const closeMenu = () => ($("#menu").innerHTML = "");

const menuHtml = (tab: Tab) => `
  <div class="menu" role="menu">
    <button role="menuitem" data-act="pin" data-id="${tab.id}">
      ${tab.pinned ? icon("unpin") + t("Sabitlemeyi kaldır", "Unpin") : icon("pin") + t("Sabitle", "Pin")}
    </button>
    <button role="menuitem" class="danger" data-act="close" data-id="${tab.id}">
      ${icon("close")}${t("Sekmeyi kapat", "Close tab")}
    </button>
  </div>`;

/** Right click opens the pin menu, middle click closes the tab. */
export function setupTabMenu() {
  $(".strip").addEventListener("contextmenu", (event) => {
    event.preventDefault();
    closeMenu();
    const element = (event.target as Element).closest<HTMLElement>("[data-tab]");
    const tab = findTab(Number(element?.dataset.tab));
    if (!tab) return;
    $("#menu").innerHTML = menuHtml(tab);
    const menu = $("#menu .menu");
    menu.style.left = `${Math.min(event.clientX, innerWidth - menu.offsetWidth - 8)}px`;
    menu.style.top = `${event.clientY}px`;
  });

  document.addEventListener("pointerdown", (event) => {
    if (!(event.target as Element).closest(".menu")) closeMenu();
  });
  document.addEventListener("click", closeMenu);
  window.addEventListener("blur", closeMenu);
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") closeMenu();
  });

  // Middle click on the top strip must not start Windows autoscroll.
  $(".strip").addEventListener("mousedown", (event) => {
    if (event.button === 1) event.preventDefault();
  });
  document.addEventListener("auxclick", (event) => {
    const tab = (event.target as Element).closest<HTMLElement>("[data-tab]");
    if (event.button === 1 && tab && !tab.classList.contains("pinned")) {
      closeTab(Number(tab.dataset.tab)).catch(fail);
    }
  });
}
