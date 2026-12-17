import { expect, test } from "@playwright/test";

// Sunrise method (upper edge vs disc centre) and the Janma rashi row. Reference: Gujarat Samachar panchang,
// Ahmedabad, 17 Dec 2026 (sunrise 7:16, sunset 17:56, Moon in Kumbh until 9:13).

test.use({ serviceWorkers: "block" });

test("one tap on Today switches to disc-centre times and Settings keeps it", async ({ page }) => {
  test.setTimeout(90_000);
  await page.clock.setFixedTime("2026-12-17T06:00:00Z");
  await page.addInitScript(() => {
    localStorage.setItem("kc_lang", "en");
    localStorage.setItem("kc_city", "ahmedabad");
  });
  await page.goto("/#/today");
  const sun = page.locator(".bento .hero-sun").first();
  await expect(sun).toBeVisible({ timeout: 20_000 });
  await expect(sun).toContainText("7:14");
  await expect(page.locator(".card-panchang")).toContainText("Kumbha");
  await expect(page.locator(".card-panchang")).toContainText("9:13");
  await page.locator(".sun-quick .pill").click();
  await expect(sun).toContainText("7:15");
  await expect(sun).toContainText("5:56");
  expect(await page.evaluate(() => localStorage.getItem("kc_sun"))).toBe("centre");
  await page.goto("/#/settings");
  await expect(page.locator(".sun-set .seg[aria-pressed=true]")).toContainText(/centre/i);
  await page.locator(".sun-set .seg").first().click();
  expect(await page.evaluate(() => localStorage.getItem("kc_sun"))).toBeNull();
});
