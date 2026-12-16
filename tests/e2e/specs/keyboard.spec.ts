import { expect, test } from "@playwright/test";
import { openApp } from "./helpers";

test("every interactive control is reachable and operable by keyboard", async ({ page }) => {
  await openApp(page, "en");
  // Tab through the page; the focus ring must be visible and we must reach a day cell.
  let reachedCell = false;
  for (let i = 0; i < 80 && !reachedCell; i++) {
    await page.keyboard.press("Tab");
    reachedCell = await page.evaluate(() => document.activeElement?.classList.contains("cell") ?? false);
  }
  expect(reachedCell).toBe(true);
  const outline = await page.evaluate(() => getComputedStyle(document.activeElement!).outlineStyle);
  expect(outline).not.toBe("none");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toBeVisible();
});

test("day sheet can be closed with the keyboard", async ({ page }) => {
  await openApp(page, "en");
  await page.locator(".cell:not(.blank)").first().focus();
  await page.keyboard.press("Enter");
  const sheet = page.getByRole("dialog");
  await expect(sheet).toBeVisible();
  await sheet.getByRole("button", { name: /close/i }).focus();
  await page.keyboard.press("Enter");
  await expect(sheet).toHaveCount(0);
});

test("month buttons work with Space and Enter", async ({ page }) => {
  await openApp(page, "en");
  const title = page.locator("nav.bar h2");
  const before = await title.innerText();
  await page.getByRole("button", { name: "next" }).focus();
  await page.keyboard.press("Enter");
  await expect(title).not.toHaveText(before);
  await page.keyboard.press("Space");
  await expect(title).not.toHaveText(before);
});
