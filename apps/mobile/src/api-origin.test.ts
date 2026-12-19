import { describe, expect, it } from "vitest";

import { resolveApiOrigin } from "./api-origin";

describe("API origin", () => {
  it("uses the Expo host on a device, including IPv6 hosts", () => {
    expect(resolveApiOrigin(true, "192.168.1.10:8081", "http://127.0.0.1:4100")).toBe(
      "http://192.168.1.10:8081",
    );
    expect(resolveApiOrigin(true, "[fd00::2]:8081", undefined)).toBe("http://[fd00::2]:8081");
    expect(() => resolveApiOrigin(true, undefined, undefined)).toThrow(/Expo/);
  });

  it("requires the deployment HTTPS origin for a production build", () => {
    expect(resolveApiOrigin(false, "localhost:8081", "https://api.example.test/")).toBe(
      "https://api.example.test",
    );
    for (const origin of [undefined, "http://localhost:4100", "https://api.example.test/v1"]) {
      expect(() => resolveApiOrigin(false, undefined, origin)).toThrow(/EXPO_PUBLIC_API_URL/);
    }
  });
});
