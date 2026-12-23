import type { Form } from "./types";

/** Small helpers for building and finding HTML. */

export const $ = <T extends HTMLElement = HTMLElement>(selector: string) =>
  document.querySelector<T>(selector)!;

const ENTITIES: Record<string, string> = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
};

/**
 * Makes text safe inside HTML. Window titles, device names and addresses come
 * from outside; always write them through this.
 */
export const esc = (text: string) => text.replace(/[&<>"]/g, (char) => ENTITIES[char]);

/** An icon from the `<symbol>` list in index.html. */
export const icon = (name: string) =>
  `<svg class="ic" aria-hidden="true"><use href="#${name}"/></svg>`;

/** Icon for a phone, tablet or computer. */
export const deviceIcon = (form: Form) =>
  icon({ phone: "device", tablet: "tablet", computer: "monitor", unknown: "device" }[form]);

export const wait = (ms: number) =>
  new Promise<void>((resolve) => window.setTimeout(resolve, ms));
