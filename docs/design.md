# KalaChakra design system (v2)

Source of truth: the `:root` tokens at the top of `apps/web/assets/style.css`. The stack decision is in `docs/adr/0001-ui-stack.md`.

## Principles
1. Readable first: Gujarati text is set in calm faces (Anek Gujarati for headings, Hind Vadodara for body), body at 16px, line height 1.65 for Gujarati.
2. Three clearly separate layers: a light (or dark) glass **top bar**, a vivid indigo to magenta to saffron **hero**, and white **calendar surfaces** on a soft lavender page.
3. Colour never carries meaning alone: festival kinds also differ by label, and every state has text or an icon.
4. Motion is decoration and stops under `prefers-reduced-motion`.

## Colour tokens
| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| `--bg` / `--bg-2` | `#F6F3FC` / `#EEE8FA` | `#0D0919` / `#150F2B` | page |
| `--surface` / `--surface-2` | `#FFFFFF` / `#F3EFFB` | `#1A1432` / `#241C45` | cards, wells |
| `--ink` | `#1B1534` | `#F3EFFF` | text (>= 14:1) |
| `--muted` | `#5B5576` | `#B7AED6` | secondary text (>= 5.5:1) |
| `--primary` (text) / `--primary-solid` | `#4527C8` | `#BBAEFF` / `#6A4DF5` | links, active pills |
| `--accent` | `#C4246A` | `#FF7DAB` | highlights |
| `--saffron` / `--saffron-ink` | `#F97316` / `#B34100` | `#F97316` / `#FFB070` | today ring; text variant for contrast |
| `--teal` | `#0F766E` | `#4FD1BF` | Jain, auspicious |
| `--bad` | `#B42318` | `#FF8F85` | Sundays, inauspicious |
Festival chips: default indigo to magenta, vrat deep orange, Jain teal, holiday red; all carry white text at >= 5:1.

## Type
Scale: 12, 14, 16, 20, 25.6, 35, 67 px (`--t-xs` to `--t-hero`). Display font only for headings and big numerals. English pairs Plus Jakarta Sans.

## Space, shape, elevation, motion
Space 4/8/12/16/24/32. Radius 8/14/22/pill. Elevation `--shadow-1..3`. Motion `--ease: cubic-bezier(.2,.8,.2,1)`, 250 ms.

## Layout
- Phone and tablet (< 900px): sticky top bar, bottom tab bar (Today, Month, Week, Year, Festivals), day details in a modal sheet.
- Tablet landscape (900px+): tabs move into the top bar.
- Desktop (1100px+): calendar plus a persistent day panel.
- Touch targets are at least 44px; the layout has no horizontal scroll down to 320px.

## Views
Today (hero, full detail, coming up), Month (wall calendar, print layout), Week, Year (festival density heat map), Festivals (search, month/year/date-range scope), Day (full page, previous/next day).

## Accessibility
Skip link, `aria-current` on navigation and today, `aria-pressed` on toggles, `aria-live` month announcement, roving tab stop in the month grid
(arrows move by day or week, PageUp/PageDown by month, Home/End to month edges), modal sheet with focus trap, Escape and focus return.
