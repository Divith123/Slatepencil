import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import { RootError } from "./root-error";

describe("the screen of last resort", () => {
  it("says something went wrong and lets the person try again", async () => {
    const retry = vi.fn();
    render(<RootError error={new Error("boom")} retry={retry} />);
    expect(screen.getByText("Something went wrong")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(retry).toHaveBeenCalledOnce();
  });

  it("never shows the error's own words", () => {
    render(<RootError error={new Error("password=hunter2")} retry={() => undefined} />);
    expect(screen.queryByText(/hunter2/)).toBeNull();
  });
});
