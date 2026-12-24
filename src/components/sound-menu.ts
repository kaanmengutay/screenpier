import { $, icon } from "../dom";
import { t } from "../i18n";
import { state } from "../state";
import type { Session, Sound } from "../types";

interface Choice {
  icon: string;
  name: string;
  detail: string;
  /** On the button below the picture. */
  short: string;
}

const choices = (): Record<Sound, Choice> => ({
  computer: {
    icon: "monitor",
    name: t("Yalnızca bilgisayar", "Only the computer"),
    detail: t("Cihazlara ses gitmez", "No sound goes to the devices"),
    short: t("Bilgisayarda", "On the computer"),
  },
  both: {
    icon: "both",
    name: t("Bilgisayar ve cihazlar", "The computer and the devices"),
    detail: t("Ses ikisinden de çıkar", "The sound comes out of both"),
    short: t("İkisinde", "On both"),
  },
  devices: {
    icon: "device",
    name: t("Yalnızca cihazlar", "Only the devices"),
    detail: t("Bir cihaz sesi açınca bilgisayar susar", "The computer goes silent once a device turns it on"),
    short: t("Cihazlarda", "On the devices"),
  },
});

/** Below the picture: shows where the sound comes out, and opens the menu. */
export function soundButton(session: Session) {
  const off = session.sound === "computer";
  return `
    <button class="sound${off ? " off" : ""}" data-act="soundmenu" data-session="${session.id}"
      aria-haspopup="menu" title="${t("Ses nereden çıksın?", "Where should the sound come out?")}">
      ${icon(off ? "mute" : "speaker")}<span>${choices()[session.sound].short}</span>
    </button>`;
}

export function openSoundMenu(sessionId: number) {
  const session = state.sessions.find(({ id }) => id === sessionId);
  const button = document.querySelector<HTMLElement>(".sound");
  if (!session || !button) return;
  const scope = session.source_id.startsWith("window:")
    ? t("Yalnızca bu programın sesi gider.", "Only the sound of this program is sent.")
    : t("Bildirimler ve görüşmeler dahil bütün ses gider.", "All sound is sent, notifications and calls included.");
  const items = Object.entries(choices()).map(
    ([output, choice]) => `
      <button role="menuitemradio" aria-checked="${session.sound === output}"
        data-act="sound" data-session="${session.id}" data-output="${output}">
        ${icon(choice.icon)}
        <span><b>${choice.name}</b><small>${choice.detail}</small></span>
        <i></i>
      </button>`,
  );
  $("#menu").innerHTML = `
    <div class="menu sounds" role="menu">
      <p>${t("Ses nereden çıksın?", "Where should the sound come out?")}</p>
      ${items.join("")}
      <p>${scope}</p>
    </div>`;
  const menu = $("#menu .menu");
  const at = button.getBoundingClientRect();
  menu.style.left = `${Math.max(8, at.right - menu.offsetWidth)}px`;
  menu.style.top = `${Math.max(8, at.top - menu.offsetHeight - 8)}px`;
  menu.querySelector<HTMLElement>('[aria-checked="true"]')!.focus();
}
