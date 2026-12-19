#!/usr/bin/env python3
"""Re-check the Nathdwara Tippani source and report what changed. Standard library only.

  python3 scripts/tippani_watch.py                 compare the live site with the committed snapshot, print a report
  python3 scripts/tippani_watch.py --full          also download the PDF and compare its SHA-256 (monthly CI does this)
  python3 scripts/tippani_watch.py --update        rewrite the snapshot (run it only after a reviewer has looked at a change
                                                   and data/tippani/*.toml has been updated by hand)
  python3 scripts/tippani_watch.py --offline       only compare the committed snapshot with data/tippani/*.toml

Exit codes: 0 nothing changed, 10 something changed (the report says what; with --offline: the data misses a day the
snapshot lists), 2 the site could not be read.

Good manners (see docs/tippani.md): at most one request every 3 seconds, about 25 requests and one 2.5 MB PDF a month,
a User-Agent that names this project, and robots.txt is honoured. Nothing here edits calendar data: a change is a
reason for a haveli reviewer to look, never something to publish automatically.
"""
import argparse, hashlib, html, json, re, sys, time, tomllib, urllib.parse, urllib.request, urllib.robotparser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data/tippani/nathdwara-vs2083.toml"
SNAP = ROOT / "data/tippani/snapshots/nathdwara-web.json"
UA = "KaalChakra-Tippani-Watch/1.0 (+https://github.com/SaumilP/KaalChakra; monthly check, non-commercial, open source)"
DELAY = 3.0
_last = [0.0]
_robots = [None]


def get(url, method="GET", binary=False):
    """One polite request: waits, honours robots.txt, identifies itself."""
    if _robots[0] is None:
        rp = urllib.robotparser.RobotFileParser()
        base = "{0.scheme}://{0.netloc}".format(urllib.parse.urlparse(url))
        rp.set_url(base + "/robots.txt")
        try:
            rp.read()
        except OSError:
            pass
        _robots[0] = rp
    if not _robots[0].can_fetch(UA, url):
        raise SystemExit(f"robots.txt disallows {url}; not fetching")
    wait = DELAY - (time.time() - _last[0])
    if wait > 0:
        time.sleep(wait)
    req = urllib.request.Request(url, method=method, headers={"User-Agent": UA})
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            body = r.read() if method == "GET" else b""
            _last[0] = time.time()
            return (body if binary else body.decode("utf-8", "replace")), dict(r.headers)
    except OSError as e:
        print(f"cannot read {url}: {e}", file=sys.stderr)
        sys.exit(2)


def table_rows(page):
    """Rows of the first table as [iso date, tithi, festival]; the date cell is 'dd/mm/yyyy' plus the weekday."""
    i = page.find("<table")
    out = []
    for tr in re.findall(r"<tr.*?</tr>", page[i:] if i >= 0 else "", re.S):
        c = [html.unescape(re.sub(r"<[^>]+>", "", x)).strip() for x in re.findall(r"<t[dh][^>]*>(.*?)</t[dh]>", tr, re.S)]
        if c and (m := re.match(r"(\d\d)/(\d\d)/(\d{4})", c[0])):
            out.append([f"{m[3]}-{m[2]}-{m[1]}", c[1] if len(c) > 1 else "", c[2] if len(c) > 2 else ""])
    return out


def live(src, full):
    snap = {"month_options": [], "months": {}, "pdf_links": [], "pdf": {}}
    base = src["month_url"]
    first, _ = get(base)
    snap["month_options"] = re.findall(r"\?month=(\d{6})", first)
    for ym in snap["month_options"]:
        page, _ = get(f"{base}?month={ym}")
        snap["months"][ym] = table_rows(page)
    snap["ekadashi"] = table_rows(get(src["ekadashi_url"])[0])
    snap["festivals"] = table_rows(get(src["festival_url"])[0])
    landing, _ = get(base.replace("tippani-month-wise", "utsav-tippani"))
    snap["pdf_links"] = sorted(set(re.findall(r'https://pushtimarg\.net/wp-content/uploads/[^"\']+\.pdf', landing)))
    if src["pdf_url"] not in snap["pdf_links"]:
        snap["pdf_links"].append(src["pdf_url"])
    _, h = get(src["pdf_url"], method="HEAD")
    snap["pdf"] = {"url": src["pdf_url"], "content_length": int(h.get("Content-Length", 0))}
    if full:
        body, _ = get(src["pdf_url"], binary=True)
        snap["pdf"]["sha256"] = hashlib.sha256(body).hexdigest()
    return snap


def diff(old, new, full):
    out = []
    for key in ("month_options", "pdf_links"):
        a, b = set(old.get(key, [])), set(new.get(key, []))
        if a != b:
            out.append(f"- `{key}`: added {sorted(b - a)}, removed {sorted(a - b)}")
    for ym in sorted(set(old.get("months", {})) | set(new.get("months", {}))):
        a = {r[0]: r for r in old.get("months", {}).get(ym, [])}
        b = {r[0]: r for r in new.get("months", {}).get(ym, [])}
        for d in sorted(set(a) | set(b)):
            if a.get(d) != b.get(d):
                out.append(f"- {d}: was `{a.get(d, ['', '', 'absent'])[1:]}`, now `{b.get(d, ['', '', 'absent'])[1:]}`")
    for key in ("ekadashi", "festivals"):
        a = {tuple(r) for r in old.get(key, [])}
        b = {tuple(r) for r in new.get(key, [])}
        for r in sorted(b - a):
            out.append(f"- {key} list, new or changed: {list(r)}")
        for r in sorted(a - b):
            out.append(f"- {key} list, gone or changed: {list(r)}")
    op, np = old.get("pdf", {}), new.get("pdf", {})
    if op.get("content_length") != np.get("content_length"):
        out.append(f"- PDF size {op.get('content_length')} -> {np.get('content_length')}")
    if full and op.get("sha256") and np.get("sha256") and op["sha256"] != np["sha256"]:
        out.append(f"- PDF content changed: sha256 {op['sha256'][:12]}... -> {np['sha256'][:12]}...")
    return out


def coverage(snap, data):
    """Snapshot festival days that the committed day notes do not mention (for the reviewer's to-do list)."""
    have = {d["date"] for d in data["day"]}
    out = []
    for ym, rows in snap.get("months", {}).items():
        for d, tithi, fest in rows:
            if fest and d not in have and d <= data["source"]["covers_to"]:
                out.append(f"- {d}: the month page lists `{fest}` but data/tippani has no note for that day")
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--full", action="store_true", help="download the PDF and compare its hash")
    ap.add_argument("--update", action="store_true", help="rewrite the committed snapshot from the live site")
    ap.add_argument("--offline", action="store_true", help="skip the network; compare snapshot and data only")
    ap.add_argument("--report", help="also write the report to this file")
    a = ap.parse_args()
    data = tomllib.loads(DATA.read_text(encoding="utf8"))
    old = json.loads(SNAP.read_text(encoding="utf8")) if SNAP.exists() else {}
    lines = []
    if a.offline:
        new = old
    else:
        new = live(data["source"], a.full or a.update)
        if not a.full and not a.update and old.get("pdf", {}).get("sha256"):
            new["pdf"]["sha256"] = old["pdf"]["sha256"]  # not re-downloaded this run
        if a.update:
            new["pdf"].setdefault("sha256", data["source"]["pdf_sha256"])
            new["fetched"] = time.strftime("%Y-%m-%d", time.gmtime())
            SNAP.parent.mkdir(parents=True, exist_ok=True)
            SNAP.write_text(json.dumps(new, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
            print(f"snapshot written: {SNAP.relative_to(ROOT)}")
            return 0
        lines += diff(old, new, a.full)
    if new.get("pdf", {}).get("sha256") and new["pdf"]["sha256"] != data["source"]["pdf_sha256"]:
        lines.append("- the PDF hash differs from `pdf_sha256` in data/tippani/nathdwara-vs2083.toml: the booklet was re-issued")
    cov = coverage(new, data)
    changed = bool(lines) or (a.offline and bool(cov))
    report = ["# Nathdwara Tippani watch", ""]
    report.append("Source: " + data["source"]["month_url"] + " (committed snapshot: " + str(old.get("fetched", "none")) + ")")
    report.append("")
    if lines:
        report += ["## Changes on the site since the snapshot", ""] + lines + [""]
        report.append("A haveli reviewer must confirm each change before data/tippani/ or data/profiles/ is touched. "
                      "Nothing was edited or published by this job. After updating the data by hand, run "
                      "`python3 scripts/tippani_watch.py --update` and commit the new snapshot.")
    else:
        report.append("No change on the site since the snapshot.")
    if cov:
        report += ["", "## Month-page days without a day note", ""] + cov
    text = "\n".join(report) + "\n"
    print(text)
    if a.report:
        Path(a.report).write_text(text, encoding="utf8")
    return 10 if changed else 0


if __name__ == "__main__":
    sys.exit(main())
