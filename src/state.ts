/**
 * Everything the interface remembers. Change a field, then call `render()`;
 * nothing is redrawn on its own.
 */

import type { Device, PhoneBar, Session, Settings, Source, Tab, Theme } from "./types";

/** `state.active` of the home page. */
export const HOME = 0;
/** Id of the settings tab. */
export const SETTINGS = -1;

export const state = {
  version: "",

  tabs: [] as Tab[],
  /** Id of the open tab. */
  active: HOME,
  /** The large QR code is open over the page. */
  qrOpen: false,

  sessions: [] as Session[],
  sources: [] as Source[],
  /** State of the "Refresh list" button. */
  refreshing: "idle" as "idle" | "busy" | "done",

  /** Known while the settings tab is open. */
  settings: null as Settings | null,

  // Choices kept in localStorage; see `save`.
  theme: (localStorage.getItem("theme") ?? "dark") as Theme,
  fps: localStorage.getItem("fps") === "60" ? 60 : 30,
  phoneBar: (localStorage.getItem("phoneBar") ?? "a") as PhoneBar,
  /** Minimize and close hide the window to the system tray. */
  toTray: localStorage.getItem("tray") !== "off",
};

export const save = (key: "theme" | "fps" | "phoneBar" | "tray", value: string | number) =>
  localStorage.setItem(key, String(value));

let nextTab = 1;

/** Creates a tab without adding it to the strip. */
export const createTab = (tab: Partial<Tab> = {}): Tab => ({
  id: nextTab++,
  kind: "monitor",
  session: null,
  ...tab,
});

export const findTab = (id: number) => state.tabs.find((tab) => tab.id === id);
export const currentTab = () => findTab(state.active);
export const sessionOf = (tab: Tab | undefined) =>
  state.sessions.find((session) => session.id === tab?.session);

/** Approved, connected devices. */
export const watching = (session: Session): Device[] =>
  session.devices.filter((device) => !device.pending);
/** Devices waiting for approval. */
export const pending = (session: Session): Device[] =>
  session.devices.filter((device) => device.pending);

export const isMonitor = (sourceId: string) => sourceId.startsWith("monitor:");
