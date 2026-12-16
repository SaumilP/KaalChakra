import AxeBuilder from "@axe-core/playwright";
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { openApp, openPanel } from "./helpers";

// Violations are reduced to "rule @ selector" strings so failures are readable. Known issues live in known-a11y.json
// (each with an owner and reason); this list may only shrink. Anything not listed fails the build.
const known: { id: string; selector: string }[] = JSON.parse(readFileSync(new URL("../known-a11y.json", import.meta.url), "utf8")).known;
const summarise = (violations: Awaited<ReturnType<AxeBuilder["analyze"]>>["violations"]) =>
  violations
    .flatMap((v) => v.nodes.map((n) => ({ id: v.id, selector: String(n.target[0]) })))
    .filter((v) => !known.some((k) => k.id === v.id && k.selector === v.selector))
    .map((v) => `${v.id} @ ${v.selector}`);

// WCAG 2.2 A and AA rules, in both languages and colour schemes, with the day sheet open and closed.
for (const lang of ["gu", "en"] as const) {
  for (const scheme of ["light", "dark"] as const) {
    test(`axe: no violations (${lang}, ${scheme})`, async ({ page }) => {
      test.setTimeout(90_000); // ten views, each scanned once
      await page.emulateMedia({ colorScheme: scheme });
      await openApp(page, lang);
      const run = async () => {
        const { violations } = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"]).analyze();
        return summarise(violations);
      };
      expect(await run(), "month view").toEqual([]);
      await page.locator(".cell:not(.blank)").nth(10).click();
      await expect(openPanel(page)).toBeVisible();
      expect(await run(), "day panel").toEqual([]);
      for (const view of ["today", "week", "year", "festivals", "explore", "choghadiya", "moon", "nakshatra", "search", "settings"]) {
        await page.goto(`/#/${view}`);
        await expect(page.locator(`.view-${{ festivals: "fest", choghadiya: "cho" , nakshatra: "nak" }[view] ?? view}`)).toBeVisible();
        await expect(page.locator(".sk")).toHaveCount(0, { timeout: 20_000 });
        expect(await run(), view).toEqual([]);
      }
    });
  }
}

test("no horizontal overflow at 360 px wide", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 640 });
  await openApp(page, "gu");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)).toBe(true);
  for (const view of ["explore", "choghadiya", "moon", "nakshatra", "search", "settings"]) {
    await page.goto(`/#/${view}`);
    await expect(page.locator("main .view")).toBeVisible();
    await expect(page.locator(".sk")).toHaveCount(0, { timeout: 20_000 });
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1), view).toBe(true);
  }
});
