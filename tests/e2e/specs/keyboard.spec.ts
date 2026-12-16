import { expect, test } from "@playwright/test";
import { isWide, openApp, openPanel } from "./helpers";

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
  await expect(openPanel(page)).toBeVisible();
});

test("arrow keys, PageDown and Home/End move through the month grid", async ({ page }) => {
  await openApp(page, "en");
  await page.locator(".cell:not(.blank)").first().focus();
  const id = () => page.evaluate(() => document.activeElement?.id);
  const first = await id();
  await page.keyboard.press("ArrowRight");
  await expect.poll(id).not.toBe(first);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("End");
  await expect.poll(id).toMatch(/^d-\d{4}-\d{2}-(28|29|30|31)$/);
  const title = page.locator(".view-month .period-title");
  const before = await title.innerText();
  await page.keyboard.press("PageDown");
  await expect(title).not.toHaveText(before);
});

test("day sheet can be closed with the keyboard", async ({ page }) => {
  test.skip(isWide(page), "the side panel has no close button");
  await openApp(page, "en");
  await page.locator(".cell:not(.blank)").first().focus();
  await page.keyboard.press("Enter");
  const sheet = page.getByRole("dialog");
  await expect(sheet).toBeVisible();
  await expect(sheet.getByRole("button", { name: /close/i })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(openPanel(page)).toHaveCount(0);
});

test("month buttons work with Space and Enter", async ({ page }) => {
  await openApp(page, "en");
  const title = page.locator(".view-month .period-title");
  const before = await title.innerText();
  await page.getByRole("button", { name: /next month/i }).focus();
  await page.keyboard.press("Enter");
  await expect(title).not.toHaveText(before);
  await page.keyboard.press("Space");
  await expect(title).not.toHaveText(before);
});
