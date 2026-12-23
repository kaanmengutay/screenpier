/** Animations started from code. The rest are in `styles/motion.css`. */

/** The user asked the system for less motion. */
export const still = window.matchMedia("(prefers-reduced-motion: reduce)");
export const EASE = "cubic-bezier(.2,.7,.2,1)";
export const DURATION = 180;

export function animate(element: Element | null, frames: Keyframe[]) {
  if (still.matches) return;
  element?.animate(frames, { duration: DURATION, easing: EASE });
}
