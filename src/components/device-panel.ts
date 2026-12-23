import { deviceIcon, esc, icon } from "../dom";
import { lang, t } from "../i18n";
import { watching } from "../state";
import type { Device, Form, Panel, Session, Tab } from "../types";

const clock = (at: number) =>
  new Date(at).toLocaleTimeString(lang, { hour: "2-digit", minute: "2-digit" });

const logText = (kind: Session["history"][number]["kind"]) =>
  ({
    connected: t("Bağlandı", "Connected"),
    left: t("Ayrıldı", "Left"),
    disconnected: t("Bağlantı kesildi", "Disconnected"),
    blocked: t("Engellendi", "Blocked"),
  })[kind];

interface Entry {
  /** Colour of the dot: on, connected, left, disconnected or blocked. */
  mark: string;
  form: Form;
  name: string;
  address: string;
  detail: string;
  button?: string;
}

const entryHtml = ({ mark, form, name, address, detail, button = "" }: Entry) => `
  <li class="entry ${mark}" title="${esc(address)}">
    <span class="kind">${deviceIcon(form)}<i class="pip"></i></span>
    <div><b class="cut">${esc(name)}</b><small class="cut">${esc(detail)}</small></div>
    ${button}
  </li>`;

/** Side panel: connected devices, connection history and blocked devices. */
export function devicePanel(tab: Tab, session: Session) {
  const connected = watching(session);
  const open: Panel = tab.panel ?? (connected.length ? "devices" : "history");

  const menuItem = (panel: Panel, label: string) =>
    `<button data-act="panel" data-panel="${panel}" aria-pressed="${open === panel}">${label}</button>`;
  const deviceButton = (action: string, device: Device, label: string, style = "") =>
    `<button class="${style}" data-act="${action}" data-session="${session.id}" data-device="${device.id}">${label}</button>`;
  const handButton = (device: Device) => {
    const on = device.control === "on";
    const label = on ? t("Kontrolü kapat", "Stop control") : t("Kontrole izin ver", "Allow control");
    return `<button class="hand" data-act="control" data-step="${on ? "stop" : "ask"}" aria-pressed="${on}"
      aria-label="${label}" title="${label}"
      data-session="${session.id}" data-device="${device.id}">${icon("hand")}</button>`;
  };

  const lists: Record<Panel, () => Entry[]> = {
    devices: () =>
      connected.map((device) => ({
        ...device,
        mark: device.control === "on" ? "on controls" : "on",
        detail: device.control === "on" ? t("Kontrol ediyor", "In control") : t("İzliyor", "Watching"),
        button:
          (session.controllable ? handButton(device) : "") +
          deviceButton("disconnect", device, t("Kes", "Disconnect"), "cutoff"),
      })),
    history: () =>
      session.history.map((entry) => ({
        ...entry,
        mark: entry.kind,
        detail: `${logText(entry.kind)} · ${clock(entry.at)}`,
      })),
    blocked: () =>
      session.blocked.map((device) => ({
        ...device,
        mark: "blocked",
        detail: device.address,
        button: deviceButton("unblock", device, t("Engeli kaldır", "Unblock")),
      })),
  };
  const empty: Record<Panel, string> = {
    devices: t("Bağlı cihaz yok", "No connected device"),
    history: t("Henüz kayıt yok", "Nothing yet"),
    blocked: t("Engellenen cihaz yok", "No blocked device"),
  };

  const rows = lists[open]().map(entryHtml);
  const blockedCount = session.blocked.length ? `<i>${session.blocked.length}</i>` : "";
  const addDevice =
    open === "devices" && connected.length
      ? `<button class="add" data-act="qr" data-id="${tab.id}">
          ${session.qr_svg}
          <div>
            <strong>${t("Cihaz ekle", "Add a device")}</strong>
            <small>${t("Kodu büyüt", "Enlarge the code")}</small>
          </div>
        </button>`
      : "";
  return `
    <div class="panel-box">
      <nav class="pmenu">
        ${menuItem("devices", t("Cihazlar", "Devices"))}
        ${menuItem("history", t("Geçmiş", "History"))}
        ${menuItem("blocked", t("Engelli", "Blocked") + blockedCount)}
      </nav>
      ${rows.length ? `<ul>${rows.join("")}</ul>` : `<p class="nothing">${empty[open]}</p>`}
      ${addDevice}
    </div>`;
}
