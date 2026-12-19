import { describe, expect, it } from "vitest";

import { MESSAGE_LIMITS, STAGE_LABEL, messageProblems, previewOf, stageOf } from "./index.js";

const none = {
  sentAt: null,
  acceptedAt: null,
  deliveredAt: null,
  readAt: null,
  acknowledgedAt: null,
  failedAt: null,
};
const at = "2026-11-04T10:00:00.000Z";

describe("how far a delivery got", () => {
  it("is sent until something more is known", () => {
    expect(stageOf(none)).toBe("sent");
    expect(stageOf({ ...none, sentAt: at })).toBe("sent");
  });

  it("goes accepted, delivered, read, then confirmed, each beyond the last", () => {
    const sent = { ...none, sentAt: at };
    expect(stageOf({ ...sent, acceptedAt: at })).toBe("accepted");
    expect(stageOf({ ...sent, acceptedAt: at, deliveredAt: at })).toBe("delivered");
    expect(stageOf({ ...sent, acceptedAt: at, deliveredAt: at, readAt: at })).toBe("read");
    expect(
      stageOf({ ...sent, acceptedAt: at, deliveredAt: at, readAt: at, acknowledgedAt: at }),
    ).toBe("acknowledged");
  });

  it("does not call a delivery read just because the provider took it", () => {
    expect(stageOf({ ...none, sentAt: at, acceptedAt: at })).not.toBe("read");
    expect(stageOf({ ...none, sentAt: at, acceptedAt: at })).not.toBe("delivered");
  });

  it("is failed only when the provider never took it", () => {
    expect(stageOf({ ...none, sentAt: at, failedAt: at })).toBe("failed");
    expect(stageOf({ ...none, sentAt: at, acceptedAt: at, failedAt: at })).toBe("accepted");
  });

  it("has words for every stage", () => {
    for (const stage of [
      "failed",
      "sent",
      "accepted",
      "delivered",
      "read",
      "acknowledged",
    ] as const) {
      expect(STAGE_LABEL[stage]).not.toBe("");
    }
  });
});

describe("a message being written", () => {
  it("needs words, and a subject when it starts a conversation", () => {
    expect(messageProblems({ body: "  " })).toEqual(["Write the message."]);
    expect(messageProblems({ subject: " ", body: "Hello" })).toEqual([
      "Give the conversation a topic.",
    ]);
    expect(messageProblems({ subject: "Trip", body: "Hello" })).toEqual([]);
  });

  it("keeps to its limits", () => {
    expect(messageProblems({ subject: "x".repeat(MESSAGE_LIMITS.subject + 1), body: "a" })).toEqual(
      [`Keep the topic under ${MESSAGE_LIMITS.subject} characters.`],
    );
    expect(messageProblems({ body: "x".repeat(MESSAGE_LIMITS.body + 1) })).toEqual([
      `Keep the message under ${MESSAGE_LIMITS.body} characters.`,
    ]);
    expect(messageProblems({ body: "x".repeat(MESSAGE_LIMITS.body) })).toEqual([]);
  });
});

describe("the start of a message for a list", () => {
  it("is one line", () => {
    expect(previewOf("Hello\n\n  there \t friend")).toBe("Hello there friend");
  });

  it("is cut with an ellipsis when it is long, and not otherwise", () => {
    const long = "word ".repeat(100);
    const cut = previewOf(long);
    expect(cut.length).toBeLessThanOrEqual(MESSAGE_LIMITS.preview);
    expect(cut.endsWith("…")).toBe(true);
    expect(previewOf("short")).toBe("short");
  });
});
