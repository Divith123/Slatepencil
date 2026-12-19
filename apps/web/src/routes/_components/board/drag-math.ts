/**
 * The arithmetic of carrying a card, apart from the browser, so each rule can be tried on its own.
 */

/** How far a mouse must move with the button down before it is a drag and not a click. */
export const DRAG_DISTANCE = 5;
/** How long a finger must rest on a card before it is picked up, so a swipe still scrolls. */
export const HOLD_MS = 220;
/** How far a finger may wander while it waits before the touch is taken to be a scroll. */
export const HOLD_SLOP = 8;
/** How close to an edge of the board, in pixels, the page starts to scroll by itself. */
export const EDGE = 56;
/** The most the board scrolls in one frame. */
export const MAX_SCROLL = 18;

const distance = (dx: number, dy: number) => Math.hypot(dx, dy);

/** Whether a mouse has moved far enough to start a drag. */
export const startsDrag = (dx: number, dy: number): boolean => distance(dx, dy) >= DRAG_DISTANCE;

/** Whether a finger has moved too far, while waiting, to be picking the card up. */
export const wandered = (dx: number, dy: number): boolean => distance(dx, dy) > HOLD_SLOP;

/**
 * How far to scroll this frame for a pointer at `position` along an area from `start` to `end`:
 * nothing in the middle, faster the nearer the edge, negative towards the start. A pointer past
 * the edge scrolls at full speed.
 */
export function edgeSpeed(position: number, start: number, end: number): number {
  if (end - start < EDGE * 2) return 0;
  if (position < start + EDGE) {
    return -Math.min(MAX_SCROLL, Math.round(((start + EDGE - position) / EDGE) * MAX_SCROLL));
  }
  if (position > end - EDGE) {
    return Math.min(MAX_SCROLL, Math.round(((position - (end - EDGE)) / EDGE) * MAX_SCROLL));
  }
  return 0;
}

/**
 * Where the carried copy is drawn: its top-left corner, so that it stays under the pointer at the
 * spot where the card was grabbed.
 */
export const floatingAt = (
  pointer: { x: number; y: number },
  grabbed: { x: number; y: number },
): { left: number; top: number } => ({ left: pointer.x - grabbed.x, top: pointer.y - grabbed.y });
