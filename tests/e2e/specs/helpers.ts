import { expect, type Page } from "@playwright/test";

/** Open the app on the month view with a fixed language and city, wait for the month grid. */
export async function openApp(page: Page, lang: "gu" | "en" = "en", city = "ahmedabad") {
  await page.addInitScript(([l, c]) => {
    // Seed once only, so reload tests see what the app itself persisted.
    if (localStorage.getItem("kc_lang") === null) localStorage.setItem("kc_lang", l);
    if (localStorage.getItem("kc_city") === null) localStorage.setItem("kc_city", c);
  }, [lang, city]);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await page.goto("/#/month");
  await expect(page.locator(".grid .cell").first()).toBeVisible({ timeout: 20_000 });
  return errors;
}

export const monthTitle = (page: Page) => page.locator(".view-month .period-title");

/** The day panel: a modal dialog below 1100px, a persistent side panel above it. */
export const panel = (page: Page) => page.locator("aside.sheet");
export const openPanel = (page: Page) => page.locator("aside.sheet.open");
export const isWide = (page: Page) => (page.viewportSize()?.width ?? 0) >= 1100;

/** Choose a language (`gu`, `en`, `hi`, `mr`, `ta`, `te`, `kn`, `ml`, `bn`) in the top-bar language picker. */
export const setLanguage = (page: Page, code: string) => page.locator(".lang-btn").selectOption(code);

/** Flip between English and Gujarati with the language picker. */
export async function toggleLanguage(page: Page) {
  const cur = await page.locator(".lang-btn").inputValue();
  await setLanguage(page, cur === "gu" ? "en" : "gu");
}

/** Pick a city in the searchable picker by its English name. */
export async function pickCity(page: Page, name: RegExp | string) {
  await page.locator("#city-btn").click();
  await page.locator(".cp-item").filter({ hasText: name }).first().click();
}
