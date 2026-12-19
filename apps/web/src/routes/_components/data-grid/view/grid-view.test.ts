import { describe, expect, it } from "vitest";

import {
  EMPTY_VIEW,
  canMove,
  hiddenColumns,
  hideColumn,
  idsBetween,
  isDefaultView,
  moveColumn,
  moveFocus,
  moveForKey,
  parseView,
  resetWidth,
  setWidth,
  showColumn,
  startsTyping,
  trackTemplate,
  visibleColumns,
  widthOf,
  type ColumnSpec,
} from "./grid-view";

const COLUMNS: ColumnSpec[] = [
  { id: "name", width: 240, primary: true },
  { id: "admission", width: 120 },
  { id: "class", width: 130 },
  { id: "gender", width: 90 },
  { id: "phone", width: 140 },
];

const ids = (columns: readonly ColumnSpec[]) => columns.map((column) => column.id);

describe("which columns show", () => {
  it("shows every column in the order they were declared", () => {
    expect(ids(visibleColumns(COLUMNS, EMPTY_VIEW))).toEqual([
      "name",
      "admission",
      "class",
      "gender",
      "phone",
    ]);
  });

  it("drops hidden columns but never the name", () => {
    const view = { ...EMPTY_VIEW, hidden: ["class", "name"] };
    expect(ids(visibleColumns(COLUMNS, view))).toEqual(["name", "admission", "gender", "phone"]);
    expect(ids(hiddenColumns(COLUMNS, view))).toEqual(["class"]);
  });

  it("hides and shows again, the shown column going to the end", () => {
    const hidden = hideColumn(EMPTY_VIEW, "class");
    expect(hideColumn(hidden, "class")).toBe(hidden);
    const back = showColumn(COLUMNS, hidden, "class");
    expect(ids(visibleColumns(COLUMNS, back))).toEqual([
      "name",
      "admission",
      "gender",
      "phone",
      "class",
    ]);
    expect(showColumn(COLUMNS, back, "class")).toBe(back);
  });
});

describe("moving a column", () => {
  it("moves one place either way and remembers the whole order", () => {
    const right = moveColumn(COLUMNS, EMPTY_VIEW, "admission", 1);
    expect(ids(visibleColumns(COLUMNS, right))).toEqual([
      "name",
      "class",
      "admission",
      "gender",
      "phone",
    ]);
    const left = moveColumn(COLUMNS, right, "phone", -1);
    expect(ids(visibleColumns(COLUMNS, left))).toEqual([
      "name",
      "class",
      "admission",
      "phone",
      "gender",
    ]);
  });

  it("keeps the name first and stops at the ends", () => {
    expect(canMove(COLUMNS, EMPTY_VIEW, "name", 1)).toBe(false);
    expect(canMove(COLUMNS, EMPTY_VIEW, "admission", -1)).toBe(false);
    expect(canMove(COLUMNS, EMPTY_VIEW, "phone", 1)).toBe(false);
    expect(canMove(COLUMNS, EMPTY_VIEW, "gender", -1)).toBe(true);
    expect(moveColumn(COLUMNS, EMPTY_VIEW, "admission", -1)).toBe(EMPTY_VIEW);
  });

  it("moves among the shown columns, stepping over hidden ones", () => {
    const view = hideColumn(EMPTY_VIEW, "class");
    const moved = moveColumn(COLUMNS, view, "admission", 1);
    expect(ids(visibleColumns(COLUMNS, moved))).toEqual(["name", "gender", "admission", "phone"]);
  });
});

describe("widths", () => {
  it("starts at the declared width and clamps what is dragged", () => {
    expect(widthOf(COLUMNS[1]!, EMPTY_VIEW)).toBe(120);
    expect(widthOf(COLUMNS[1]!, setWidth(EMPTY_VIEW, "admission", 10))).toBe(56);
    expect(widthOf(COLUMNS[1]!, setWidth(EMPTY_VIEW, "admission", 5000))).toBe(640);
    expect(widthOf(COLUMNS[1]!, setWidth(EMPTY_VIEW, "admission", 200.4))).toBe(200);
  });

  it("gives a column its own width back", () => {
    const wide = setWidth(EMPTY_VIEW, "admission", 300);
    expect(widthOf(COLUMNS[1]!, resetWidth(wide, "admission"))).toBe(120);
  });

  it("ends with a column that takes the room left", () => {
    const shown = visibleColumns(COLUMNS, EMPTY_VIEW);
    expect(trackTemplate(shown, EMPTY_VIEW, true)).toBe(
      "28px 240px 120px 130px 90px 140px minmax(48px, 1fr)",
    );
    expect(trackTemplate(shown, EMPTY_VIEW, false).startsWith("240px")).toBe(true);
  });
});

describe("a saved arrangement", () => {
  it("reads what it wrote and nothing else", () => {
    const view = parseView(
      JSON.stringify({
        order: ["gender", 4],
        hidden: ["class"],
        widths: { class: 9999, x: "wide" },
      }),
    );
    expect(view).toEqual({ order: ["gender"], hidden: ["class"], widths: { class: 640 } });
  });

  it("falls back to the plain arrangement for anything unreadable", () => {
    expect(parseView(null)).toBe(EMPTY_VIEW);
    expect(parseView("{oops")).toBe(EMPTY_VIEW);
    expect(parseView("[1]").order).toEqual([]);
    expect(isDefaultView(parseView("null"))).toBe(true);
    expect(isDefaultView(hideColumn(EMPTY_VIEW, "x"))).toBe(false);
  });
});

describe("moving the keyboard", () => {
  it("steps and stops at the edges", () => {
    expect(moveFocus({ row: 0, col: 0 }, "up", 5, 4)).toEqual({ row: 0, col: 0 });
    expect(moveFocus({ row: 4, col: 3 }, "down", 5, 4)).toEqual({ row: 4, col: 3 });
    expect(moveFocus({ row: 2, col: 1 }, "right", 5, 4)).toEqual({ row: 2, col: 2 });
    expect(moveFocus({ row: 2, col: 0 }, "left", 5, 4)).toEqual({ row: 2, col: 0 });
  });

  it("wraps Tab to the next and previous row", () => {
    expect(moveFocus({ row: 1, col: 3 }, "next", 5, 4)).toEqual({ row: 2, col: 0 });
    expect(moveFocus({ row: 4, col: 3 }, "next", 5, 4)).toEqual({ row: 4, col: 3 });
    expect(moveFocus({ row: 2, col: 0 }, "previous", 5, 4)).toEqual({ row: 1, col: 3 });
    expect(moveFocus({ row: 0, col: 0 }, "previous", 5, 4)).toEqual({ row: 0, col: 0 });
  });

  it("jumps to the ends and by pages", () => {
    expect(moveFocus({ row: 2, col: 2 }, "start", 30, 4)).toEqual({ row: 2, col: 0 });
    expect(moveFocus({ row: 2, col: 2 }, "end", 30, 4)).toEqual({ row: 2, col: 3 });
    expect(moveFocus({ row: 2, col: 2 }, "bottom", 30, 4)).toEqual({ row: 29, col: 2 });
    expect(moveFocus({ row: 2, col: 2 }, "pageDown", 30, 4)).toEqual({ row: 12, col: 2 });
    expect(moveFocus({ row: 2, col: 2 }, "pageUp", 30, 4)).toEqual({ row: 0, col: 2 });
  });

  it("copes with an empty grid and a position off the grid", () => {
    expect(moveFocus({ row: 0, col: 0 }, "down", 0, 3)).toEqual({ row: 0, col: 0 });
    expect(moveFocus({ row: 9, col: 9 }, "up", 3, 3)).toEqual({ row: 1, col: 2 });
  });

  it("maps keys to moves", () => {
    expect(moveForKey("ArrowDown", false, false)).toBe("down");
    expect(moveForKey("ArrowDown", false, true)).toBe("bottom");
    expect(moveForKey("Tab", true, false)).toBe("previous");
    expect(moveForKey("Home", false, false)).toBe("start");
    expect(moveForKey("a", false, false)).toBeNull();
  });
});

describe("rows between two clicks", () => {
  const rows = ["a", "b", "c", "d", "e"];
  it("includes both ends, whichever is higher", () => {
    expect(idsBetween(rows, "b", "d")).toEqual(["b", "c", "d"]);
    expect(idsBetween(rows, "d", "b")).toEqual(["b", "c", "d"]);
    expect(idsBetween(rows, "c", "c")).toEqual(["c"]);
  });
  it("falls back to the clicked row when the first is gone", () => {
    expect(idsBetween(rows, "z", "c")).toEqual(["c"]);
    expect(idsBetween(rows, "a", "z")).toEqual([]);
  });
});

describe("typing into a cell", () => {
  it("starts on a plain character only", () => {
    expect(startsTyping("a", false, false, false)).toBe(true);
    expect(startsTyping("a", false, true, false)).toBe(false);
    expect(startsTyping("Enter", false, false, false)).toBe(false);
    expect(startsTyping(" ", false, false, false)).toBe(false);
  });
});

describe("a locked column", () => {
  const WITH_ACTIONS: ColumnSpec[] = [
    { id: "email", width: 240, primary: true },
    { id: "role", width: 140 },
    { id: "actions", width: 80, locked: true },
  ];
  const hiddenActions = hideColumn(hideColumn(EMPTY_VIEW, "actions"), "role");

  it("stays on show even if an old saved arrangement hid it", () => {
    expect(ids(visibleColumns(WITH_ACTIONS, hiddenActions))).toEqual(["email", "actions"]);
  });

  it("is never offered back, since it was never gone", () => {
    expect(ids(hiddenColumns(WITH_ACTIONS, hiddenActions))).toEqual(["role"]);
  });

  it("cannot be moved, and nothing is moved over it", () => {
    const columns: ColumnSpec[] = [
      { id: "email", width: 240, primary: true },
      { id: "role", width: 140 },
      { id: "expires", width: 120 },
      { id: "actions", width: 80, locked: true },
    ];
    expect(canMove(columns, EMPTY_VIEW, "actions", -1)).toBe(false);
    expect(canMove(columns, EMPTY_VIEW, "expires", 1)).toBe(false);
    expect(canMove(columns, EMPTY_VIEW, "expires", -1)).toBe(true);
    expect(ids(visibleColumns(columns, moveColumn(columns, EMPTY_VIEW, "expires", -1)))).toEqual([
      "email",
      "expires",
      "role",
      "actions",
    ]);
  });
});
