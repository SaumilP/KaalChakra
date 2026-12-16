import { expect, test } from "@playwright/test";
import { monthTitle, openApp, pickCity, setLanguage, toggleLanguage } from "./helpers";

test("language toggle switches script and persists in kc_lang", async ({ page }) => {
  await openApp(page, "en");
  const en = await monthTitle(page).innerText();
  expect(en).toMatch(/\d{4}/); // Latin digits in English
  await toggleLanguage(page);
  const gu = await monthTitle(page).innerText();
  expect(gu).toMatch(/[઀-૿]/); // Gujarati script
  expect(gu).not.toMatch(/\d/); // Gujarati digits in Gujarati mode
  expect(await page.evaluate(() => localStorage.getItem("kc_lang"))).toBe("gu");
  await page.reload();
  await expect(monthTitle(page)).toHaveText(gu);
});

// Each added language must render in its own script (a blank or Latin-only title would mean a missing table) and persist.
const SCRIPTS: Record<string, RegExp> = {
  hi: /[\u0900-\u097F]/,
  mr: /[\u0900-\u097F]/,
  ta: /[\u0B80-\u0BFF]/,
  te: /[\u0C00-\u0C7F]/,
  kn: /[\u0C80-\u0CFF]/,
  ml: /[\u0D00-\u0D7F]/,
  bn: /[\u0980-\u09FF]/,
};
for (const [code, script] of Object.entries(SCRIPTS)) {
  test(`language picker: ${code} renders in its own script and persists`, async ({ page }) => {
    await openApp(page, "en");
    await setLanguage(page, code);
    await expect(page.locator("html")).toHaveAttribute("lang", code);
    await expect(monthTitle(page)).toHaveText(script);
    expect(await page.evaluate(() => localStorage.getItem("kc_lang"))).toBe(code);
    await page.reload();
    await expect(page.locator(".lang-btn")).toHaveValue(code);
  });
}

test("city switch reloads data and persists in kc_city", async ({ page }) => {
  const requests: string[] = [];
  page.on("request", (r) => requests.push(new URL(r.url()).pathname));
  await openApp(page, "en", "ahmedabad");
  await pickCity(page, /london/i);
  await expect.poll(() => requests.some((p) => p.startsWith("/api/v1/london/"))).toBe(true);
  await expect(page.locator(".grid .cell").first()).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem("kc_city"))).toBe("london");
});

test("only kc_lang and kc_city are stored (privacy guardrail)", async ({ page }) => {
  await openApp(page, "en");
  await toggleLanguage(page);
  await pickCity(page, /london/i);
  const keys = await page.evaluate(() => Object.keys(localStorage).sort());
  expect(keys).toEqual(["kc_city", "kc_lang"]);
  expect(await page.evaluate(() => document.cookie)).toBe("");
});

test("filters toggle aria-pressed and change what is shown", async ({ page }) => {
  await openApp(page, "en");
  const toggles = page.locator(".filters .toggle");
  expect(await toggles.count()).toBeGreaterThanOrEqual(4);
  const first = toggles.first();
  const before = await first.getAttribute("aria-pressed");
  await first.click();
  expect(await first.getAttribute("aria-pressed")).not.toBe(before);
  await first.click();
  expect(await first.getAttribute("aria-pressed")).toBe(before);
});

test("turning every tradition filter off removes festival chips", async ({ page }) => {
  await openApp(page, "en");
  const toggles = page.locator(".filters .toggle");
  for (let i = 0; i < (await toggles.count()); i++) {
    if ((await toggles.nth(i).getAttribute("aria-pressed")) === "true") await toggles.nth(i).click();
  }
  await expect(page.locator(".grid .chip, .grid .chips > *")).toHaveCount(0);
});
