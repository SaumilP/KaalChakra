import { expect, type Page } from "@playwright/test";

/** Open the app with a fixed language and city, wait for the month grid. */
export async function openApp(page: Page, lang: "gu" | "en" = "en", city = "ahmedabad") {
  await page.addInitScript(([l, c]) => {
    // Seed once only, so reload tests see what the app itself persisted.
    if (localStorage.getItem("kc_lang") === null) localStorage.setItem("kc_lang", l);
    if (localStorage.getItem("kc_city") === null) localStorage.setItem("kc_city", c);
  }, [lang, city]);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  await page.goto("/");
  await expect(page.locator(".grid .cell").first()).toBeVisible({ timeout: 20_000 });
  return errors;
}

export const monthTitle = (page: Page) => page.locator("nav.bar h2");
