/**
 * Slides the mark of the selected tab to its new place. The page is redrawn as a
 * whole, so the old place is measured before and the movement is played after.
 */

import { EASE, still } from "../motion";

const DURATION = 240;
/** Selectors of the tabs and of what they switch. */
const GROUPS = [
  { tabs: ".pmenu", content: ".pmenu ~ *" },
  { tabs: ".folders", content: ".panel > *" },
];

export const thumb = `<span class="thumb"></span>`;

type Place = { index: number; left: number; width: number };
/** The last change of each group, to go on with it when a redraw interrupts it. */
const changes = new Map<string, { at: number; direction: number }>();

function placeOf(tabs: string): Place | undefined {
  const mark = document.querySelector<HTMLElement>(`#page ${tabs} .thumb`);
  if (!mark) return undefined;
  const button = mark.parentElement!;
  const list = button.parentElement!;
  const box = mark.getBoundingClientRect();
  return {
    index: [...list.children].indexOf(button),
    left: box.left - list.getBoundingClientRect().left,
    width: box.width,
  };
}

export const tabPlaces = () => new Map(GROUPS.map(({ tabs }) => [tabs, placeOf(tabs)]));

export function slideTabs(before: ReturnType<typeof tabPlaces>) {
  if (still.matches) return;
  for (const { tabs, content } of GROUPS) {
    const old = before.get(tabs);
    const now = placeOf(tabs);
    if (!old || !now) continue;
    if (old.index !== now.index) {
      changes.set(tabs, { at: performance.now(), direction: Math.sign(now.index - old.index) });
    }
    const change = changes.get(tabs);
    const passed = change ? performance.now() - change.at : DURATION;
    if (!change || passed >= DURATION) continue;

    document.querySelector(`#page ${tabs} .thumb`)!.animate(
      [
        { translate: `${old.left - now.left}px 0`, width: `${old.width}px` },
        { translate: "0 0", width: `${now.width}px` },
      ],
      { duration: DURATION - passed, easing: EASE },
    );
    for (const part of document.querySelectorAll(`#page ${content}`)) {
      const appear = part.animate(
        [
          { opacity: 0, translate: `${change.direction * 10}px 0` },
          { opacity: 1, translate: "0 0" },
        ],
        { duration: DURATION, easing: EASE },
      );
      appear.currentTime = passed;
    }
  }
}
