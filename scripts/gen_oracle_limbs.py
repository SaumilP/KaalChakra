#!/usr/bin/env python3
"""Oracle for tithi/nakshatra/yoga/karana at sunrise, with end times, from the C Swiss Ephemeris (pyswisseph).

Output: tests/oracle/limb_ends_2016_2036.csv, one row per city for every 4th day of 2016-2036:
city,year,month,day,utc_offset_min,sunrise_jd,tithi,tithi_end,nakshatra,nakshatra_end,yoga,yoga_end,karana,karana_end

City coordinates are read from crates/calendar-data/src/lib.rs so the oracle cannot drift from the app. The offset
is the zone's UTC offset at local noon (as the generator uses it). The C library is only used for testing.

Run: python3 -m venv /tmp/venv && /tmp/venv/bin/pip install pyswisseph && /tmp/venv/bin/python scripts/gen_oracle_limbs.py
"""
import re
import datetime as dt
from zoneinfo import ZoneInfo
import swisseph as swe

CITIES = ["ahmedabad", "mumbai", "london", "new_york", "sydney", "nairobi"]
STEP_DAYS = 4
FLAGS = swe.FLG_MOSEPH | swe.FLG_SIDEREAL
swe.set_sid_mode(swe.SIDM_LAHIRI)

src = open("crates/calendar-data/src/lib.rs", encoding="utf-8").read()
geo = {}
for cid in CITIES:
    m = re.search(
        r'id: "%s",.*?longitude: ([-\d.]+),\s*latitude: ([-\d.]+),\s*altitude: ([-\d.]+),\s*tz: "([^"]+)"' % cid,
        src, re.S)
    geo[cid] = (float(m[1]), float(m[2]), float(m[3]), m[4])

SPAN = {"tithi": 12.0, "nakshatra": 360 / 27, "yoga": 360 / 27, "karana": 6.0}


def angle(kind, sun, moon):
    return {"tithi": (moon - sun), "nakshatra": moon, "yoga": sun + moon, "karana": (moon - sun)}[kind] % 360.0


def sun_moon(jd):
    return swe.calc_ut(jd, swe.SUN, FLAGS)[0][0], swe.calc_ut(jd, swe.MOON, FLAGS)[0][0]


def limb(kind, jd):
    """Index (1-based) at jd and the instant it ends (bisection to ~1 ms)."""
    a0 = angle(kind, *sun_moon(jd))
    idx = int(a0 // SPAN[kind]) + 1
    target = (idx) * SPAN[kind]
    f = lambda t: (angle(kind, *sun_moon(t)) - a0 + 360.0) % 360.0  # unwrapped progress since jd
    need = target - a0
    lo, hi = jd, jd + 2.0
    for _ in range(45):
        mid = 0.5 * (lo + hi)
        if f(mid) < need:
            lo = mid
        else:
            hi = mid
    return idx, 0.5 * (lo + hi)


rows = []
start = dt.date(2016, 1, 1)
n = 0
while start.year <= 2036:
    for cid in CITIES:
        lon, lat, alt, tz = geo[cid]
        noon = dt.datetime(start.year, start.month, start.day, 12, tzinfo=ZoneInfo(tz))
        off = int(noon.utcoffset().total_seconds() // 60)
        midnight = swe.julday(start.year, start.month, start.day, 0.0) - off / 1440.0
        rise = swe.rise_trans(midnight, swe.SUN, swe.CALC_RISE, (lon, lat, alt), 1013.25, 15.0, swe.FLG_MOSEPH)[1][0]
        out = [cid, start.year, start.month, start.day, off, f"{rise:.8f}"]
        for kind in ("tithi", "nakshatra", "yoga", "karana"):
            i, e = limb(kind, rise)
            out += [i, f"{e:.8f}"]
        rows.append(",".join(map(str, out)))
    start += dt.timedelta(days=STEP_DAYS)
    n += 1
    while start.year > 2036:
        break
    if start.year > 2036:
        break
with open("tests/oracle/limb_ends_2016_2036.csv", "w") as f:
    f.write("city,year,month,day,utc_offset_min,sunrise_jd,tithi,tithi_end,nakshatra,nakshatra_end,yoga,yoga_end,karana,karana_end\n")
    f.write("\n".join(rows) + "\n")
print(len(rows), "rows")
