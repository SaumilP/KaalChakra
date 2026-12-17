import { expect, test } from "@playwright/test";
import { openApp, setLanguage } from "./helpers";

// City / date trust and the large-text Today (external assessment, Dec 2026).

test.use({ serviceWorkers: "block" }); // a worker would answer the fetches before page.route sees them

test("Ahmedabad to London and back never shows one city's times under another's name", async ({ page }) => {
  test.setTimeout(90_000);
  await page.clock.setFixedTime("2026-06-10T06:00:00Z");
  // Delay London's data so the switch is visibly in flight.
  await page.route("**/api/v1/london/**", async (route) => {
    await new Promise((r) => setTimeout(r, 1500));
    await route.continue();
  });
  await openApp(page, "en");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  const sunrise = async () => (await page.locator(".bento .hero-sun").first().innerText()).replace(/\s+/g, " ");
  const ahd = await sunrise();
  await page.evaluate(() => localStorage.setItem("kc_city", "london"));
  await page.locator("#city-btn").click();
  await page.locator(".cp-item").filter({ hasText: /London/ }).first().click();
  // While London loads: a loading label that names London, and no Ahmedabad times on screen.
  await expect(page.locator(".loading-city")).toContainText("London");
  await expect(page.locator(".bento")).toHaveCount(0);
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  const lon = await sunrise();
  expect(lon).not.toEqual(ahd);
  // Back again, quickly: Ahmedabad's own times return, London's never linger.
  await page.locator("#city-btn").click();
  await page.locator(".cp-item").filter({ hasText: /Ahmedabad/ }).first().click();
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  expect(await sunrise()).toEqual(ahd);
});

test("Today follows the selected city's time zone, not the phone's", async ({ browser }) => {
  // A phone in Johannesburg (UTC+2) at 22:00 on 9 June is already 10 June in Ahmedabad (UTC+5:30, 01:30).
  const ctx = await browser.newContext({ timezoneId: "Africa/Johannesburg", viewport: { width: 390, height: 844 } });
  const page = await ctx.newPage();
  await page.clock.setFixedTime("2026-06-09T20:00:00Z");
  await openApp(page, "en", "ahmedabad");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".bento .hero-num").first()).toHaveText(/10/);
  await ctx.close();
});

test("large text: single column, city and date first, no clipped timings, 200% on a narrow phone", async ({ browser }) => {
  const ctx = await browser.newContext({ viewport: { width: 360, height: 740 } });
  const page = await ctx.newPage();
  await page.clock.setFixedTime("2026-06-10T06:00:00Z");
  await openApp(page, "gu");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  // The A button cycles Standard, Large, Extra large and remembers the choice.
  const a = page.locator(".text-btn");
  await a.click();
  await a.click();
  await expect(page.locator("html")).toHaveAttribute("data-text", "xl");
  expect(await page.evaluate(() => localStorage.getItem("kc_text"))).toBe("xl");
  // The welcome band stays at the top but short (no art), then city and date, then the timings, all within a
  // couple of screens even at extra-large text.
  const y = async (sel: string) => (await page.locator(sel).first().boundingBox())!.y + (await page.evaluate(() => scrollY));
  expect(await y(".intro")).toBeLessThan(await y(".lt-city"));
  expect(await y(".lt-city")).toBeLessThan(await y(".bento .hero"));
  await expect(page.locator(".intro-art")).toBeHidden();
  expect(await y(".nowstrip")).toBeLessThan(2400);
  // No horizontal scrolling at 360 px (reflow) and no ellipsised time.
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(1);
  const clipped = await page.evaluate(() =>
    [...document.querySelectorAll(".ns, .ns *, .limb *, .plimb *, .city-name, .time")].filter((el) => {
      const cs = getComputedStyle(el);
      return cs.textOverflow === "ellipsis" || (cs.overflow === "hidden" && el.scrollWidth > el.clientWidth + 1);
    }).length,
  );
  expect(clipped).toBe(0);
  // Back to standard text removes the stored choice.
  await a.click();
  await expect(page.locator("html")).not.toHaveAttribute("data-text", /./);
  expect(await page.evaluate(() => localStorage.getItem("kc_text"))).toBeNull();
  await ctx.close();
});

test("0-9 digits can be chosen independently of the language", async ({ page }) => {
  await page.clock.setFixedTime("2026-06-10T06:00:00Z");
  await openApp(page, "gu");
  await page.goto("/#/settings");
  await expect(page.locator(".view-settings")).toBeVisible();
  await page.getByRole("button", { name: "0–9" }).click();
  await page.goto("/#/today");
  await expect(page.locator(".bento .hero-num").first()).toHaveText(/^\d+$/, { timeout: 20_000 });
  expect(await page.evaluate(() => localStorage.getItem("kc_digits"))).toBe("ascii");
});

test("night choghadiya that ends after midnight names its day", async ({ page }) => {
  await page.clock.setFixedTime("2026-06-10T06:00:00Z");
  await openApp(page, "en");
  await page.goto("/#/choghadiya/2026-06-10");
  await expect(page.locator(".cho-row").first()).toBeVisible({ timeout: 20_000 });
  const last = await page.locator(".cho-row .cho-time").last().innerText();
  expect(last).toMatch(/(Sun|Mon|Tue|Wed|Thu|Fri|Sat) \d/);
  await setLanguage(page, "gu");
});
