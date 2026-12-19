import { expect, test } from "@playwright/test";
import { openApp } from "./helpers";

// Pages copied from pushtimarg.net are always shown with their source link and a licence notice, and the Vaishnav
// filter narrows the festival list to Vaishnav / Pushtimarg observances.

test("a festival page shows the copied Pushtimarg text with its source link, notice and picture", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/festival/ram_navami");
  const card = page.locator(".src-card");
  await expect(card).toBeVisible({ timeout: 20_000 });
  await expect(card).not.toContainText("From the Pushtimarg site");
  await expect(card).toContainText("pushtimarg.net");
  await expect(card).toContainText("states no licence");
  const link = card.getByRole("link", { name: "Open the original page" });
  await expect(link).toHaveAttribute("href", "https://pushtimarg.net/festivals/rama-navami/");
  await expect(link).toHaveAttribute("rel", /noopener/);
  // A festival without a copied page shows no such card.
  await page.goto("/#/festival/mahavir_jayanti");
  await expect(page.locator(".view-festival h1")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".src-card")).toHaveCount(0);
});

test("the copied pictures are served from this site", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/festival/janmashtami");
  const img = page.locator(".src-card img.src-img");
  await expect(img).toBeVisible({ timeout: 20_000 });
  await expect(img).toHaveAttribute("src", /^\/content\/pushtimarg\//);
  expect(await img.evaluate((i: HTMLImageElement) => i.complete && i.naturalWidth > 0)).toBe(true);
});

test("Tippani notes link to their copied source pages", async ({ page }) => {
  await page.clock.setFixedTime("2026-12-14T06:00:00Z");
  await openApp(page, "en");
  await page.goto("/#/settings");
  await page.getByRole("button", { name: "Pushtimarg - Nathdwara Tippani" }).click();
  await page.goto("/#/today");
  const more = page.locator(".prof-card details.src-more").first();
  await expect(more).toBeVisible({ timeout: 20_000 });
  await more.locator("summary").click();
  await expect(more.getByRole("link", { name: "Open the original page" }).first()).toHaveAttribute("href", /^https:\/\/pushtimarg\.net\//);
});

test("the Vaishnav filter keeps Vaishnav observances and hides the rest", async ({ page }) => {
  await page.clock.setFixedTime("2026-11-10T06:00:00Z");
  await openApp(page, "en");
  await page.locator("a.navlink:visible, a.tab:visible").filter({ hasText: /festivals/i }).first().click();
  await expect(page.locator("main .list .row").first()).toBeVisible({ timeout: 20_000 });
  const rows = page.locator("main .list .row");
  const filters = page.locator(".filters");
  for (const name of ["Hindu", "Gujarati", "Jain"]) {
    await filters.getByRole("button", { name }).click();
  }
  await expect(filters.getByRole("button", { name: "Vaishnav" })).toHaveAttribute("aria-pressed", "true");
  await expect(rows.filter({ hasText: "Gopashtami" })).toHaveCount(1);
  await filters.getByRole("button", { name: "Vaishnav" }).click();
  await expect(rows.filter({ hasText: "Gopashtami" })).toHaveCount(0);
});
