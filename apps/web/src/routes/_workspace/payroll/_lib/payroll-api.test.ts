import { afterEach, expect, it, vi } from "vitest";

import { API_URL, setShownWorkspace } from "@/lib/api/client";
import { fetchStaffOptions } from "./payroll-api";

afterEach(() => {
  setShownWorkspace(null);
  vi.unstubAllGlobals();
});

it("loads payroll staff choices from the API with the session and shown workspace", async () => {
  const fetchMock = vi.fn<typeof fetch>().mockResolvedValue(
    Response.json({
      staff: [{ id: "staff-1", firstName: "Nila", lastName: "Rao", designation: "Teacher" }],
    }),
  );
  vi.stubGlobal("fetch", fetchMock);
  setShownWorkspace("workspace-1");

  await expect(fetchStaffOptions()).resolves.toEqual([
    { id: "staff-1", name: "Nila Rao", detail: "Teacher" },
  ]);
  expect(fetchMock).toHaveBeenCalledWith(
    `${API_URL}/v1/staff?sort=name&limit=200`,
    expect.objectContaining({
      credentials: "include",
      headers: { "x-workspace-id": "workspace-1" },
    }),
  );
});
