import { useCallback, useEffect, useRef, useState, type PointerEvent, type RefObject } from "react";

import { HOLD_MS, edgeSpeed, floatingAt, startsDrag, wandered } from "./drag-math";

/** A card being carried, where it is and what it is over. */
export interface Carry {
  id: string;
  from: string;
  left: number;
  top: number;
  width: number;
  height: number;
  /** The column under the pointer, if any. */
  over: string | null;
  /** Why the card may not be dropped there, when it may not. */
  refusal: string | null;
}

interface Gesture {
  id: string;
  from: string;
  pointerId: number;
  touch: boolean;
  startX: number;
  startY: number;
  grabX: number;
  grabY: number;
  width: number;
  height: number;
  x: number;
  y: number;
  carrying: boolean;
  timer: ReturnType<typeof setTimeout> | null;
}

const COLUMN = "[data-board-column]";

function columnAt(x: number, y: number): string | null {
  for (const element of document.elementsFromPoint(x, y)) {
    const found = element.closest(COLUMN);
    if (found) return found.getAttribute("data-board-column");
  }
  return null;
}

/**
 * Picks a card up with the mouse, a finger or a pen, carries it over the columns and puts it down.
 * A mouse picks a card up after a few pixels; a finger after a short rest, so a swipe still scrolls
 * the board. The board scrolls by itself when a card is held near its edge. Escape puts the card
 * back. The hook only reports; the caller decides whether a column accepts a card (`canDrop`
 * answers `null` for yes, or the reason for no) and what dropping means (`onDrop`).
 */
export function useBoardDrag({
  rootRef,
  canDrop,
  onDrop,
}: {
  rootRef: RefObject<HTMLElement | null>;
  canDrop: (id: string, from: string, to: string) => string | null;
  onDrop: (id: string, from: string, to: string) => void;
}) {
  const [carry, setCarry] = useState<Carry | null>(null);
  const gesture = useRef<Gesture | null>(null);
  const frame = useRef<number | null>(null);
  const justCarried = useRef(false);
  const stop = useRef<() => void>(() => undefined);
  // The latest callbacks, so the window listeners need not be set up again when they change.
  const live = useRef({ canDrop, onDrop });
  useEffect(() => {
    live.current = { canDrop, onDrop };
  });

  const look = useCallback((): Carry | null => {
    const held = gesture.current;
    if (!held?.carrying) return null;
    const over = columnAt(held.x, held.y);
    const refusal =
      over !== null && over !== held.from ? live.current.canDrop(held.id, held.from, over) : null;
    return {
      id: held.id,
      from: held.from,
      ...floatingAt({ x: held.x, y: held.y }, { x: held.grabX, y: held.grabY }),
      width: held.width,
      height: held.height,
      over,
      refusal,
    };
  }, []);

  const finish = useCallback(
    (drop: boolean) => {
      const held = gesture.current;
      if (!held) return;
      const landed = drop && held.carrying ? look() : null;
      if (held.carrying) {
        // The click that ends a drag must not open the card it was dropped from.
        justCarried.current = true;
        setTimeout(() => {
          justCarried.current = false;
        }, 0);
      }
      stop.current();
      gesture.current = null;
      setCarry(null);
      if (
        landed &&
        landed.over !== null &&
        landed.over !== landed.from &&
        landed.refusal === null
      ) {
        live.current.onDrop(landed.id, landed.from, landed.over);
      }
    },
    [look],
  );

  const key = useCallback(
    (next: KeyboardEvent) => {
      if (next.key === "Escape") finish(false);
    },
    [finish],
  );

  const begin = useCallback(() => {
    const held = gesture.current;
    if (!held || held.carrying) return;
    held.carrying = true;
    document.body.style.cursor = "grabbing";
    setCarry(look());

    // Each frame: scroll if the card is near an edge, then see what it is over now.
    function step() {
      const now = gesture.current;
      if (!now?.carrying) return;
      const root = rootRef.current;
      if (root) {
        const box = root.getBoundingClientRect();
        root.scrollLeft += edgeSpeed(now.x, box.left, box.right);
        const body = document
          .elementsFromPoint(now.x, now.y)
          .find((element) => element.matches("[data-column-body]"));
        if (body) {
          const area = body.getBoundingClientRect();
          body.scrollTop += edgeSpeed(now.y, area.top, area.bottom);
        }
      }
      const next = look();
      setCarry((before) =>
        before &&
        next &&
        before.left === next.left &&
        before.top === next.top &&
        before.over === next.over &&
        before.refusal === next.refusal
          ? before
          : next,
      );
      frame.current = requestAnimationFrame(step);
    }
    frame.current = requestAnimationFrame(step);
  }, [look, rootRef]);

  const grab = useCallback(
    (id: string, from: string) => ({
      onPointerDown: (event: PointerEvent<HTMLElement>) => {
        if (gesture.current) return;
        if (!event.isPrimary || (event.pointerType === "mouse" && event.button !== 0)) return;
        if ((event.target as HTMLElement).closest("[data-no-drag]")) return;

        const box = event.currentTarget.getBoundingClientRect();
        const held: Gesture = {
          id,
          from,
          pointerId: event.pointerId,
          touch: event.pointerType !== "mouse",
          startX: event.clientX,
          startY: event.clientY,
          grabX: event.clientX - box.left,
          grabY: event.clientY - box.top,
          width: box.width,
          height: box.height,
          x: event.clientX,
          y: event.clientY,
          carrying: false,
          timer: null,
        };
        gesture.current = held;
        if (held.touch) held.timer = setTimeout(begin, HOLD_MS);

        const move = (next: globalThis.PointerEvent) => {
          if (next.pointerId !== held.pointerId) return;
          held.x = next.clientX;
          held.y = next.clientY;
          if (held.carrying) return;
          const dx = next.clientX - held.startX;
          const dy = next.clientY - held.startY;
          if (held.touch) {
            // A finger that moves before the card is picked up is scrolling the board.
            if (wandered(dx, dy)) finish(false);
          } else if (startsDrag(dx, dy)) {
            begin();
          }
        };
        const up = (next: globalThis.PointerEvent) => {
          if (next.pointerId === held.pointerId) finish(true);
        };
        const cancel = (next: globalThis.PointerEvent) => {
          if (next.pointerId === held.pointerId) finish(false);
        };
        // Once a card is carried, the page must not scroll under the finger.
        const hold = (next: TouchEvent) => {
          if (held.carrying && next.cancelable) next.preventDefault();
        };
        const menu = (next: Event) => {
          if (held.touch) next.preventDefault();
        };

        window.addEventListener("pointermove", move);
        window.addEventListener("pointerup", up);
        window.addEventListener("pointercancel", cancel);
        window.addEventListener("keydown", key);
        window.addEventListener("touchmove", hold, { passive: false });
        window.addEventListener("contextmenu", menu);
        stop.current = () => {
          window.removeEventListener("pointermove", move);
          window.removeEventListener("pointerup", up);
          window.removeEventListener("pointercancel", cancel);
          window.removeEventListener("keydown", key);
          window.removeEventListener("touchmove", hold);
          window.removeEventListener("contextmenu", menu);
          if (held.timer) clearTimeout(held.timer);
          if (frame.current !== null) cancelAnimationFrame(frame.current);
          frame.current = null;
          document.body.style.cursor = "";
        };
      },
      /** Put on the card as well: the click that follows a drop is not a request to open it. */
      onClickCapture: (event: { preventDefault: () => void; stopPropagation: () => void }) => {
        if (!justCarried.current) return;
        event.preventDefault();
        event.stopPropagation();
      },
    }),
    [begin, finish, key],
  );

  useEffect(
    () => () => {
      stop.current();
    },
    [],
  );

  return { carry, grab };
}
