#!/usr/bin/env python3
"""Generate oracle data from the C Swiss Ephemeris (pyswisseph) for cross-checking the Rust engine.

Output: tests/oracle/limbs_2016_2036.csv with one row per day at 00:00 UT:
jd_ut, sun_sidereal_lon, moon_sidereal_lon, ahmedabad_sunrise_jd, ahmedabad_sunset_jd

Optional argument: output path (the nightly job writes to a temp file and runs scripts/compare_oracle.py).
Run: python3 -m venv /tmp/venv && /tmp/venv/bin/pip install pyswisseph && /tmp/venv/bin/python scripts/gen_oracle.py
The C library is only used for testing and is never shipped.
"""
import sys

import swisseph as swe

FLAGS = swe.FLG_MOSEPH | swe.FLG_SIDEREAL | swe.FLG_SWIEPH * 0
swe.set_sid_mode(swe.SIDM_LAHIRI)
GEO = (72.5714, 23.0225, 49.0)  # Ahmedabad lon, lat, height
IST = 5.5 / 24.0

start = swe.julday(2016, 1, 1, 0.0)
end = swe.julday(2036, 12, 31, 0.0)
rows = []
jd = start
while jd <= end:
    sun = swe.calc_ut(jd, swe.SUN, FLAGS)[0][0]
    moon = swe.calc_ut(jd, swe.MOON, FLAGS)[0][0]
    # Sunrise/sunset of the IST civil day containing this 00:00 UT + 5.5h.
    local_midnight_ut = jd - IST + 1.0 if False else jd + 0.0  # start search at 00:00 UT of that row
    rise = swe.rise_trans(jd - IST, swe.SUN, swe.CALC_RISE, GEO, 1013.25, 15.0, swe.FLG_MOSEPH)[1][0]
    sset = swe.rise_trans(jd - IST, swe.SUN, swe.CALC_SET, GEO, 1013.25, 15.0, swe.FLG_MOSEPH)[1][0]
    rows.append(f"{jd:.1f},{sun:.8f},{moon:.8f},{rise:.8f},{sset:.8f}")
    jd += 1.0
out = sys.argv[1] if len(sys.argv) > 1 else "tests/oracle/limbs_2016_2036.csv"
with open(out, "w") as f:
    f.write("jd_ut,sun_sid,moon_sid,sunrise_jd,sunset_jd\n")
    f.write("\n".join(rows) + "\n")
print(len(rows), "rows")
