import { describe, expect, it } from "vitest";

import {
  DRAG_DISTANCE,
  EDGE,
  HOLD_SLOP,
  MAX_SCROLL,
  edgeSpeed,
  floatingAt,
  startsDrag,
  wandered,
} from "./drag-math";

describe("starting a drag with a mouse", () => {
  it("needs a few pixels of movement, in any direction", () => {
    expect(startsDrag(0, 0)).toBe(false);
    expect(startsDrag(DRAG_DISTANCE - 1, 0)).toBe(false);
    expect(startsDrag(DRAG_DISTANCE, 0)).toBe(true);
    expect(startsDrag(0, -DRAG_DISTANCE)).toBe(true);
    expect(startsDrag(3, 4)).toBe(true);
  });
});

describe("a finger waiting to pick a card up", () => {
  it("may tremble a little", () => {
    expect(wandered(HOLD_SLOP, 0)).toBe(false);
    expect(wandered(3, 3)).toBe(false);
  });

  it("is scrolling once it has moved on", () => {
    expect(wandered(HOLD_SLOP + 1, 0)).toBe(true);
    expect(wandered(0, -20)).toBe(true);
  });
});

describe("scrolling at the edge of the board", () => {
  it("does nothing in the middle", () => {
    expect(edgeSpeed(500, 0, 1000)).toBe(0);
    expect(edgeSpeed(EDGE, 0, 1000)).toBe(0);
    expect(edgeSpeed(1000 - EDGE, 0, 1000)).toBe(0);
  });

  it("scrolls towards the start near the start, and towards the end near the end", () => {
    expect(edgeSpeed(EDGE - 10, 0, 1000)).toBeLessThan(0);
    expect(edgeSpeed(1000 - EDGE + 10, 0, 1000)).toBeGreaterThan(0);
  });

  it("goes faster the nearer the edge", () => {
    expect(Math.abs(edgeSpeed(5, 0, 1000))).toBeGreaterThan(Math.abs(edgeSpeed(40, 0, 1000)));
    expect(edgeSpeed(995, 0, 1000)).toBeGreaterThan(edgeSpeed(960, 0, 1000));
  });

  it("never goes faster than the limit, even past the edge", () => {
    expect(edgeSpeed(-500, 0, 1000)).toBe(-MAX_SCROLL);
    expect(edgeSpeed(5000, 0, 1000)).toBe(MAX_SCROLL);
  });

  it("works from an area that does not start at zero", () => {
    expect(edgeSpeed(210, 200, 1200)).toBeLessThan(0);
    expect(edgeSpeed(700, 200, 1200)).toBe(0);
  });

  it("does not scroll an area too small to have a middle", () => {
    expect(edgeSpeed(10, 0, EDGE * 2 - 1)).toBe(0);
  });
});

describe("where the carried copy is drawn", () => {
  it("keeps the spot that was grabbed under the pointer", () => {
    expect(floatingAt({ x: 300, y: 200 }, { x: 40, y: 12 })).toEqual({ left: 260, top: 188 });
  });
});
