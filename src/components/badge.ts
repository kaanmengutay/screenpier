import { esc, icon } from "../dom";
import { lang } from "../i18n";
import { isMonitor } from "../state";

/** Coloured square for a source: a monitor icon, or the first letter of the window. */
export function badge(name: string, sourceId: string, size: "" | "big" = "") {
  if (isMonitor(sourceId)) {
    return `<span class="app ${size}" style="background:#2b7a78">${icon("monitor")}</span>`;
  }
  // The same window name always gets the same colour.
  const hue = [...name].reduce((sum, char) => (sum * 31 + char.charCodeAt(0)) % 360, 7);
  const letter = esc((name.trim()[0] ?? "?").toLocaleUpperCase(lang));
  return `<span class="app ${size}" style="background:hsl(${hue} 45% 40%)">${letter}</span>`;
}
