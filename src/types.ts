/** Data exchanged with Rust. Field names match the structs in `src-tauri/src`. */

export type Kind = "monitor" | "window";

/** Something that can be shared: `capture::Source` in Rust. */
export interface Source {
  id: string;
  kind: Kind;
  name: string;
  detail: string;
  minimized: boolean;
}

/** What a device says it is; only a hint. `access::Form` in Rust. */
export type Form = "phone" | "tablet" | "computer" | "unknown";

/** What a device needs another permission for: `access::Right` in Rust. */
export type Right = "control" | "microphone" | "sound";

/** `access::Permission` in Rust. */
export type Permission = "off" | "asking" | "on";

/** `access::Hearing` in Rust. Ready: it may turn the sound on. */
export type Hearing = "blocked" | "asking" | "ready" | "on";

/** A watching device: `access::DeviceInfo` in Rust. */
export interface Device {
  id: number;
  form: Form;
  name: string;
  address: string;
  /** Pairing code shown on both screens. */
  code: string;
  /** Still waiting for approval. */
  pending: boolean;
  control: Permission;
  microphone: Permission;
  sound: Hearing;
}

/** One line of the connection history: `access::Entry` in Rust. */
export interface LogEntry {
  form: Form;
  name: string;
  address: string;
  kind: "connected" | "left" | "disconnected" | "blocked";
  /** Unix time, milliseconds. */
  at: number;
}

/** Where the sound of a session comes out: `audio::Output` in Rust. */
export type Sound = "computer" | "both" | "devices";

/** A running share: `sessions::SessionInfo` in Rust. */
export interface Session {
  id: number;
  source_id: string;
  title: string;
  url: string;
  qr_svg: string;
  devices: Device[];
  blocked: Device[];
  history: LogEntry[];
  /** Frames captured since the last query. */
  frames: number;
  /** `false` once the shared source is closed. */
  live: boolean;
  /** Devices can be allowed to control this source. */
  controllable: boolean;
  sound: Sound;
  /** `false` if a device asks to be the microphone and the driver for it is missing. */
  microphone_ready: boolean;
}

/** `sessions::Settings` in Rust. */
export interface Settings {
  secure: boolean;
  /** Missing if HTTPS could not be started. */
  fingerprint: string | null;
}

/** `update::UpdateInfo` in Rust. */
export interface UpdateInfo {
  version: string;
  notes: string;
}

export type Update =
  | { phase: "idle" | "checking" | "current" | "failed" }
  | { phase: "available"; info: UpdateInfo }
  | { phase: "downloading"; info: UpdateInfo; percent: number };

/** Menu in the side panel of a session. */
export type Panel = "devices" | "history" | "blocked";

/** A tab either shows a session or has no source picked yet. */
export interface Tab {
  id: number;
  kind: Kind;
  session: number | null;
  /** The second monitor guide is open. */
  guide?: boolean;
  /** A pinned tab sits at the start, small and without a close button. */
  pinned?: boolean;
  /** Menu that is open in the side panel. */
  panel?: Panel;
}

export type Theme = "dark" | "light" | "system";

/** Toolbar on the phone: pill, edge or top strip. */
export type PhoneBar = "a" | "b" | "c";
