/** UI language. Both translations sit side by side where the text is used. */
export type Lang = "tr" | "en";

// Follow the computer's language until one is chosen.
export let lang: Lang =
  (localStorage.getItem("lang") as Lang | null) ??
  (navigator.language.toLowerCase().startsWith("tr") ? "tr" : "en");

export function setLang(next: Lang) {
  lang = next;
  localStorage.setItem("lang", next);
}

export const t = (tr: string, en: string) => (lang === "en" ? en : tr);

/** "1 device", "2 devices"; Turkish adds no suffix after a number. */
export const deviceCount = (count: number) =>
  t(`${count} cihaz`, `${count} ${count === 1 ? "device" : "devices"}`);
