import { expect, test } from "@playwright/test";
import { openApp } from "./helpers";

// The reminders card builds the calendar file in the browser: the download must carry an alert on every event, at the
// chosen time, and the page must not call any host other than the site itself.
test("reminders card downloads a calendar file with a day-before alert", async ({ page }) => {
  await openApp(page, "en");
  const hosts = new Set<string>();
  page.on("request", (r) => hosts.add(new URL(r.url()).host));
  await page.goto("/#/settings");
  const card = page.locator(".reminders-set");
  await expect(card).toBeVisible();
  await expect(card.locator("[aria-pressed=true]").first()).toContainText(/evening before/i);
  const [download] = await Promise.all([page.waitForEvent("download"), card.getByRole("button", { name: /download calendar file/i }).click()]);
  expect(download.suggestedFilename()).toBe("kaalchakra-ahmedabad-all-reminders.ics");
  const text = (await (await import("node:fs/promises")).readFile((await download.path())!, "utf8"));
  expect(text).toContain("BEGIN:VCALENDAR");
  expect(text.match(/BEGIN:VEVENT/g)!.length).toBeGreaterThan(50);
  expect(text.match(/BEGIN:VALARM/g)!.length).toBe(text.match(/BEGIN:VEVENT/g)!.length);
  expect(text).toContain("TRIGGER;RELATED=START:-PT5H");
  await expect(card.getByRole("status")).toContainText(/downloaded/i);
  expect([...hosts].every((h) => h === new URL(page.url()).host)).toBe(true);
  // Nothing new is stored on the device.
  const keys = await page.evaluate(() => Object.keys(localStorage));
  expect(keys.filter((k) => k.startsWith("kc_") && !["kc_lang", "kc_city"].includes(k))).toEqual([]);
});

test("reminders card: choosing the morning of the day changes the alert time", async ({ page }) => {
  await openApp(page, "en");
  await page.goto("/#/settings");
  const card = page.locator(".reminders-set");
  await card.getByRole("button", { name: /on the day, 7 am/i }).click();
  const [download] = await Promise.all([page.waitForEvent("download"), card.getByRole("button", { name: /download calendar file/i }).click()]);
  const text = (await (await import("node:fs/promises")).readFile((await download.path())!, "utf8"));
  expect(text).toContain("TRIGGER;RELATED=START:PT7H");
  expect(text).not.toContain("-PT5H");
});
