# Privacy-friendly metrics and the non-commercial stance

## Current position
`CLAUDE.md` guardrails 4 and 5: no analytics, no cookies, only `kc_lang` and `kc_city` in localStorage. Nothing here changes that.
Adding any measurement below needs the owner's approval, a privacy-page update and (for Play and App Store) an unchanged "no data collected" answer where possible.

## What we need to learn
Do Gujarati people use it and come back? Which cities? Which language? Which features are missing? Mostly this can be learned without any measurement.

## Options
| Option | What it gives | Privacy cost | Effort | Recommendation |
|---|---|---|---|---|
| A. No measurement; learn from conversations, feedback form, issues and store reviews | qualitative acceptance, wrong-date reports | none | none | **Phase 1-2 default** |
| B. Server-side request counts from Vercel's built-in aggregate analytics (page views, no cookies, no personal data per Vercel's description; verify current docs and terms) | rough daily visits, country, referrer | aggregate only; no new third-party origin if it is first-party script-free (verify, since a script would break the CSP) | low | Consider only if it needs no script or new origin |
| C. Count static `.ics` and `api/v1` fetches from CDN logs | subscription counts by city | request logs already exist at the host | low | Acceptable if logs are not stored by us; disclose in privacy page |
| D. Self-hosted privacy analytics (for example a cookieless open-source tool) | page views, referrers | needs a server we run, a new origin, CSP change | medium | Not for v1 |
| E. Any third-party tracker, ads SDK, session replay | | breaks the promise | | **Rejected** |

Owner's choice is a decision card in the thread. Recommended: A now, revisit C or B after the Play launch.

## Soft-launch acceptance questions (instead of metrics)
Put these in a short form (an owner-created Google Form or a GitHub Discussion):
1. Which city and language do you use? 2. Did today's tithi and festival match your almanac? 3. What would you use it for weekly? 4. What is missing? 5. Would you recommend it to a family member? (yes/no)

Acceptance bar suggestion for "go broader": at least 30 distinct people give feedback, most reported dates match, and most say they would use it weekly.

## Non-commercial and donation stance (statement to publish on the About page, owner to approve)
> KaalChakra is a free, open-source project built for the Gujarati community. It has no ads, no tracking and no paid features, and it will not sell your data. It is not a business. We do not take payment for dates, and we do not link to astrology or other paid services.

Donations: not accepted at launch. If running costs ever matter (domain, store fees), the owner may open a transparent donation or sponsorship page later; any such change requires the owner's explicit approval, a privacy-page update and care with store policies (donation links in apps are restricted by some stores). Store developer fees are paid by the owner.
