import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { openApp, setLanguage } from "./helpers";

const open = async (page: import("@playwright/test").Page, id: string) => {
  await page.goto(`/#/festival/${id}`);
  await expect(page.locator(".view-festival h1")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".sk")).toHaveCount(0, { timeout: 20_000 });
};

for (const lang of ["gu", "en"] as const) {
  for (const scheme of ["light", "dark"] as const) {
    test(`festival page: content and axe (${lang}, ${scheme})`, async ({ page }) => {
      await page.emulateMedia({ colorScheme: scheme });
      await openApp(page, lang);
      await open(page, "ram_navami");
      await expect(page.locator(".view-festival h1")).toHaveText(lang === "gu" ? "રામ નવમી" : "Ram Navami");
      // The names of every available language are listed, and colour is never the only cue: tradition is written out.
      await expect(page.locator(".fd-names li")).toHaveCount(9);
      await expect(page.locator(".fd-tags li").first()).toBeVisible();
      await expect(page.locator(".view-festival")).toHaveClass(/fd-hindu/);
      const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"]).analyze();
      expect(violations.flatMap((v) => v.nodes.map((n) => `${v.id} @ ${n.target[0]}`))).toEqual([]);
    });
  }
}

test("festival page follows the interface language and keeps the colour of its tradition", async ({ page }) => {
  await openApp(page, "en");
  await open(page, "mahavir_jayanti");
  await expect(page.locator(".view-festival")).toHaveClass(/fd-jain/);
  await setLanguage(page, "hi");
  await expect(page.locator(".view-festival h1")).toHaveText(/महावीर/);
  await setLanguage(page, "ta");
  await expect(page.locator(".fd-names li.on")).toHaveCount(1);
});

test("festival page has no horizontal overflow at 360 px", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await openApp(page, "gu");
  await open(page, "diwali");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)).toBe(true);
});

test("an unknown festival id says so and offers the list", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/festival/no_such_festival");
  await expect(page.getByText("This festival was not found.")).toBeVisible({ timeout: 20_000 });
  await page.getByRole("link", { name: "All festivals" }).click();
  await expect(page.locator(".view-fest")).toBeVisible();
});

test("a festival chip on a day opens that festival's page", async ({ page, request }) => {
  await openApp(page, "en");
  const year = (await (await request.get("/api/v1/ahmedabad/2026.json")).json()) as { days: { date: string; festivals: string[] }[] };
  const day = year.days.find((d) => d.festivals.length > 0)!;
  await page.goto(`/#/day/${day.date}`);
  const chip = page.locator(".view-day .chips a").first();
  await expect(chip).toBeVisible({ timeout: 20_000 });
  await chip.click();
  await expect(page).toHaveURL(/#\/festival\//);
  await expect(page.locator(".view-festival h1")).toBeVisible();
  // The Festivals tab stays current while a festival page is open.
  expect(await page.locator('a[href="#/festivals"][aria-current="page"]').count()).toBeGreaterThan(0);
});

test("each festival has its own scene: kites for Uttarayan, the diya only for Diwali", async ({ page }) => {
  await openApp(page, "en");
  await open(page, "uttarayan");
  await expect(page.locator("svg.fa-kite")).toBeVisible();
  await expect(page.locator("svg.fa-diya")).toHaveCount(0);
  await open(page, "diwali");
  await expect(page.locator("svg.fa-diya")).toBeVisible();
  await open(page, "christmas");
  await expect(page.locator("svg.fa-tree")).toBeVisible();
});

test("a major festival day gets the celebration layout, an ordinary day does not", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/day/2026-12-25");
  const hero = page.locator(".view-day .day-hero");
  await expect(hero).toBeVisible({ timeout: 20_000 });
  await expect(hero).toHaveClass(/fd-hol/);
  await expect(hero.locator("h1.day-title")).toBeVisible();
  await expect(hero.locator("svg.fa-tree")).toBeVisible();
  await hero.locator("a.dh-main").click();
  await expect(page).toHaveURL(/#\/festival\/christmas/);
  await page.goto("/#/day/2026-12-20");
  await expect(page.locator(".view-day h1.day-title")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".view-day .day-hero")).toHaveCount(0);
  await expect(page.locator(".view-day svg.fa-diya")).toHaveCount(0);
});

test("the Festivals list rows are tradition-coloured and open the festival page", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/festivals");
  const row = page.locator(".view-fest li.fl").first();
  await expect(row).toBeVisible({ timeout: 20_000 });
  await expect(row).toHaveClass(/fd-(hindu|guj|jain|vrat|hol)/);
  await row.locator("a.chip").first().click();
  await expect(page).toHaveURL(/#\/festival\//);
  await expect(page.locator(".view-festival h1")).toBeVisible();
});
