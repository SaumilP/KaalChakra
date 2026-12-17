import { expect, test } from "@playwright/test";
import { openApp, pickCity, setLanguage } from "./helpers";

// Regressions found in the independent UI review (Dec 2026).

test("scrolling Today never panics, even after the page re-rendered", async ({ page }) => {
  test.setTimeout(60_000);
  await page.clock.setFixedTime("2026-06-10T06:00:00Z");
  const errors = await openApp(page, "en");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  const scrollAll = async () => {
    for (let y = 0; y < 4000; y += 400) {
      await page.evaluate((v) => window.scrollTo(0, v), y);
      await page.waitForTimeout(60);
    }
    await page.evaluate(() => window.scrollTo(0, 0));
  };
  await scrollAll();
  await setLanguage(page, "gu"); // re-renders the hero that owns a scroll listener
  await expect(page.locator(".bento")).toBeVisible();
  await scrollAll();
  // Missing optional assets (share previews for the fake date) are not what this test is about; panics are.
  expect(errors.filter((e) => !e.startsWith("Failed to load resource"))).toEqual([]);
  await expect(page.locator("#crash")).toHaveCount(0);
});

test("share lives in a footer popup, not in the Today grid", async ({ page }) => {
  await page.clock.setFixedTime("2026-06-10T06:00:00Z");
  await openApp(page, "en");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".bento .share-card")).toHaveCount(0);
  await page.locator("#share-btn").click();
  const dialog = page.getByRole("dialog", { name: /share/i });
  await expect(dialog.getByRole("link", { name: /WhatsApp/ })).toBeVisible();
  const box = await dialog.boundingBox();
  expect(box!.width).toBeGreaterThan(300);
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
});

test("city picker stays inside the viewport", async ({ page }) => {
  await openApp(page, "en");
  await page.locator("#city-btn").click();
  const box = await page.locator(".picker").boundingBox();
  const vw = page.viewportSize()!.width;
  expect(box!.x).toBeGreaterThanOrEqual(0);
  expect(box!.x + box!.width).toBeLessThanOrEqual(vw + 1);
});

for (const route of ["week/2026-06-10", "choghadiya/2026-06-10"]) {
  test(`${route} refetches when the city changes`, async ({ page }) => {
    await openApp(page, "en");
    await page.goto(`/#/${route}`);
    const main = page.locator("main");
    await expect(main).toContainText(/AM/, { timeout: 20_000 });
    const before = await main.innerText();
    await pickCity(page, /london/i);
    await expect(async () => expect(await main.innerText()).not.toBe(before)).toPass({ timeout: 10_000 });
  });
}
