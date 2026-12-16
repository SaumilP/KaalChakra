import { expect, test } from "@playwright/test";

// The Today sky follows the selected city's local time, not the browser's. At 16:30 UTC on 16 Dec 2026 it is 22:00 in
// Ahmedabad (night) but 16:30 in London, which is within the hour after sunset (dusk).
const INSTANT = new Date("2026-12-16T16:30:00Z");

async function phaseFor(page: import("@playwright/test").Page, city: string): Promise<string | null> {
  await page.addInitScript((c) => {
    localStorage.setItem("kc_lang", "en");
    localStorage.setItem("kc_city", c);
  }, city);
  await page.clock.setFixedTime(INSTANT);
  await page.goto("/#/today");
  await page.waitForSelector(".sky");
  return page.getAttribute(".sky", "data-phase");
}

test("sky phase follows the selected city's local time", async ({ page }) => {
  expect(await phaseFor(page, "ahmedabad")).toBe("night");
});

test("the same instant is dusk in London", async ({ page }) => {
  expect(await phaseFor(page, "london")).toBe("dusk");
});

test("sky is decorative: hidden from assistive tech, with the date panel still a button", async ({ page }) => {
  await phaseFor(page, "ahmedabad");
  expect(await page.getAttribute(".sky", "aria-hidden")).toBe("true");
  await expect(page.locator("button.hero")).toBeVisible();
});

test("reduced motion stops every sky animation", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await phaseFor(page, "ahmedabad");
  const running = await page.evaluate(() =>
    document.getAnimations().filter((a) => a.playState === "running" && (a.effect as KeyframeEffect)?.target?.closest(".sky")).length,
  );
  expect(running).toBe(0);
});
