import { expect, test, type Page } from "@playwright/test";
import { openApp, pickCity } from "./helpers";

// Date and time trust: rapid city switches, daylight-saving days, polar days, the "Why this date or time?" panel and
// the Pushtimarg - Nathdwara profile (data that still needs a haveli reviewer).

test.use({ serviceWorkers: "block" }); // a worker would answer the fetches before page.route sees them

const slowLondon = (page: Page) =>
  page.route("**/api/v1/london/**", async (route) => {
    await new Promise((r) => setTimeout(r, 1500));
    await route.continue();
  });

// A view, how to know it has data, and a text that differs between Ahmedabad and London.
const VIEWS: [string, string, string][] = [
  ["today", ".bento", ".bento .hero-sun"],
  ["week", ".wk-day", ".wk-day .wk-meta"],
  ["choghadiya/2026-06-10", ".cho-row", ".cho-row .cho-time"],
];

for (const [route, ready, probe] of VIEWS) {
  test(`rapid Ahmedabad, London, Ahmedabad on ${route.split("/")[0]} never leaves London's answer behind`, async ({ page }) => {
    test.setTimeout(90_000);
    await page.clock.setFixedTime("2026-06-10T06:00:00Z");
    await slowLondon(page);
    await openApp(page, "en");
    await page.goto(`/#/${route}`);
    await expect(page.locator(ready).first()).toBeVisible({ timeout: 20_000 });
    const text = async () => (await page.locator(probe).first().innerText()).replace(/\s+/g, " ");
    const ahd = await text();
    await pickCity(page, /London/);
    // In flight: London is named as loading and nothing of Ahmedabad's stays up under it.
    await expect(page.locator(".loading-city")).toContainText("London");
    await expect(page.locator(ready)).toHaveCount(0);
    // Straight back, before London's (delayed) answer has arrived.
    await pickCity(page, /Ahmedabad/);
    await expect(page.locator(ready).first()).toBeVisible({ timeout: 20_000 });
    expect(await text()).toEqual(ahd);
    // London's late answer lands now and must be dropped.
    await page.waitForTimeout(2500);
    expect(await text()).toEqual(ahd);
    await expect(page.locator("#city-btn")).toContainText(/Ahmedabad/);
  });
}

for (const [label, date] of [["spring forward", "2026-03-28"], ["fall back", "2026-10-24"]]) {
  test(`London ${label}: the night choghadiya names the day it ends on`, async ({ page }) => {
    await page.clock.setFixedTime(`${date}T12:00:00Z`);
    await openApp(page, "en", "london");
    await page.goto(`/#/choghadiya/${date}`);
    await expect(page.locator(".cho-row").first()).toBeVisible({ timeout: 20_000 });
    const last = await page.locator(".cho-row .cho-time").last().innerText();
    expect(last).toMatch(/(Sun|Mon|Tue|Wed|Thu|Fri|Sat) \d/);
  });
}

/** Mark days of Ahmedabad's year file as having no sunrise or sunset (midnight sun). */
async function makePolar(page: Page) {
  await page.route("**/api/v1/ahmedabad/2026.json", async (route) => {
    const resp = await route.fetch();
    const body = await resp.json();
    for (const d of body.days) if (d.date >= "2026-06-01" && d.date <= "2026-06-30") d.polar = "midnight_sun";
    await route.fulfill({ response: resp, json: body });
  });
}

test("days with no sunrise or sunset say so instead of showing made-up times", async ({ page }) => {
  await page.clock.setFixedTime("2026-06-10T06:00:00Z");
  await makePolar(page);
  await openApp(page, "en");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".bento .hero-sun")).toContainText("Not available");
  await expect(page.locator(".bento .hero-sun")).not.toContainText(/\d:\d\d/);
  await expect(page.locator(".polar-note").first()).toBeVisible();
  await expect(page.locator(".nowstrip")).toHaveCount(0);
  await expect(page.locator(".view-today .kaalcard")).toHaveCount(0);
  await page.goto("/#/week");
  await expect(page.locator(".wk-day").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".wk-meta").first()).toContainText("Not available");
  await page.goto("/#/choghadiya/2026-06-10");
  await expect(page.locator(".polar-note").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".cho-row")).toHaveCount(0);
});

test("Why this date or time: city, local date, method, tradition and each observance's rule", async ({ page }) => {
  await page.clock.setFixedTime("2026-09-04T06:00:00Z"); // Janmashtami in the engine
  await openApp(page, "en");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  const why = page.locator("#why-time");
  await expect(why).not.toHaveAttribute("open", /.*/);
  await page.locator(".why-link").click();
  await expect(why).toHaveAttribute("open", /.*/);
  const list = why.locator(".why-list");
  await expect(list).toContainText("Ahmedabad");
  await expect(list).toContainText("Asia/Kolkata");
  await expect(list).toContainText("4 September 2026");
  await expect(list).toContainText("Lahiri");
  await expect(list).toContainText("Smarta");
  const how = list.getByRole("link", { name: "How the date is decided" }).first();
  await expect(how).toHaveAttribute("href", /#\/festival\/janmashtami/);
});

test("Pushtimarg - Nathdwara profile is an explicit choice and never claims a haveli date it lacks", async ({ page }) => {
  test.setTimeout(60_000);
  await page.clock.setFixedTime("2026-03-10T06:00:00Z");
  await openApp(page, "en");
  await page.goto("/#/today");
  await expect(page.locator(".bento")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".prof-card")).toHaveCount(0); // off by default
  expect(await page.evaluate(() => localStorage.getItem("kc_profile"))).toBeNull();
  await page.goto("/#/settings");
  await page.getByRole("button", { name: "Pushtimarg - Nathdwara Tippani" }).click();
  expect(await page.evaluate(() => localStorage.getItem("kc_profile"))).toBe("pushtimarg");
  await page.goto("/#/today");
  const card = page.locator(".prof-card");
  await expect(card).toBeVisible({ timeout: 20_000 });
  await expect(card).toContainText("needs review");
  // The Tippani starts on 19 Mar 2026: an Ekadashi before it says there is no haveli date and shows the others only as
  // comparison; the first entry the Tippani covers shows its haveli date with the source.
  await expect(card.locator("li.prof-row").first()).toContainText("Haveli date not confirmed yet");
  await expect(card.locator("li.prof-row").first()).not.toContainText("Haveli date:");
  await expect(card).toContainText("For comparison");
  await expect(card).toContainText("Parana window: not shown");
  const withHaveli = card.locator("li.prof-row").filter({ hasText: "Haveli date:" }).first();
  await expect(withHaveli).toContainText("Nathdwara Tippani VS 2083");
  // Day notes from the Tippani, with the source link.
  await expect(card).toContainText("Haveli notes for the coming days");
  await expect(card).toContainText("Gangaur");
  await expect(card.getByRole("link", { name: "Nathdwara Tippani VS 2083" })).toHaveAttribute("rel", /noopener/);
  // Sources are links that leave the site safely.
  const link = card.getByRole("link", { name: "Source" }).first();
  await expect(link).toHaveAttribute("rel", /noopener/);
  // Later in the year: Ekadashis where the haveli and the engine's Smarta date differ say so.
  await page.clock.setFixedTime("2026-07-01T06:00:00Z");
  await page.goto("/#/today");
  await page.reload();
  await expect(page.locator(".prof-card")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".prof-card")).toContainText("Sources disagree");
  // Reset puts everything back.
  await page.goto("/#/settings");
  await page.getByRole("button", { name: /reset/i }).click();
  expect(await page.evaluate(() => localStorage.getItem("kc_profile"))).toBeNull();
});
