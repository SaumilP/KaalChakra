import { expect, test } from "@playwright/test";

// The welcome band's backdrop shows festival symbols only on their own days: clay diyas on the Diwali days and kites on
// Uttarayan. An ordinary day shows the temple scene without either.
async function openAt(page: import("@playwright/test").Page, instant: string) {
  await page.addInitScript(() => {
    localStorage.setItem("kc_lang", "en");
    localStorage.setItem("kc_city", "ahmedabad");
  });
  await page.clock.setFixedTime(new Date(instant));
  await page.goto("/#/today");
  await page.waitForSelector(".intro .bd-ground");
}

test("an ordinary day shows no diyas or kites", async ({ page }) => {
  await openAt(page, "2026-12-16T07:00:00Z");
  await expect(page.locator(".bd-temple")).toHaveCount(1);
  await expect(page.locator(".bd-diyas")).toHaveCount(0);
  await expect(page.locator(".bd-kites")).toHaveCount(0);
});

test("Diwali shows the clay diyas", async ({ page }) => {
  await openAt(page, "2026-11-08T07:00:00Z");
  await expect(page.locator(".bd-diyas .bd-flame")).toHaveCount(9);
  await expect(page.locator(".bd-kites")).toHaveCount(0);
});

test("Uttarayan shows kites and no diyas", async ({ page }) => {
  await openAt(page, "2026-01-14T07:00:00Z");
  await expect(page.locator(".bd-kites .bd-kite")).toHaveCount(4);
  await expect(page.locator(".bd-diyas")).toHaveCount(0);
});

test("the backdrop is decorative", async ({ page }) => {
  await openAt(page, "2026-12-16T07:00:00Z");
  expect(await page.getAttribute(".intro .bd:not(.bd-fg)", "aria-hidden")).toBe("true");
  expect(await page.getAttribute(".intro .bd-fg", "aria-hidden")).toBe("true");
});
