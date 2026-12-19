import { describe, expect, it } from "vitest";
import { REQUEST_TYPES, isOpen, isOverdue, requestLabel, serviceDaysOf } from "./requests.js";

describe("requests", () => {
  it("number themselves the way people quote them", () => {
    expect(requestLabel(7)).toBe("REQ-0007");
    expect(requestLabel(12345)).toBe("REQ-12345");
  });

  it("give an urgent request half the time, never less than a day", () => {
    expect(serviceDaysOf("certificate", "normal")).toBe(5);
    expect(serviceDaysOf("certificate", "urgent")).toBe(2);
    expect(serviceDaysOf("leave", "urgent")).toBe(1);
  });

  it("are overdue only while still open and past the due day", () => {
    expect(isOverdue({ status: "open", dueOn: "2026-11-01" }, "2026-11-02")).toBe(true);
    expect(isOverdue({ status: "in-progress", dueOn: "2026-11-02" }, "2026-11-02")).toBe(false);
    expect(isOverdue({ status: "resolved", dueOn: "2026-11-01" }, "2026-11-09")).toBe(false);
    expect(isOpen("withdrawn")).toBe(false);
  });

  it("keep complaints confidential and leave about a student, on days", () => {
    expect(REQUEST_TYPES.complaint.confidential).toBe(true);
    expect(Object.values(REQUEST_TYPES).filter((type) => type.confidential)).toHaveLength(1);
    expect(REQUEST_TYPES.leave).toMatchObject({ needsStudent: true, needsDates: true });
  });
});
