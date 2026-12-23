/** Follows the pointer until the button is released or the drag is cancelled. */
export function followPointer(move: (event: PointerEvent) => void, end: () => void) {
  const finish = () => {
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", finish);
    window.removeEventListener("pointercancel", finish);
    end();
  };
  window.addEventListener("pointermove", move);
  window.addEventListener("pointerup", finish);
  window.addEventListener("pointercancel", finish);
}
