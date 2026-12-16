import { expect, test } from "@playwright/test";
import { openApp } from "./helpers";

// 16 Dec 2026 is a Wednesday in Ahmedabad (sunrise 07:13). Fix the clock so "running now" is predictable.
const NOON_IST = new Date("2026-12-16T07:00:00Z");

test("explore hub links to every page", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/explore");
  const hrefs = await page.locator(".view-explore a.tile").evaluateAll((els) => els.map((e) => e.getAttribute("href")));
  expect(hrefs).toEqual(["#/week", "#/year", "#/choghadiya", "#/moon", "#/nakshatra", "/learn", "#/search", "#/settings"]);
  await page.locator('a.tile[href="#/moon"]').click();
  await expect(page.locator(".view-moon")).toBeVisible();
});

test("choghadiya dial draws 16 intervals and matches the list", async ({ page }) => {
  await page.clock.setFixedTime(NOON_IST);
  await openApp(page, "en");
  await page.goto("/#/choghadiya");
  await expect(page.locator(".dial .seg-g")).toHaveCount(16);
  await expect(page.locator(".cho-row")).toHaveCount(16);
  // Wednesday daytime runs Labh, Amrit, Kaal, Shubh, Rog, Udveg, Chal, Labh; at noon Shubh is running.
  await expect(page.locator(".cho-row").first()).toContainText("Labh");
  await expect(page.locator(".cho-row .cho-now")).toHaveCount(1);
  await expect(page.locator(".cho-row", { has: page.locator(".cho-now") })).toContainText("Shubh");
  await expect(page.locator(".cho-live")).toContainText("Shubh");
  // Day and Night narrow the list; selecting a row selects it on the dial.
  await page.getByRole("button", { name: "Night", exact: true }).click();
  await expect(page.locator(".cho-row")).toHaveCount(8);
  await page.getByRole("button", { name: "All", exact: true }).click();
  await page.locator(".cho-row").nth(1).click();
  await expect(page.locator(".cho-row").nth(1)).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".dial .seg-g.sel")).toHaveCount(1);
  await expect(page.locator(".cho-sel")).toContainText("Amrit");
});

test("moon page shows the tithi and a 30-day table", async ({ page }) => {
  await page.clock.setFixedTime(NOON_IST);
  await openApp(page, "en");
  // Start on 1 December so the 30-day window stays inside the generated data (a CI build covers 2026 only).
  await page.goto("/#/moon/2026-12-01");
  await expect(page.locator("table.data tbody tr")).toHaveCount(30);
  await page.locator("#moon-scrub").fill("15"); // 16 December
  await expect(page.locator(".moon-facts")).toContainText("Saptami");
  await expect(page.locator(".moon-facts")).toContainText("Waxing");
  await page.locator("#moon-scrub").fill("23"); // 24 December
  await expect(page.locator(".moon-facts")).toContainText("Pratipada");
  await expect(page.locator(".moon-facts")).toContainText("Waning");
  await expect(page.locator("table.data tbody tr.on")).toHaveCount(1);
});

test("nakshatra page lists 27, filters, and shows the ruling planet", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/nakshatra");
  await expect(page.locator(".nak-item")).toHaveCount(27);
  await page.locator("#nak-q").fill("pus");
  await expect(page.locator(".nak-list li:not([hidden])")).toHaveCount(1);
  await page.locator(".nak-item:visible").click();
  await expect(page.locator(".nak-detail")).toContainText("Pushya");
  await expect(page.locator(".nak-detail")).toContainText("Saturn");
  await expect(page.locator(".nak-detail")).toContainText("93° 20");
});

test("search finds festivals and nakshatras and the arrow keys move to results", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/search");
  await expect(page.locator(".view-search")).toContainText("at least two letters");
  await page.locator("#search-q").fill("rohini");
  await expect(page.locator("a.result").first()).toContainText("Rohini");
  await page.locator("#search-q").press("ArrowDown");
  await expect(page.locator("a.result").first()).toBeFocused();
  await page.locator("#search-q").fill("zzzzqq");
  await expect(page.locator(".view-search")).toContainText("Nothing found");
  await page.locator("#search-q").fill("diwali");
  await page.locator("a.result", { hasText: "Diwali" }).first().click();
  await expect(page.locator(".view-fest")).toBeVisible();
});

test("settings: theme and motion persist only when changed, and reset goes back to defaults", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/settings");
  const keys = () => page.evaluate(() => Object.keys(localStorage).sort());
  expect(await keys()).toEqual(["kc_city", "kc_lang"]);
  await page.getByRole("button", { name: "Dark", exact: true }).click();
  await page.getByRole("button", { name: "Reduce motion", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expect(page.locator("html")).toHaveAttribute("data-motion", "reduce");
  expect(await keys()).toEqual(["kc_city", "kc_lang", "kc_motion", "kc_theme"]);
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.getByRole("button", { name: "Reset to defaults" }).click();
  await expect(page.locator("html")).not.toHaveAttribute("data-theme", /.*/);
  expect(await keys()).toEqual(["kc_city", "kc_lang"]);
  expect(await page.evaluate(() => document.cookie)).toBe("");
});

test("phone tab bar keeps five tabs and Explore covers the rest", async ({ page, isMobile }) => {
  test.skip(!isMobile, "tab bar is for phones");
  await openApp(page, "en");
  await expect(page.locator("a.tab")).toHaveCount(5);
  await page.goto("/#/moon");
  await expect(page.locator("a.tab.on")).toContainText("Explore");
});
