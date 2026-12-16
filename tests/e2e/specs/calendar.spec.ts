import { expect, test } from "@playwright/test";
import { isWide, monthTitle, openApp, openPanel, panel } from "./helpers";

test("renders without console or page errors", async ({ page }) => {
  const errors = await openApp(page);
  await expect(page.locator(".cell:not(.blank)").first()).toBeVisible();
  expect(errors).toEqual([]);
});

test("month navigation moves forward, back and to today", async ({ page }) => {
  await openApp(page, "en");
  const start = await monthTitle(page).innerText();
  await page.getByRole("button", { name: /next month/i }).click();
  const next = await monthTitle(page).innerText();
  expect(next).not.toEqual(start);
  await page.getByRole("button", { name: /previous month/i }).click();
  await expect(monthTitle(page)).toHaveText(start);
  await page.getByRole("button", { name: /previous month/i }).click();
  await page.locator(".today-btn").click();
  await expect(monthTitle(page)).toHaveText(start);
});

test("a month has between 28 and 31 day cells", async ({ page }) => {
  await openApp(page);
  const n = await page.locator(".cell:not(.blank)").count();
  expect(n).toBeGreaterThanOrEqual(28);
  expect(n).toBeLessThanOrEqual(31);
});

test("day panel opens with the four limbs and closes", async ({ page }) => {
  await openApp(page, "en");
  await page.locator(".cell:not(.blank)").nth(14).click();
  const sheet = openPanel(page);
  await expect(sheet).toBeVisible();
  await expect(sheet.locator("li").first()).toBeVisible();
  for (const word of [/tithi/i, /nakshatra/i, /yoga/i, /karana/i]) await expect(sheet).toContainText(word);
  if (isWide(page)) return; // the side panel stays on screen; it has no close button
  await sheet.getByRole("button", { name: /close/i }).click();
  await expect(openPanel(page)).toHaveCount(0);
});

test("tapping the scrim closes the day sheet on small screens", async ({ page }) => {
  test.skip(isWide(page), "the side panel has no scrim");
  await openApp(page);
  await page.locator(".cell:not(.blank)").first().click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.locator(".scrim").click({ position: { x: 4, y: 4 } });
  await expect(openPanel(page)).toHaveCount(0);
});

test("Escape closes the day sheet and returns focus to the day", async ({ page }) => {
  test.skip(isWide(page), "the side panel is not modal");
  await openApp(page, "en");
  const cell = page.locator(".cell:not(.blank)").nth(3);
  await cell.click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(openPanel(page)).toHaveCount(0);
  await expect(cell).toBeFocused();
});

test("festival view lists festivals for the month and the month view comes back", async ({ page }) => {
  await openApp(page, "en");
  await page.locator("a.navlink:visible, a.tab:visible").filter({ hasText: /festivals/i }).first().click();
  await expect(page.locator("main .list .row").first()).toBeVisible();
  await page.locator("a.navlink:visible, a.tab:visible").filter({ hasText: /month/i }).first().click();
  await expect(page.locator(".grid .cell").first()).toBeVisible();
});

test("week, year and day views render", async ({ page }) => {
  await openApp(page, "en");
  for (const [route, selector] of [["week", ".wk-day"], ["year", ".ym"], ["day/2026-12-16", ".detail"], ["today", ".hero"]]) {
    await page.goto(`/#/${route}`);
    await expect(page.locator(selector).first()).toBeVisible({ timeout: 20_000 });
  }
  await expect(panel(page)).toHaveCount(1);
});
