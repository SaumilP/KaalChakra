import { expect, test } from "@playwright/test";
import { openApp } from "./helpers";

test("manifest is valid and icons resolve", async ({ page, request }) => {
  await openApp(page);
  const res = await request.get("/manifest.webmanifest");
  expect(res.ok()).toBe(true);
  const m = await res.json();
  expect(m.name).toBeTruthy();
  expect(m.start_url).toBeTruthy();
  expect(m.icons.length).toBeGreaterThan(0);
  for (const icon of m.icons) expect((await request.get(icon.src)).ok(), icon.src).toBe(true);
});

test("app shell and already-viewed data work offline", async ({ page, context }) => {
  await openApp(page, "en");
  // Wait for the service worker to take control, then reload once so shell and data are cached.
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
  await page.reload();
  await expect(page.locator(".grid .cell").first()).toBeVisible();
  await page.waitForFunction(() => !!navigator.serviceWorker.controller);

  await context.setOffline(true);
  await page.reload();
  await expect(page.locator(".grid .cell").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.locator("main .state.err")).toHaveCount(0);
  await page.locator(".cell:not(.blank)").first().click();
  await expect(page.locator("aside.sheet.open")).toBeVisible();
  await context.setOffline(false);
});

test("security headers from vercel.json are applied and the CSP is not violated", async ({ page }) => {
  const violations: string[] = [];
  page.on("console", (m) => /content security policy/i.test(m.text()) && violations.push(m.text()));
  const res = await page.goto("/#/month");
  const h = res!.headers();
  expect(h["content-security-policy"]).toBeTruthy();
  expect(h["x-content-type-options"]).toBe("nosniff");
  await expect(page.locator(".grid .cell").first()).toBeVisible({ timeout: 20_000 });
  await page.locator(".cell:not(.blank)").first().click();
  expect(violations).toEqual([]);
});
