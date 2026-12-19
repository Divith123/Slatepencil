import { describe, expect, it } from "vitest";

import { termsFor } from "@/lib/institution/terms";

import {
  pageAt,
  parseRecentPages,
  recentDestinations,
  recentPagesKey,
  withRecentPage,
} from "./recent-pages";
import { searchDestinations } from "./search-items";
import type { NavWho } from "../visibility/visible-sections";

const person = (can: (permission: string) => boolean, owner = false): NavWho => ({
  terms: termsFor({ type: "school", kind: "k12", countryCode: "IN" }),
  kind: "k12",
  can,
  owner,
});

describe("the pages the search remembers (spec 11.2 recent items)", () => {
  it("keeps one list per person", () => {
    expect(recentPagesKey("a")).not.toBe(recentPagesKey("b"));
  });

  it("puts the newest page first, once, and keeps only a few", () => {
    expect(withRecentPage(["b", "a"], "a")).toEqual(["a", "b"]);
    const many = ["1", "2", "3", "4", "5"].reduce(withRecentPage, [] as string[]);
    expect(many).toEqual(["5", "4", "3", "2", "1"]);
    expect(withRecentPage(many, "6")).toEqual(["6", "5", "4", "3", "2"]);
  });

  it("forgets anything that is not a list of ids", () => {
    expect(parseRecentPages(null)).toEqual([]);
    expect(parseRecentPages("not json")).toEqual([]);
    expect(parseRecentPages('{"a":1}')).toEqual([]);
    expect(parseRecentPages('["fees", 3, null, "exams"]')).toEqual(["fees", "exams"]);
  });

  it("finds the page that holds an address, including the pages inside it", () => {
    const pages = searchDestinations(person(() => true, true));
    expect(pageAt(pages, "/students/42")?.id).toBe("people.students");
    expect(pageAt(pages, "/settings/roles/7")?.id).toBe("settings.members");
    expect(pageAt(pages, "/no-such-page")).toBeUndefined();
  });

  it("drops a remembered page the person may no longer open", () => {
    const ids = ["finance.fees", "learn.exams", "people.students"];
    const before = recentDestinations(searchDestinations(person(() => true, true)), ids);
    expect(before.map((page) => page.id)).toEqual(ids);
    const after = recentDestinations(
      searchDestinations(person((permission) => permission !== "fees.view")),
      ids,
    );
    expect(after.map((page) => page.id)).toEqual(["learn.exams", "people.students"]);
  });

  it("never offers an id that is not a page of this institution", () => {
    const pages = searchDestinations(person(() => true, true));
    expect(recentDestinations(pages, ["people.wellbeing", "no.such"])).toEqual([]);
  });
});
