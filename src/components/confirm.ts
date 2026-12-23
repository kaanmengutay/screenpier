import { $, esc } from "../dom";
import { t } from "../i18n";

export const confirmOpen = () => $("#confirm").innerHTML !== "";

/** Asks one last time before connected devices are affected. */
export function confirmClose(title: string, text: string, yes: string) {
  const box = $("#confirm");
  box.innerHTML = `
    <div class="veil">
      <div class="sheet" role="alertdialog" aria-modal="true" aria-label="${esc(title)}">
        <h2>${esc(title)}</h2>
        <p class="muted">${esc(text)}</p>
        <div class="choice">
          <button class="btn quiet lg" value="no">${t("Vazgeç", "Cancel")}</button>
          <button class="btn stop lg" value="yes">${esc(yes)}</button>
        </div>
      </div>
    </div>`;
  return new Promise<boolean>((resolve) => {
    const finish = (answer: boolean) => {
      box.innerHTML = "";
      document.removeEventListener("keydown", escape);
      resolve(answer);
    };
    const escape = (event: KeyboardEvent) => {
      if (event.key === "Escape") finish(false);
    };
    document.addEventListener("keydown", escape);
    for (const button of box.querySelectorAll("button")) {
      button.onclick = () => finish(button.value === "yes");
    }
    box.querySelector("button")!.focus();
  });
}
