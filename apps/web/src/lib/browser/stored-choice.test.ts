import { describe, expect, it } from "vitest";

import { choiceOf } from "./stored-choice";

const VIEWS = ["table", "board"] as const;

describe("a remembered choice", () => {
  it("is what was kept when it is allowed", () => {
    expect(choiceOf("table", VIEWS, "board")).toBe("table");
    expect(choiceOf("board", VIEWS, "table")).toBe("board");
  });

  it("is the fallback when nothing was kept", () => {
    expect(choiceOf(null, VIEWS, "board")).toBe("board");
  });

  it("is the fallback when what was kept is no longer a choice", () => {
    expect(choiceOf("calendar", VIEWS, "board")).toBe("board");
    expect(choiceOf("", VIEWS, "table")).toBe("table");
  });
});
