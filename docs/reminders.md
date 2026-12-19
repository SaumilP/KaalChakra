# Reminders and widget snapshots (`crates/reminders`)

One pure-Rust crate shared by the web app, the desktop shell (Tauri), Android (Glance widget plus notifications) and iOS
(WidgetKit plus local notifications). It has no clock, no threads, no time-zone database and no native dependencies, so it compiles
to WebAssembly; the caller passes "now" and the generated day data (`calendar_data::YearData`) already carries each day's UTC offset.

```rust
let reminders = reminders::schedule(&prefs, &years, &festival_catalogue, from_date, now_utc_minutes);
let snapshot  = reminders::snapshot(&prefs, &years, &festival_catalogue, today)?;   // Option: None if `today` is outside the data
let json      = reminders::snapshot_json(&snapshot);
let feed      = reminders::ics::add_alarms(&ics_text, reminders::ics::Trigger::AfterStart(7 * 60));
```

## Preferences (JSON, every field optional)

| Field | Default | Meaning |
| --- | --- | --- |
| `city` | `ahmedabad` | City id (informational; the day data is already for this city) |
| `lang` | `gu` | `gu` or `en` for all generated text |
| `traditions` | `[]` (all) | Wanted festival tags: `hindu`, `gujarati`, `jain` |
| `holidays` | `true` | Include festivals tagged `holiday` whatever `traditions` says |
| `vrats` | ekadashi, amavasya, purnima on; pradosh, sankashti off | Recurring vrats (matched by catalogue id: `ekadashi_*`, `pradosh_vrat`, `sankashti_chaturthi`, `amavasya`, `purnima`) |
| `offsets` | day before 19:00 and day of 07:00 | `[{days_before, at_minute}]`, one reminder per offset per observance |
| `rahu_alert_lead_minutes` | `null` (off) | Notify this long before Rahu kaal starts, every day |
| `daily_summary_at` | `null` (off) | Local minute of a daily tithi, nakshatra, festivals and sunrise summary |
| `quiet_hours` | `null` | `{start, end}` in minutes; may wrap midnight. Reminders move to `end`; Rahu alerts are dropped |
| `look_ahead_days` | `60` | How far ahead to schedule |
| `max_pending` | `60` | Hard cap (iOS allows 64 pending local notifications; Android alarm limits are looser) |

## `schedule` output

A list sorted by time, de-duplicated by `id`, capped at `max_pending` (the earliest are kept), with reminders at or before `now` removed.
Re-run it on app start, when preferences change and when the pending list runs low (a background refresh or the next app open).

```json
{
  "id": "festival:diwali:2026-11-07T19:00",
  "tag": "festival",
  "when_local": "2026-11-07T19:00",
  "when_utc": "2026-11-07T13:30Z",
  "epoch_minutes": 29900970,
  "utc_offset": 330,
  "title": "Diwali (Lakshmi Pujan)",
  "body": "Tomorrow · Sunday, 8 November"
}
```

- `tag` is `festival`, `vrat`, `rahu` or `summary`; apps can cancel or replace a whole group by tag. `id` is stable and unique.
- Schedule by **`when_local`** (wall-clock triggers: iOS `UNCalendarNotificationTrigger`, Android by zone and local time) so a notification
  keeps its wall-clock time across a DST change; use `when_utc` / `epoch_minutes` where only absolute instants are accepted.
- The offset is that of the day the reminder falls on, taken from the day data. Reminders on a day the data does not cover fall back to
  the nearest known day's offset.

## Widget snapshot, version 1

Today plus the next seven days (fewer when the data ends), localised, with ready-formatted text so widgets need no formatting code.
Consumers must ignore unknown fields; breaking changes bump `version`. Typical size is about 3 KB. Times are minutes since local midnight.

```json
{
  "version": 1,
  "city": "ahmedabad",
  "lang": "en",
  "for_date": "2026-11-08",
  "vikram_samvat": "2082",
  "utc_offset": 330,
  "refresh_after_utc": "2026-11-08T18:30Z",
  "days": [
    {
      "date": "2026-11-08",
      "weekday": 0,
      "weekday_name": "Sunday",
      "tithi_index": 29,
      "tithi": "Chaturdashi Krishna",
      "month": "Ashwin",
      "nakshatra": "Swati",
      "sunrise": 409, "sunrise_text": "6:49 AM",
      "sunset": 1078, "sunset_text": "5:58 PM",
      "rahu_start": 994, "rahu_end": 1078, "rahu_text": "4:34 PM – 5:58 PM",
      "festivals": [
        { "id": "diwali", "name": "Diwali (Lakshmi Pujan)", "tags": ["hindu", "gujarati", "jain", "holiday"] }
      ]
    }
  ]
}
```

(Shown with one day and one festival; the real document has up to eight days. Output captured from the generator for Ahmedabad.)
`refresh_after_utc` is the next local midnight: widgets should request a new snapshot then (and when the user changes city, language or filters).
Vrats appear in `festivals` only when enabled in `vrats`; other festivals follow `traditions` and `holidays`.

## iCalendar alarms

The `.ics` generator (crate `gen`, owned by workstream G) writes all-day events. `reminders::ics::add_alarms(feed, trigger)` adds one `VALARM` to
each event that has none and is idempotent. `Trigger::AfterStart(420)` fires at 07:00 that day, `Trigger::BeforeStart(300)` at 19:00 the evening before.
The generator writes a `{tradition}-alarm.ics` twin of every feed with `Trigger::AfterStart(420)` (07:00); static hosting cannot take an `?alarm=` parameter, so it is a separate file.

## Not verified / owner items

- Gujarati wording of the new strings (`tomorrow`, `days_later`, `rahu_alert`) and the reminder body format needs a native reader (add to `docs/REVIEW.md`).
- Notification delivery itself (permissions, Doze, iOS limits) is for workstreams J, K and M; this crate only produces the schedule.

## Web app: reminder file without an account

Settings has a Reminders card. The visitor picks when to be alerted (the evening before at 19:00, the morning before at 07:00,
or the morning of the day at 07:00) and which feed (`all`, `hindu`, `gujarati`, `jain`, `vrat`, `holiday`). The page fetches the
plain `/ics/{city}/{feed}.ics` feed the site already serves, runs `reminders::ics::add_alarms` in the browser and downloads the
result as `kaalchakra-{city}-{feed}-reminders.ics`. Nothing is sent anywhere and nothing is stored (no new localStorage key),
so no privacy update is needed. To add another time, add one row to `WHEN` in `apps/web/src/components/reminders.rs` plus its
label key. Calendar apps often ignore alerts on a subscribed link, so the card tells people to import the file.
