/**
 * Everything the interface remembers. Change a field, then call `render()`;
 * nothing is redrawn on its own.
 */

import type { Device, PhoneBar, Right, Session, Settings, Source, Tab, Theme, Update } from "./types";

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

  /** A newer version of the app, or the search for one. */
  update: { phase: "idle" } as Update,

  // Choices kept in localStorage; see `save`.
  theme: (localStorage.getItem("theme") ?? "dark") as Theme,
  fps: localStorage.getItem("fps") === "60" ? 60 : 30,
  phoneBar: (localStorage.getItem("phoneBar") ?? "a") as PhoneBar,
  /** Minimize and close hide the window to the system tray. */
  toTray: localStorage.getItem("tray") !== "off",
  /** Look for new versions without being asked. */
  autoUpdate: localStorage.getItem("updates") !== "off",
};

type Saved = "theme" | "fps" | "phoneBar" | "tray" | "updates" | "version";

export const save = (key: Saved, value: string | number) =>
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
/** Devices watching any live session. */
export const watchingCount = () =>
  state.sessions
    .filter((session) => session.live)
    .reduce((sum, session) => sum + watching(session).length, 0);
/** A question about a device: whether it may watch, or have a right. */
export interface Question {
  device: Device;
  about: "watch" | Right;
}
const RIGHTS: Right[] = ["control", "microphone", "sound"];
export const pending = (session: Session): Question[] =>
  session.devices.flatMap((device): Question[] =>
    device.pending
      ? [{ device, about: "watch" }]
      : RIGHTS.filter((right) => device[right] === "asking").map((about) => ({ device, about })),
  );
export const controller = (session: Session) =>
  session.devices.find((device) => device.control === "on");

export const isMonitor = (sourceId: string) => sourceId.startsWith("monitor:");
