/** Tells a drag from a click. HTML5 dragging is off because Tauri handles native drops. */

const THRESHOLD_PX = 5;

export interface GestureHandlers {
  onDrag: () => void;
  onClick?: (event: PointerEvent) => void;
}

/** Follows a primary-button press until it becomes a drag or a click. */
export function trackPress(down: PointerEvent, { onDrag, onClick }: GestureHandlers): void {
  if (down.button !== 0) return;
  const controller = new AbortController();
  const options = { signal: controller.signal };

  window.addEventListener(
    "pointermove",
    (move) => {
      if ((move.buttons & 1) === 0) {
        controller.abort();
      } else if (
        Math.hypot(move.clientX - down.clientX, move.clientY - down.clientY) >= THRESHOLD_PX
      ) {
        controller.abort();
        onDrag();
      }
    },
    options,
  );
  window.addEventListener(
    "pointerup",
    (up) => {
      controller.abort();
      onClick?.(up);
    },
    options,
  );
  window.addEventListener("pointercancel", () => controller.abort(), options);
}
