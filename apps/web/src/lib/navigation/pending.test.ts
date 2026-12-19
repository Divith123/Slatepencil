import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import {
  beginNavigation,
  clickedHref,
  endNavigation,
  getNavigationTarget,
  type LinkClick,
} from "./pending";

describe("pending navigation", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    endNavigation();
  });

  afterEach(() => {
    endNavigation();
    vi.useRealTimers();
  });

  it("remembers where a click is headed until the address changes", () => {
    beginNavigation("/students", "/dashboard");
    expect(getNavigationTarget()).toBe("/students");
    endNavigation();
    expect(getNavigationTarget()).toBeNull();
  });

  it("compares by path, so a query string or hash does not make a new page", () => {
    beginNavigation("/students?open=abc", "/dashboard");
    expect(getNavigationTarget()).toBe("/students");
    beginNavigation("/students#top", "/dashboard");
    expect(getNavigationTarget()).toBe("/students");
  });

  it("ignores a click on the page that is already on screen", () => {
    beginNavigation("/students", "/students");
    expect(getNavigationTarget()).toBeNull();
    beginNavigation("/students?open=abc", "/students");
    expect(getNavigationTarget()).toBeNull();
  });

  it("ignores addresses outside the app", () => {
    beginNavigation("https://example.com/students", "/dashboard");
    expect(getNavigationTarget()).toBeNull();
  });

  it("gives up on a navigation that never arrives, so the page is not left waiting", () => {
    beginNavigation("/fees", "/dashboard");
    vi.advanceTimersByTime(5999);
    expect(getNavigationTarget()).toBe("/fees");
    vi.advanceTimersByTime(2);
    expect(getNavigationTarget()).toBeNull();
  });

  it("follows the latest click when two come quickly", () => {
    beginNavigation("/fees", "/dashboard");
    beginNavigation("/staff", "/dashboard");
    expect(getNavigationTarget()).toBe("/staff");
  });
});

/** A click whose nearest link has these attributes, or none when `attributes` is null. */
const clickOn = (
  attributes: Record<string, string> | null,
  over: Partial<LinkClick> = {},
): LinkClick => ({
  target: {
    closest: () =>
      attributes === null ? null : { getAttribute: (name) => attributes[name] ?? null },
  },
  defaultPrevented: false,
  button: 0,
  metaKey: false,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  ...over,
});

describe("clickedHref", () => {
  it("finds the in-app link a click landed in", () => {
    expect(clickedHref(clickOn({ href: "/students" }))).toBe("/students");
  });

  it("leaves new-tab, modified and non-primary clicks alone", () => {
    expect(clickedHref(clickOn({ href: "/a", target: "_blank" }))).toBeNull();
    expect(clickedHref(clickOn({ href: "/a" }, { metaKey: true }))).toBeNull();
    expect(clickedHref(clickOn({ href: "/a" }, { ctrlKey: true }))).toBeNull();
    expect(clickedHref(clickOn({ href: "/a" }, { shiftKey: true }))).toBeNull();
    expect(clickedHref(clickOn({ href: "/a" }, { altKey: true }))).toBeNull();
    expect(clickedHref(clickOn({ href: "/a" }, { button: 1 }))).toBeNull();
  });

  it("counts a click Next's Link has already taken over, which is how a Link click arrives", () => {
    expect(clickedHref(clickOn({ href: "/a" }, { defaultPrevented: true }))).toBe("/a");
  });

  it("leaves outside links and clicks away from any link alone", () => {
    expect(clickedHref(clickOn({ href: "https://example.com" }))).toBeNull();
    expect(clickedHref(clickOn(null))).toBeNull();
    expect(clickedHref({ ...clickOn(null), target: null })).toBeNull();
  });
});
