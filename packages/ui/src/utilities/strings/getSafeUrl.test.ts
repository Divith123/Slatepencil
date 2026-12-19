import { describe, expect, test } from "vitest";

import { getSafeUrl } from "./getSafeUrl";

describe("getSafeUrl", () => {
  test("passes through absolute http(s), mailto and tel URLs", () => {
    expect(getSafeUrl("https://example.com/path?q=1")).toBe("https://example.com/path?q=1");
    expect(getSafeUrl("http://example.com")).toBe("http://example.com");
    expect(getSafeUrl("mailto:hi@example.com")).toBe("mailto:hi@example.com");
    expect(getSafeUrl("tel:+123456")).toBe("tel:+123456");
  });

  test("keeps same-origin relative paths", () => {
    expect(getSafeUrl("/settings/profile")).toBe("/settings/profile");
    expect(getSafeUrl("/")).toBe("/");
  });

  test("rejects protocol-relative URLs that leave the origin", () => {
    expect(getSafeUrl("//evil.example.com/phish")).toBeUndefined();
  });

  test("rejects dangerous schemes", () => {
    expect(getSafeUrl("javascript:alert(1)")).toBeUndefined();
    expect(getSafeUrl("data:text/html;base64,PHNjcmlwdD4=")).toBeUndefined();
  });

  test("refuses an address that names an unsafe scheme, rather than rewriting it", () => {
    expect(getSafeUrl("ftp://example.com")).toBeUndefined();
    expect(getSafeUrl("ssh://host")).toBeUndefined();
    expect(getSafeUrl("FILE:///etc/passwd")).toBeUndefined();
  });

  test("still reads a host with a port as a web address", () => {
    expect(getSafeUrl("example.com:8080/path")).toBe("https://example.com:8080/path");
  });

  test("upgrades scheme-less hosts to https", () => {
    expect(getSafeUrl("example.com")).toBe("https://example.com");
    expect(getSafeUrl("example.com/path")).toBe("https://example.com/path");
  });

  test("returns undefined for empty, blank or unparseable input", () => {
    expect(getSafeUrl(undefined)).toBeUndefined();
    expect(getSafeUrl(null)).toBeUndefined();
    expect(getSafeUrl("")).toBeUndefined();
    expect(getSafeUrl("   ")).toBeUndefined();
  });
});
