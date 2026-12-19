import { describe, expect, it } from "vitest";

import { RECEIPT_LABEL, receiptState, reachedShare } from "./index.js";

const at = "2026-11-04T10:00:00.000Z";
const read = { readAt: at, readRevision: 1, acknowledgedAt: null, acknowledgedRevision: null };

describe("where a person stands on a notice", () => {
  it("waits until they have opened it", () => {
    expect(receiptState(null, 1, false)).toBe("waiting");
    expect(
      receiptState(
        { readAt: null, readRevision: null, acknowledgedAt: null, acknowledgedRevision: null },
        1,
        true,
      ),
    ).toBe("waiting");
  });

  it("has only waiting and read when nothing is asked", () => {
    expect(receiptState(read, 1, false)).toBe("read");
    expect(receiptState({ ...read, acknowledgedAt: at, acknowledgedRevision: 1 }, 1, false)).toBe(
      "read",
    );
  });

  it("is read, not confirmed, when it asks and they only opened it", () => {
    expect(receiptState(read, 1, true)).toBe("read");
  });

  it("is confirmed for the words as they are now", () => {
    expect(receiptState({ ...read, acknowledgedAt: at, acknowledgedRevision: 2 }, 2, true)).toBe(
      "acknowledged",
    );
  });

  it("asks again when the words changed after they confirmed", () => {
    expect(receiptState({ ...read, acknowledgedAt: at, acknowledgedRevision: 1 }, 2, true)).toBe(
      "earlier",
    );
  });

  it("has words for every state", () => {
    for (const state of ["waiting", "read", "acknowledged", "earlier"] as const) {
      expect(RECEIPT_LABEL[state]).not.toBe("");
    }
  });
});

describe("the share reached", () => {
  it("counts the opened ones when nothing is asked, and the confirmed ones when it is", () => {
    const tally = { target: 8, read: 6, acknowledged: 2 };
    expect(reachedShare(tally, false)).toBe(75);
    expect(reachedShare(tally, true)).toBe(25);
  });

  it("is nothing to speak of when nobody was addressed", () => {
    expect(reachedShare({ target: 0, read: 0, acknowledged: 0 }, true)).toBeNull();
  });

  it("rounds to a whole percent", () => {
    expect(reachedShare({ target: 3, read: 1, acknowledged: 0 }, false)).toBe(33);
  });
});
