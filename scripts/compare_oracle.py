#!/usr/bin/env python3
"""Compare two oracle CSVs with a tolerance.

Different pyswisseph builds differ in the last printed digit (about 1e-8), so an exact diff gives false alarms.
Fails when any value differs by more than TOL (1e-6 degrees or days, about 0.1 s), far below the engine test limits.
Usage: compare_oracle.py committed.csv regenerated.csv
"""
import sys

TOL = 1e-6
a = open(sys.argv[1]).read().split()
b = open(sys.argv[2]).read().split()
if len(a) != len(b) or a[0] != b[0]:
    sys.exit(f"::error::oracle shape differs ({len(a)} vs {len(b)} lines)")
worst = 0.0
for i, (x, y) in enumerate(zip(a[1:], b[1:]), start=2):
    fx, fy = [float(v) for v in x.split(",")], [float(v) for v in y.split(",")]
    if len(fx) != len(fy) or fx[0] != fy[0]:
        sys.exit(f"::error::oracle row {i} differs: {x} vs {y}")
    worst = max(worst, max(abs(p - q) for p, q in zip(fx[1:], fy[1:])))
    if worst > TOL:
        sys.exit(f"::error::oracle row {i} drifts by {worst}: {x} vs {y}")
print(f"oracle matches within {TOL} (max diff {worst:.2e})")
