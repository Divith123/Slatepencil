import { AxeBuilder } from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

/* Pages that need no account. A serious or critical violation fails the run. */
for (const path of ["/login", "/signup", "/forgot-password"]) {
  test(`${path} has no serious accessibility violations`, async ({ page }) => {
    await page.goto(path);
    await page.getByRole("heading").first().waitFor();
    const results = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa"]).analyze();
    const serious = results.violations.filter(
      (v) => v.impact === "serious" || v.impact === "critical",
    );
    expect(serious, serious.map((v) => `${v.id}: ${v.help}`).join("\n")).toEqual([]);
  });
}

test("a deep link falls back to the app, and an unknown address shows the not-found screen", async ({
  page,
}) => {
  const known = await page.goto("/signup");
  expect(known?.status()).toBe(200);
  await page.goto("/this/does/not/exist");
  await expect(page.getByText("Page not found")).toBeVisible();
});

test("keyboard users can reach the sign-in form", async ({ page }) => {
  await page.goto("/login");
  await expect(page.getByRole("textbox", { name: "Email" })).toBeVisible();
  await page.keyboard.press("Tab");
  const focused = await page.evaluate(() => document.activeElement?.tagName);
  expect(["A", "BUTTON", "INPUT"]).toContain(focused);
});
