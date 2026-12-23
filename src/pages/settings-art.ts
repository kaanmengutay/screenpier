/** Small previews drawn for the settings page. */

import type { PhoneBar, Theme } from "../types";

/** The app window in the given theme; "system" is half dark, half light. */
export function themeArt(value: Theme) {
  const bar = (x: number, y: number, w: number, h: number, o = 1) =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${h / 2}" fill="var(--m-ink)" opacity="${o}"/>`;
  const box = (x: number, fill: string) =>
    `<rect x="${x}" y="59" width="72" height="60" rx="5" fill="${fill}"/>`;
  const drawing = `
    <svg viewBox="0 0 180 112" preserveAspectRatio="xMidYMid slice">
      <path fill="var(--m-strip)" d="M0 0h180v20H0z"/>
      <rect x="24" y="5" width="50" height="20" rx="5" fill="var(--m-sel)"/>
      <path fill="var(--m-sel)" d="M0 18h180v3H0z"/>
      <path fill="var(--m-page)" d="M0 21h180v91H0z"/>
      ${bar(9, 7, 8, 7, 0.55)}${bar(31, 10, 26, 3, 0.8)}
      ${bar(14, 33, 66, 6)}${bar(14, 45, 42, 4, 0.4)}
      ${box(14, "var(--beam)")}${box(94, "var(--m-box)")}
    </svg>`;
  const mock = (kind: string) => `<span class="mock ${kind}">${drawing}</span>`;
  if (value === "system") return mock("") + mock("light half");
  return mock(value === "light" ? "light" : "");
}

/** A phone held sideways with the given toolbar. */
export function phoneArt(style: PhoneBar) {
  const rect = (x: number, y: number, w: number, h: number, r: number, fill: string) =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}"/>`;
  const dots = (at: (n: number) => [number, number]) =>
    [0, 1, 2, 3].map((n) => rect(...at(n), 6, 6, 2, "#fff")).join("");
  const toolbar = {
    a: rect(68, 69, 59, 15, 7.5, "var(--beam)") + dots((n) => [75 + 13 * n, 73.5]),
    b: rect(177, 16, 14, 58, 7, "var(--beam)") + dots((n) => [181, 22 + 13.3 * n]),
    c: '<path d="M0 0h195v17H0z" fill="var(--beam)"/>' + rect(16, 7, 30, 3.5, 1.7, "#fff") + dots((n) => [128 + 14 * n, 5.5]),
  }[style];
  const picture =
    '<path fill="#1d2f66" d="M17.5 0h160v90h-160z"/>' +
    rect(36, 22, 66, 42, 3, "#e9ecf5") + rect(43, 30, 34, 4, 2, "#9aa3bd") +
    rect(43, 39, 48, 3, 1.5, "#c3c9da") + rect(43, 46, 42, 3, 1.5, "#c3c9da") +
    rect(92, 32, 62, 35, 3, "#10131f") +
    '<path fill="#3f538f" d="M100 60v-9h9v9zM114 60V44h9v16zM128 60v-12h9v12zM142 60V40h6v20z"/><circle cx="8" cy="45" r="2.5" fill="#2a2a30"/>';
  return `<span class="handset"><svg viewBox="0 0 195 90">${picture}${toolbar}</svg></span>`;
}
