# Launch channels and sequencing

Rule: the owner posts everything. Drafts only here. Be a guest in communities: ask admins first, post once, never spam,
no incentives, say it is free, open source and a soft launch asking for date corrections.

## Phases
| Phase | When | Who | Success signal (qualitative, no tracking needed) |
|---|---|---|---|
| 0 Family check | before anything | Saumil + family | each person checks a month against a printed panchang (05); fixes merged |
| 1 Friends and family beta | after v1 web is deployed | 20-30 people, WhatsApp | people install the PWA, send corrections, say they would use it weekly |
| 2 Community soft launch | Phase 1 corrections done | 3-5 friendly groups | issues and messages from people the owner does not know |
| 3 Google Play closed test then production | after K ships | same groups + diaspora | store feedback, Play pre-launch report clean |
| 4 Open-source and tech audiences | after 2-3 releases are stable | public | stars, contributors, translators |

## Channels
**WhatsApp (primary).** Short message with a link to the web app; ask for one favour: check this month against your almanac.
Use the `.ics` link and a screenshot. One group at a time, with admin consent. WhatsApp link previews read Open Graph tags: workstream B owns the share image.

**Community and religious bodies (ask first).** Jain sanghs and upashrays, Swaminarayan and Vaishnav temple trusts, Gujarati samajs and
mandals, NRI associations (for example Gujarati Samaj groups in the UK, US, Canada, East Africa, Gulf, Australia, Singapore),
Gujarati language schools and Sunday schools, university Gujarati societies. Offer: a printable monthly view and a request for date review, not a sales pitch.
Respect each tradition: let sect leaders see the Jain and Vaishnav assumptions in `docs/REVIEW.md` before promotion.

**Gujarati media (pitch once the app is stable).** Gujarati newspapers' digital desks, community radio, diaspora magazines and YouTube creators. Pitch angle: a volunteer-built, free, ad-free Gujarati panchang, open source.
Press note template below. Do not name outlets or journalists in this repo.

**Developer and open-source audiences.**
- Show HN and r/rust: the angle is a Rust Swiss Ephemeris port for a Panchang, Leptos PWA, Tauri shells, honest accuracy notes. Read each site's self-promotion rules before posting.
- This Week in Rust: submit via their GitHub submission process after a tagged release.
- Product Hunt: only after the Play store listing exists; schedule when the owner can answer comments all day.
- AlternativeTo and similar directories: add as an alternative to other Panchang apps with a factual description.
- awesome-lists (Rust, calendars, Indian software): open a PR to each list with one line.

## Message drafts

WhatsApp (English):
> Namaste! I built a free Gujarati Panchang app: tithi, festivals, choghadiya, works offline, no ads. It is new, so please check this month against your almanac and tell me anything that looks wrong. Link: <URL>

WhatsApp (Gujarati):
> નમસ્તે! મેં મફત ગુજરાતી પંચાંગ બનાવ્યું છે: તિથિ, તહેવાર, ચોઘડિયાં, ઑફલાઇન ચાલે, જાહેરાત નથી. નવું છે, તેથી આ મહિનો તમારા પંચાંગ સાથે મેળવી જુઓ અને કંઈ ખોટું લાગે તો જણાવજો. લિંક: <URL>

Admin ask:
> May I share a free Gujarati calendar with the group? It is non-commercial and open source. I would value your sangh's help in checking festival dates.

Press note (outline): who built it and why; what it does; what is free and promised (no ads, no tracking); how dates are checked and how to report a wrong one; link; contact. Include one honest line: "Dates are computed and still being verified."

Show HN title: "Show HN: KalaChakra, an open-source Gujarati Panchang in Rust (Swiss Ephemeris, Leptos, Tauri)".

## Calendar of launch moments (verify each date from KalaChakra's own output for the launch year before using)
| Moment | Why it matters | Use |
|---|---|---|
| Uttarayan / Makar Sankranti (mid-January) | high family-sharing moment; short, fun | quick share graphic, if v1 is ready |
| Maha Shivratri, Holi (Feb-Mar) | festival lookups spike (do not claim data) | feature the festival view; mind Holika Dahan caveat in REVIEW.md |
| Chaitra Navratri / Gujarati and Hindu new-year cycle (Mar-Apr) | | |
| Akshaya Tritiya, Paryushan (Jain) | Jain audience moment | Jain sangh outreach; confirm sect dates first |
| Navratri and Dussehra (Sep-Oct) | peak Gujarati cultural moment, large diaspora events | main promotion window if Play is live |
| Diwali, Gujarati New Year (Bestu Varas), Bhai Bij (Oct-Nov) | peak calendar usage and sharing | "new year, new calendar" campaign; keep Bhai Bij caveat visible |

Today is mid December 2026: realistic sequence is Phase 0 and 1 now, Phase 2 around Uttarayan 2027 if corrections land, Play store before Navratri 2027, and the big push around Navratri to Diwali 2027. This is a suggestion; the owner decides.

## Risks
- Wrong date goes viral in a community: mitigate with Phase 0/1, REVIEW.md transparency, fast correction.
- Looking like spam in groups: one post per group, admin consent, no reposting.
- Sect sensitivity: always label which tradition a date follows.
