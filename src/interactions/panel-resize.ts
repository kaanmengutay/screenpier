import { followPointer } from "./drag";

/** Same limits as the clamp of `.sess.watching`, or dragging past them accumulates. */
const MIN_WIDTH = 204;
const MAX_SHARE = 0.55;

const STORAGE_KEY = "rail";
const root = document.documentElement;

/**
 * Width of the device panel; `null` is the default. The page is redrawn often, so
 * the value is kept on the root, not on the panel itself.
 */
function setWidth(width: number | null) {
  if (width === null) {
    root.style.removeProperty("--rail");
    localStorage.removeItem(STORAGE_KEY);
  } else {
    root.style.setProperty("--rail", `${width}px`);
    localStorage.setItem(STORAGE_KEY, String(width));
  }
}

/** Drag the left edge of the device panel to resize it, double-click to reset. */
export function setupPanelResize() {
  const saved = Number(localStorage.getItem(STORAGE_KEY));
  if (saved) setWidth(saved);

  document.addEventListener("pointerdown", (event) => {
    const panel = (event.target as Element).closest(".sizer")?.parentElement;
    if (!panel || event.button !== 0) return;
    event.preventDefault();
    const startWidth = panel.getBoundingClientRect().width;
    const max = panel.parentElement!.clientWidth * MAX_SHARE;
    root.classList.add("sizing");
    followPointer(
      ({ clientX }) => {
        if (clientX === event.clientX) return;
        const width = startWidth + event.clientX - clientX;
        setWidth(Math.round(Math.max(MIN_WIDTH, Math.min(max, width))));
      },
      () => root.classList.remove("sizing"),
    );
  });

  document.addEventListener("dblclick", (event) => {
    if ((event.target as Element).closest(".sizer")) setWidth(null);
  });
}
