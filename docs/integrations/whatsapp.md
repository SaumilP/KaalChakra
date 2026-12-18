# WhatsApp integration design

Status: design only. Nothing here sends a message, and no webhook is deployed (see "Why no webhook yet").
Pricing and policy statements are from memory of Meta's public documentation and **must be re-checked before launch**
(`developers.facebook.com/docs/whatsapp`, WhatsApp Business Platform pricing page).

## Goal
Let people get the day's Panchang, a festival reminder or a share card in WhatsApp, in Gujarati, without KaalChakra
storing anything about them, and without ads or a paid service (the project is non-commercial).

## Option 1: manual sharing (ships now, no cost)
The web app's share button builds a link to the preview page `/s/[{lang}/]{city}/{date}` (card: `/share/{city}/{date}[.{lang}].png`) and, on phones, attaches the picture itself through the share sheet. WhatsApp previews the card
inline, so the user sends one picture with the tithi, festival and sunrise. No account, no consent flow, no data held.
Limits: cards exist only for four cities and about 90 days (see `docs/API.md`); other cities share text built from
`today.json`.

## Option 2: a WhatsApp Channel (broadcast, recommended next)
A Channel is a one-way broadcast that people follow; followers are not visible to the admin beyond counts, and followers'
phone numbers are not shared.
- Cost: free. Post a daily card yourself (or paste the day's image and a one-line text) around 06:00 IST.
- One Channel per language works better than mixed posts: "KaalChakra ગુજરાતી" and "KaalChakra English". City matters
  only for sunrise, so a Channel can carry Ahmedabad times and link to the app for other cities.
- Privacy: nothing to collect. Channel admins do not see followers' numbers.
- Limits: no personalisation, and to my knowledge there is no official API to post to Channels, so posting is manual or
  through the admin's own tooling. Re-check this; if an API appears, a scheduled job can push `today.json` and the card.

## Option 3: a Cloud API bot (two-way, per-user city and reminders)
Users message a business number ("Ahmedabad", "આજે", "tomorrow", "STOP") and get a reply with text and the card.
- Needs a Meta Business account, a verified business, a phone number, and an approved message template for any message
  sent outside the 24 hour customer-service window (daily reminders are such messages).
- Cost: replies inside the 24 hour window to a user-initiated message have been free of per-message charge; template
  messages (daily push) are charged per message by category and country. A free-tier allowance exists for service
  conversations. Daily push to thousands of people is therefore **not free**; confirm current rates before deciding.
- Hosting: a webhook that receives messages (HTTPS, signature check with the app secret) and answers by reading the
  static API. A serverless function is enough; the data needs no database.
- Consent and privacy: opt-in only (the user sends the first message; a reminder subscription needs an explicit "reply
  YES"), "STOP" removes them at once, store at most phone number hash, city and language, delete on STOP, never share
  or analyse. Update the privacy page (workstream B) before launch, because `CLAUDE.md` currently limits storage to
  `kc_lang` and `kc_city` in the browser.
- Secrets (access token, app secret, verify token) belong in the host's environment variables, never in git.

## Recommendation
1. Now: Option 1 (already supported by the API).
2. Soft launch: Option 2, two Channels, posted manually; measure followers.
3. Only if people ask for per-city or personal reminders: Option 3, free service replies only (no daily template push)
   until the owner decides on a budget.

## Message formats
- Image: `GET /share/{city}/{date}.png` (or `.en.png`), 1200x630, about 27 KB.
- Text fallback built from `today.json` (Gujarati example): `{weekday}, {d} {month}\n{paksha} {tithi} · {lunar month}\nસૂર્યોદય {sunrise} · સૂર્યાસ્ત {sunset}\n{festivals}`.
  Times are minutes since local midnight; format them yourself (see `docs/API.md`).

## Why no webhook yet
The brief allows a minimal, feature-flagged webhook only if it needs no secrets in the repository. A WhatsApp webhook
always needs an app secret and verify token at runtime, requires a Meta business set-up the owner has not done, and
would add a new serverless surface to `vercel.json` (owned by workstream H) and a new third-party origin (guardrail 4).
It is left for a decision once Option 2 shows demand.
