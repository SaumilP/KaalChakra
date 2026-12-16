# Community date-review programme

Accuracy is the product. This process turns family and volunteers into verifiers without needing an astronomer.

## Roles
- **Owner (Saumil):** triages, decides on judgement calls, publishes corrections.
- **Reviewers (family, volunteers):** compare dates against a printed or trusted almanac they own, in a named city.
- **Maintainers (code):** fix engine or data; add a fixture with a cited public source (a fact, never copied text) per CLAUDE.md.

## Review cycle
1. **Pick a batch**: one city, one Gujarati month. Start with Ahmedabad and Vadodara, then one diaspora city (London or New York).
2. **Compare** per day: tithi at sunrise, nakshatra, festivals, and sunrise or sunset times (within a minute or two is fine).
3. **Report** differences using the wrong-date form ([issue-template-wrong-date.yml](issue-template-wrong-date.yml)) or WhatsApp to the owner, who files the issue. Include almanac name, edition and city, never a photo of copyrighted pages in the repository.
4. **Triage labels:** `date-wrong` (engine or data bug), `judgement-call` (almanacs legitimately differ, document in REVIEW.md and decide on a default and a sect filter), `almanac-error` (other source wrong), `needs-source`.
5. **Fix and prove:** add the fixture, run the oracle and festival tests, mention the issue in the commit.
6. **Close the loop:** reply to the reporter with the outcome and thank them (below).

## Tracking sheet (copy to a spreadsheet; keep reviewer names out of the repo unless they consent)
| Month | City | Reviewer | Almanac used | Days checked | Differences | Issues | Status |
|---|---|---|---|---|---|---|---|

Target before wide promotion: every month of the launch year reviewed for Ahmedabad by at least one person, and at least one month
for each overseas city the app promotes. Do not publish the claim "verified" until that is true; until then say "computed, community review in progress".

## Acknowledgement policy
- Credit by first name or chosen handle in `docs/CONTRIBUTORS.md` (opt-in; the file can be created when the first person agrees) and in release notes.
- Never publish personal details. Ask consent in writing in the thread.
- Reviewers of Jain or sect-specific dates are credited as such, so users know the basis.
- No payments, gifts or incentives: keeps the project non-commercial and the data unbiased.

## Wrong date form
The GitHub issue form draft is in [issue-template-wrong-date.yml](issue-template-wrong-date.yml). Workstream I owns `.github/`, so this PR does not add it there; copy it to `.github/ISSUE_TEMPLATE/wrong-date.yml` when I merges. The app's day sheet can link to the form (UI workstream backlog item for A).
