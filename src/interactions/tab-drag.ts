import { freezeTabs } from "../components/tab-strip";
import { $ } from "../dom";
import { go, invalidate } from "../render";
import { state } from "../state";
import { followPointer } from "./drag";

/** Smaller movements count as a click. */
const DRAG_STARTS_AT = 5;

/** Drag a tab to reorder it. The home tab always stays first. */
export const setupTabDrag = () => $("#tabs").addEventListener("pointerdown", startDrag);

function startDrag(event: PointerEvent) {
  const target = event.target as Element;
  const tab = target.closest<HTMLElement>("[data-tab]");
  if (event.button !== 0 || !tab || target.closest(".x")) return;

  // Pinned and unpinned tabs are reordered among themselves.
  const isPinned = (element: HTMLElement) => element.classList.contains("pinned");
  const elements = [...document.querySelectorAll<HTMLElement>("#tabs [data-tab]")].filter(
    (element) => isPinned(element) === isPinned(tab),
  );
  const from = elements.indexOf(tab);
  if (from < 0 || elements.length < 2) return;

  const id = Number(tab.dataset.tab);
  const boxes = elements.map((element) => element.getBoundingClientRect());
  const own = boxes[from];
  const min = boxes[0].left - own.left;
  const max = boxes[boxes.length - 1].right - own.right;
  let dragging = false;
  let to = from;

  const move = ({ clientX }: PointerEvent) => {
    const distance = clientX - event.clientX;
    if (!dragging && Math.abs(distance) < DRAG_STARTS_AT) return;
    if (!dragging) {
      dragging = true;
      freezeTabs(true);
      $("#tabs").classList.add("sorting");
      tab.classList.add("dragging");
    }
    const x = Math.min(max, Math.max(min, distance));
    tab.style.transform = `translateX(${x}px)`;

    // Two tabs swap when an edge passes the middle of the neighbour.
    to = from;
    boxes.forEach((box, index) => {
      const middle = box.left + box.width / 2;
      if (index < from && own.left + x < middle) to = Math.min(to, index);
      if (index > from && own.right + x > middle) to = Math.max(to, index);
    });
    elements.forEach((element, index) => {
      if (index === from) return;
      const movesRight = index < from && index >= to;
      const movesLeft = index > from && index <= to;
      const shift = movesRight ? own.width : movesLeft ? -own.width : 0;
      element.style.transform = `translateX(${shift}px)`;
    });
  };

  const end = () => {
    if (!dragging) return;
    freezeTabs(false);
    swallowNextClick();

    const index = state.tabs.findIndex((tab) => tab.id === id);
    const first = index - from;
    if (index >= 0) state.tabs.splice(first + to, 0, ...state.tabs.splice(index, 1));
    $("#tabs").classList.remove("sorting");
    tab.classList.remove("dragging");
    for (const element of elements) element.style.transform = "";
    // The strip was not redrawn during the drag.
    invalidate();
    go(id);
  };

  followPointer(move, end);
}

/** The browser sends a click after the release; it must not open the tab below. */
function swallowNextClick() {
  const swallow = (event: Event) => event.stopPropagation();
  window.addEventListener("click", swallow, true);
  setTimeout(() => window.removeEventListener("click", swallow, true));
}
