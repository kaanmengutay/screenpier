import { deviceCount, t } from "../i18n";
import { watching } from "../state";
import type { Session } from "../types";

export interface Status {
  /** Class of the `.dot`: live, wait, dead or ask. */
  dot: "live" | "wait" | "dead" | "ask";
  text: string;
}

export function status(session: Session): Status {
  if (!session.live) return { dot: "dead", text: t("Kaynak kapandı", "Source closed") };
  const count = watching(session).length;
  if (!count) return { dot: "wait", text: t("Cihaz bekleniyor", "Waiting for a device") };
  return {
    dot: "live",
    text: t(`${count} cihaz izliyor`, `${deviceCount(count)} watching`),
  };
}
