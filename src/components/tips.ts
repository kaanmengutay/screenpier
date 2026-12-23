/** Bubbles that explain a screen the first time it is opened. */

import { $ } from "../dom";
import { t } from "../i18n";
import { DURATION } from "../motion";
import { HOME, state } from "../state";

type Group = "home" | "pick" | "qr";
const GROUPS: Group[] = ["home", "pick", "qr"];

interface Tip {
  title: string;
  text: string;
  /** Selector of the element the bubble points at. */
  target: string;
}

const tips = (): Record<Group, Tip[]> => ({
  home: [
    {
      title: t("Paylaşımı buradan başlat", "Start sharing here"),
      text: t("Her paylaşım ayrı bir sekmede durur.", "Each share gets its own tab."),
      target: ".strip .plus",
    },
    {
      title: t("Ayarlar", "Settings"),
      text: t("Koyu ya da açık temayı buradan seçebilir, paylaşılan ağlar için güvenli modu açabilirsin.", "Choose the language and theme here, or turn on secure mode for shared networks."),
      target: ".winbtns [data-act=settings]",
    },
  ],
  pick: [
    {
      title: t("Neyi paylaşacaksın?", "What will you share?"),
      text: t("Bütün bir ekranı ya da yalnızca tek bir uygulamayı seçebilirsin. Seçince QR kod çıkar.", "Pick a whole screen or just one app. The QR code appears once you choose."),
      target: ".tools .seg",
    },
  ],
  qr: [
    {
      title: t("Telefonunla okut", "Scan with your phone"),
      text: t("Uygulama kurman gerekmez, tarayıcıda açılır. Telefon ve bilgisayar aynı ağda olmalı. Bağlanınca burada senden onay istenir.", "No app to install, it opens in the browser. Phone and computer must be on the same network. You will be asked here to approve it."),
      target: ".sess.waiting .qr",
    },
  ],
});

let open: { group: Group; step: number } | null = null;

const storageKey = (group: Group) => `tip:${group}`;
const seen = (group: Group) => localStorage.getItem(storageKey(group)) !== null;
const markSeen = (group: Group) => localStorage.setItem(storageKey(group), "seen");

export const tipOpen = () => open !== null;

export function nextTip() {
  open!.step++;
  renderTip();
}

export function finishTip() {
  if (!open) return;
  markSeen(open.group);
  open = null;
  renderTip();
}

export function skipTips() {
  GROUPS.forEach(markSeen);
  finishTip();
}

export function forgetTips() {
  for (const group of GROUPS) localStorage.removeItem(storageKey(group));
}

function groupOnScreen(): Group | null {
  if (state.active === HOME) return "home";
  if (document.querySelector(".sess.waiting")) return "qr";
  if (document.querySelector(".tools .seg")) return "pick";
  return null;
}

/** Opens, closes or repositions the tip for the screen being shown. */
export function syncTips() {
  const group = groupOnScreen();
  if (open && open.group !== group) {
    open = null;
    renderTip();
  }
  if (!open && group && !seen(group)) {
    open = { group, step: 0 };
    renderTip();
  } else if (open) {
    placeTip(tips()[open.group][open.step].target);
  }
}

export function renderTip() {
  const box = $("#tour");
  if (!open) {
    box.innerHTML = "";
    return;
  }
  const { step } = open;
  const steps = tips()[open.group];
  const { title, text, target } = steps[step];
  const last = step === steps.length - 1;
  const dots =
    steps.length > 1
      ? steps.map((_, index) => `<i class="${index === step ? "on" : ""}"></i>`).join("")
      : "";
  box.innerHTML = `
    <div class="tour">
      <div class="spot"></div>
      <div class="tip" role="dialog" aria-modal="true" aria-label="${t("İpucu", "Tip")}">
        <i class="arrow"></i>
        <h2>${title}</h2>
        <p class="muted">${text}</p>
        <div class="foot">
          <div class="dots">${dots}</div>
          <button class="muted" data-act="tipskip">${t("Tümünü geç", "Skip all")}</button>
          <button class="btn main" data-act="${last ? "tipdone" : "tipnext"}">${last ? t("Anladım", "Got it") : t("İleri", "Next")}</button>
        </div>
      </div>
    </div>`;
  placeTip(target);
  // Measure again once the page fade-in animation has finished.
  window.setTimeout(() => open && placeTip(target), DURATION + 20);
  box.querySelector<HTMLButtonElement>(".btn.main")!.focus();
}

/** Places the bubble below the target, above it if it does not fit, or else to its left. */
function placeTip(selector: string) {
  // A target that is hidden (narrow window) falls back to the home tab.
  const found = document.querySelector(selector);
  const element = found?.getClientRects().length ? found : $(".tab.home");
  const target = element.getBoundingClientRect();

  const spotPadding = 4;
  Object.assign($("#tour .spot").style, {
    left: `${target.left - spotPadding}px`,
    top: `${target.top - spotPadding}px`,
    width: `${target.width + spotPadding * 2}px`,
    height: `${target.height + spotPadding * 2}px`,
  });

  const gap = 16;
  const edge = 10;
  // Stay below the strip (44px) so the window buttons are not covered.
  const highest = 52;
  const bubble = $("#tour .tip");
  const { offsetWidth: width, offsetHeight: height } = bubble;
  const centre = target.left + target.width / 2;
  const left = Math.max(edge, Math.min(centre - width / 2, window.innerWidth - width - edge));
  const leftOfTarget = target.left - gap - width;
  const topAbove = target.top - gap - height;
  const topBelow = target.bottom + gap;

  const below = topBelow + height + edge <= window.innerHeight;
  const beside = !below && topAbove < highest && leftOfTarget >= edge;
  const above = !below && !beside;
  const top = below
    ? topBelow
    : beside
      ? target.top + (target.height - height) / 2
      : topAbove;

  bubble.style.left = `${beside ? leftOfTarget : left}px`;
  bubble.style.top = `${Math.max(highest, top)}px`;
  bubble.classList.toggle("beside", beside);
  bubble.classList.toggle("above", above);
  $("#tour .arrow").style.left = beside
    ? ""
    : `${Math.max(16, Math.min(centre - left, width - 16))}px`;
}
