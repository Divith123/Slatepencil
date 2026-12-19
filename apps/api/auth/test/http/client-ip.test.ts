import { describe, expect, it } from "vitest";
import { createClientIpResolver, withClientIp } from "../../src/http/client-ip.js";

describe("which address a request came from", () => {
  it("is the socket's own address when no proxy is trusted, whatever the header says", () => {
    const resolve = createClientIpResolver([]);
    expect(resolve("203.0.113.7", "198.51.100.1")).toBe("203.0.113.7");
    expect(resolve("203.0.113.7", null)).toBe("203.0.113.7");
  });

  it("reads a dual-stack socket's IPv4 address as IPv4", () => {
    expect(createClientIpResolver([])("::ffff:203.0.113.7", null)).toBe("203.0.113.7");
  });

  it("is nothing when there is no socket address or it is not an address", () => {
    expect(createClientIpResolver([])(null, "203.0.113.7")).toBeNull();
    expect(createClientIpResolver([])("not-an-ip", null)).toBeNull();
  });

  it("follows the forwarded chain from the right through trusted proxies only", () => {
    const resolve = createClientIpResolver(["10.0.0.0/8", "192.0.2.1"]);
    expect(resolve("10.1.2.3", "203.0.113.7")).toBe("203.0.113.7");
    expect(resolve("10.1.2.3", "198.51.100.9, 203.0.113.7, 10.9.9.9")).toBe("203.0.113.7");
    expect(resolve("192.0.2.1", "198.51.100.9, 203.0.113.7")).toBe("203.0.113.7");
  });

  it("does not believe a client that writes its own chain in front of an untrusted hop", () => {
    const resolve = createClientIpResolver(["10.0.0.1"]);
    expect(resolve("203.0.113.7", "10.0.0.1, 198.51.100.1")).toBe("203.0.113.7");
    expect(resolve("10.0.0.1", "198.51.100.1, 203.0.113.7")).toBe("203.0.113.7");
  });

  it("falls back to the leftmost entry when every hop is a trusted proxy", () => {
    const resolve = createClientIpResolver(["10.0.0.0/8"]);
    expect(resolve("10.0.0.1", "10.0.0.2")).toBe("10.0.0.2");
  });

  it("drops a forwarded entry that is not an address", () => {
    expect(createClientIpResolver(["10.0.0.1"])("10.0.0.1", "garbage")).toBeNull();
  });

  it("matches IPv6 proxies by range", () => {
    const resolve = createClientIpResolver(["2001:db8::/32"]);
    expect(resolve("2001:db8::1", "203.0.113.7")).toBe("203.0.113.7");
    expect(resolve("2001:db9::1", "203.0.113.7")).toBe("2001:db9::1");
  });
});

describe("the headers the sign-in library is shown", () => {
  it("carry the resolved address and no other claim of one", () => {
    const headers = withClientIp(
      new Headers({
        "x-forwarded-for": "1.2.3.4",
        "x-real-ip": "5.6.7.8",
        forwarded: "for=9.9.9.9",
        accept: "*/*",
      }),
      "203.0.113.7",
    );
    expect(headers.get("x-forwarded-for")).toBe("203.0.113.7");
    expect(headers.has("x-real-ip")).toBe(false);
    expect(headers.has("forwarded")).toBe(false);
    expect(headers.get("accept")).toBe("*/*");
  });

  it("carry none when the address is unknown, so a client cannot choose one", () => {
    const headers = withClientIp(new Headers({ "x-forwarded-for": "1.2.3.4" }), null);
    expect(headers.has("x-forwarded-for")).toBe(false);
  });
});
