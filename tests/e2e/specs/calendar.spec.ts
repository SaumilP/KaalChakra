import { expect, test } from "@playwright/test";
import { monthTitle, openApp } from "./helpers";

test("renders without console or page errors", async ({ page }) => {
  const errors = await openApp(page);
  await expect(page.locator(".cell:not(.blank)").first()).toBeVisible();
  expect(errors).toEqual([]);
});

test("month navigation moves forward, back and to today", async ({ page }) => {
  await openApp(page, "en");
  const start = await monthTitle(page).innerText();
  await page.getByRole("button", { name: "next" }).click();
  const next = await monthTitle(page).innerText();
  expect(next).not.toEqual(start);
  await page.getByRole("button", { name: "previous" }).click();
  await expect(monthTitle(page)).toHaveText(start);
  await page.getByRole("button", { name: "previous" }).click();
  await page.locator("button.today").click();
  await expect(monthTitle(page)).toHaveText(start);
});

test("a month has between 28 and 31 day cells", async ({ page }) => {
  await openApp(page);
  const n = await page.locator(".cell:not(.blank)").count();
  expect(n).toBeGreaterThanOrEqual(28);
  expect(n).toBeLessThanOrEqual(31);
});

test("day sheet opens with the five limbs and closes", async ({ page }) => {
  await openApp(page, "en");
  await page.locator(".cell:not(.blank)").nth(14).click();
  const sheet = page.getByRole("dialog");
  await expect(sheet).toBeVisible();
  await expect(sheet.locator("li.row, li").first()).toBeVisible();
  for (const word of [/tithi/i, /nakshatra/i, /yoga/i, /karana/i]) await expect(sheet).toContainText(word);
  await sheet.getByRole("button", { name: /close/i }).click();
  await expect(sheet).toHaveCount(0);
});

test("tapping the scrim closes the day sheet", async ({ page }) => {
  await openApp(page);
  await page.locator(".cell:not(.blank)").first().click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.locator(".scrim").click({ position: { x: 4, y: 4 } });
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("festival tab lists festivals for the month", async ({ page }) => {
  await openApp(page, "en");
  await page.getByRole("tab").nth(1).click();
  await expect(page.locator("main .list, main .row").first()).toBeVisible();
  await page.getByRole("tab").nth(0).click();
  await expect(page.locator(".grid .cell").first()).toBeVisible();
});
