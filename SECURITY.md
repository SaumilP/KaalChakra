# Security policy

KaalChakra is a static site and open-source apps with no accounts, no analytics and no server-side code. The only data stored
on a device is the chosen language and city (`kc_lang`, `kc_city`).

## Reporting a vulnerability
Please report privately through GitHub: <https://github.com/SaumilP/KaalChakra/security/advisories/new>. Do not open a public
issue. You can expect an acknowledgement within a week. This is a volunteer project, so fixes are best effort, but security
reports come first.

## Scope
The website, the static data API and `.ics` feeds, the service worker, and the build and CI configuration. Wrong panchang dates
are accuracy bugs, not vulnerabilities: use the "Wrong date" issue form.

## Supported versions
Only the latest release and `main` are supported.
