import { $, esc, icon } from "../dom";
import { t } from "../i18n";
import { still } from "../motion";

let timer: number | undefined;

/** The toast leaves the way it came, sliding down. */
function closeToast() {
  window.clearTimeout(timer);
  const box = document.querySelector<HTMLElement>("#toast .toast");
  if (!box) return;
  if (still.matches) return box.remove();
  // Do not let it be clicked again while sliding.
  box.style.pointerEvents = "none";
  const slide = box.animate(
    { opacity: 0, translate: "0 calc(100% + 18px)" },
    { duration: 250, easing: "cubic-bezier(.4,0,1,1)", fill: "forwards" },
  );
  slide.onfinish = () => box.remove();
}

/** Short message at the bottom, optionally with one button. */
export function toast(text: string, label?: string, action?: () => void) {
  window.clearTimeout(timer);
  $("#toast").innerHTML = `
    <div class="toast">
      <span>${esc(text)}</span>
      ${label ? `<button class="act">${esc(label)}</button>` : ""}
      <button class="shut" aria-label="${t("Bildirimi kapat", "Dismiss")}">${icon("close")}</button>
    </div>`;
  $("#toast .shut").onclick = closeToast;
  const button = document.querySelector<HTMLElement>("#toast .act");
  if (button && action) {
    button.onclick = () => {
      closeToast();
      action();
    };
  }
  timer = window.setTimeout(closeToast, label ? 7000 : 4000);
}

export const fail = (error: unknown) => toast(`${t("Hata", "Error")}: ${error}`);
