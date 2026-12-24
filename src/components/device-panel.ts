import { thumb } from "./tab-slide";
import { deviceIcon, esc, icon } from "../dom";
import { lang, t } from "../i18n";
import { watching } from "../state";
import type { Device, Form, Panel, Right, Session, Tab } from "../types";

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
  /** Second row: what the device may do. */
  tools?: string;
}

const entryHtml = ({ mark, form, name, address, detail, button = "", tools }: Entry) => `
  <li class="entry ${mark}" title="${esc(address)}">
    <span class="kind">${deviceIcon(form)}<i class="pip"></i></span>
    <div><b class="cut">${esc(name)}</b><small class="cut">${esc(detail)}</small></div>
    ${button}
    ${tools ? `<div class="rights">${tools}</div>` : ""}
  </li>`;

/** Side panel: connected devices, connection history and blocked devices. */
export function devicePanel(tab: Tab, session: Session) {
  const connected = watching(session);
  const open: Panel = tab.panel ?? (connected.length ? "devices" : "history");

  const menuItem = (panel: Panel, label: string) =>
    `<button data-act="panel" data-panel="${panel}" aria-pressed="${open === panel}">${open === panel ? thumb : ""}${label}</button>`;
  const deviceButton = (action: string, device: Device, label: string, style = "") =>
    `<button class="${style}" data-act="${action}" data-session="${session.id}" data-device="${device.id}">${label}</button>`;
  /** Blue: used now. Red and crossed out: off. Grey: neither. */
  const tool = (device: Device, right: Right, look: "on" | "off" | "idle", sign: string, label: string) =>
    `<button class="tool ${look}" data-act="permit" data-right="${right}"
      data-step="${look === "on" || (right === "sound" && look === "idle") ? "stop" : "ask"}"
      aria-label="${label}" title="${label}"
      data-session="${session.id}" data-device="${device.id}">${icon(sign)}</button>`;

  const soundTool = (device: Device) => {
    if (session.sound === "computer" || device.sound === "blocked" || device.sound === "asking")
      return tool(device, "sound", "off", "mute", t("Bu cihaza ses gönder", "Send the sound to this device"));
    const label =
      device.sound === "on"
        ? t("Ses bu cihazda çalıyor. Göndermeyi durdur", "This device plays the sound. Stop sending it")
        : t("Cihaz sesi açabilir. Göndermeyi durdur", "The device may turn the sound on. Stop sending it");
    return tool(device, "sound", device.sound === "on" ? "on" : "idle", "speaker", label);
  };
  const microphoneTool = (device: Device) =>
    device.microphone === "on"
      ? tool(device, "microphone", "on", "mic", t("Mikrofonu kapat", "Turn the microphone off"))
      : tool(device, "microphone", "off", "micoff", t("Mikrofon olarak kullan", "Use as a microphone"));
  const handTool = (device: Device) =>
    device.control === "on"
      ? tool(device, "control", "on", "hand", t("Kontrolü kapat", "Stop control"))
      : tool(device, "control", "idle", "hand", t("Kontrole izin ver", "Allow control"));
  // Browsers open the microphone only in secure mode.
  const canSpeak = session.url.startsWith("https:");

  const detail = (device: Device) => {
    const now = [
      device.control === "on" && t("Kontrol ediyor", "In control"),
      device.microphone === "on" && t("Mikrofon açık", "Microphone on"),
    ].filter(Boolean);
    return now.join(" · ") || t("İzliyor", "Watching");
  };

  const lists: Record<Panel, () => Entry[]> = {
    devices: () =>
      connected.map((device) => ({
        ...device,
        mark: device.control === "on" || device.microphone === "on" ? "on active" : "on",
        detail: detail(device),
        button: deviceButton("disconnect", device, t("Kes", "Disconnect"), "cutoff"),
        tools:
          soundTool(device) +
          (canSpeak ? microphoneTool(device) : "") +
          (session.controllable ? handTool(device) : ""),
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
