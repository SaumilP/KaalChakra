//! Solar and lunar eclipses: global circumstances, local visibility and Sutak windows.
//!
//! Times are Julian Days (UT). Visibility is judged for a [`GeoLocation`]; the Sun or Moon must be above
//! the horizon for part of the eclipse. Sutak follows the common Hindu convention: it starts 12 hours
//! (solar) or 9 hours (lunar) before the first visible contact (`sparsha`) and ends with the last visible
//! contact (`moksha`). Penumbral lunar eclipses have no Sutak because they are not observable.

use crate::{Error, GeoLocation, SwissBackend};
use swisseph::flags::{CalcFlags, EclipseFlags};

/// Which luminary is eclipsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EclipseKind {
    /// Surya grahan.
    Solar,
    /// Chandra grahan.
    Lunar,
}

/// Magnitude class of an eclipse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EclipseType {
    /// Total solar or lunar eclipse.
    Total,
    /// Annular solar eclipse.
    Annular,
    /// Hybrid (annular-total) solar eclipse.
    Hybrid,
    /// Partial solar or lunar (umbral) eclipse.
    Partial,
    /// Penumbral lunar eclipse.
    Penumbral,
}

impl EclipseType {
    /// Stable lowercase id used in the data files.
    pub fn id(self) -> &'static str {
        match self {
            EclipseType::Total => "total",
            EclipseType::Annular => "annular",
            EclipseType::Hybrid => "hybrid",
            EclipseType::Partial => "partial",
            EclipseType::Penumbral => "penumbral",
        }
    }

    fn from_flags(f: EclipseFlags) -> EclipseType {
        if f.contains(EclipseFlags::TOTAL) {
            EclipseType::Total
        } else if f.contains(EclipseFlags::HYBRID) {
            EclipseType::Hybrid
        } else if f.contains(EclipseFlags::ANNULAR) {
            EclipseType::Annular
        } else if f.contains(EclipseFlags::PENUMBRAL) {
            EclipseType::Penumbral
        } else {
            EclipseType::Partial
        }
    }
}

/// How an eclipse looks from one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalEclipse {
    /// What the observer sees (a solar eclipse that is annular or total elsewhere is usually partial here).
    pub kind: EclipseType,
    /// First visible contact (clipped to sunrise or moonrise when the eclipse is in progress).
    pub start: f64,
    /// Greatest eclipse as seen from here (clipped likewise).
    pub max: f64,
    /// Last visible contact (clipped to sunset or moonset).
    pub end: f64,
    /// Umbral (lunar) or solar magnitude at greatest eclipse, 0..~1.1.
    pub magnitude: f64,
    /// Fraction of the Sun's disc covered (solar); 0 for lunar eclipses.
    pub obscuration: f64,
    /// Start of Sutak, if the eclipse observes it.
    pub sutak_start: Option<f64>,
}

/// One eclipse with its global time and, when visible, local circumstances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eclipse {
    /// Solar or lunar.
    pub kind: EclipseKind,
    /// Global type.
    pub typ: EclipseType,
    /// Time of greatest eclipse anywhere on Earth.
    pub greatest: f64,
    /// Local circumstances, `None` when the eclipse cannot be seen from the place.
    pub local: Option<LocalEclipse>,
}

const MOSEPH: CalcFlags = CalcFlags::MOSEPH;

fn nonzero(t: f64) -> Option<f64> {
    (t > 0.0).then_some(t)
}

fn backend(e: swisseph::Error) -> Error {
    Error::Backend(e.to_string())
}

impl SwissBackend {
    /// All eclipses with greatest eclipse in `[from_jd, to_jd]`, with visibility from `loc`, sorted by time.
    /// Eclipses are tropical-independent, so the ayanamsa does not matter here.
    pub fn eclipses(
        &self,
        from_jd: f64,
        to_jd: f64,
        loc: &GeoLocation,
    ) -> Result<Vec<Eclipse>, Error> {
        let geo = [loc.longitude, loc.latitude, loc.altitude];
        let swe = self.swe();
        let mut out = Vec::new();

        let mut t = from_jd;
        loop {
            let g = swe
                .sol_eclipse_when_glob(t, MOSEPH, EclipseFlags::empty(), false)
                .map_err(backend)?;
            if g.time_maximum > to_jd {
                break;
            }
            t = g.time_maximum + 20.0;
            let l = swe
                .sol_eclipse_when_loc(g.time_maximum - 2.0, MOSEPH, geo, false)
                .map_err(backend)?;
            let same = l.time_first_contact < g.time_end + 0.05
                && l.time_fourth_contact > g.time_begin - 0.05;
            let local = same.then(|| {
                let start = nonzero(l.time_sunrise)
                    .filter(|&r| r > l.time_first_contact && r < l.time_fourth_contact)
                    .unwrap_or(l.time_first_contact);
                let end = nonzero(l.time_sunset)
                    .filter(|&s| s > l.time_first_contact && s < l.time_fourth_contact)
                    .unwrap_or(l.time_fourth_contact);
                LocalEclipse {
                    kind: EclipseType::from_flags(l.flags),
                    start,
                    max: l.time_maximum.clamp(start, end),
                    end,
                    magnitude: l.attr.magnitude,
                    obscuration: l.attr.obscuration,
                    sutak_start: Some(start - 0.5),
                }
            });
            out.push(Eclipse {
                kind: EclipseKind::Solar,
                typ: EclipseType::from_flags(g.flags),
                greatest: g.time_maximum,
                local,
            });
        }

        let mut t = from_jd;
        loop {
            let g = swe
                .lun_eclipse_when(t, MOSEPH, EclipseFlags::empty(), false)
                .map_err(backend)?;
            if g.time_maximum > to_jd {
                break;
            }
            t = g.time_maximum + 20.0;
            let typ = EclipseType::from_flags(g.flags);
            let l = swe
                .lun_eclipse_when_loc(g.time_maximum - 2.0, MOSEPH, geo, false)
                .map_err(backend)?;
            let local = ((l.time_maximum - g.time_maximum).abs() < 0.5).then(|| {
                let start = nonzero(l.time_penumbral_begin)
                    .or(nonzero(l.time_moonrise))
                    .unwrap_or(l.time_maximum);
                let end = nonzero(l.time_penumbral_end)
                    .or(nonzero(l.time_moonset))
                    .unwrap_or(l.time_maximum);
                // Sparsha is the first umbral contact that is visible; penumbral eclipses have none.
                let sutak_start = (typ != EclipseType::Penumbral).then(|| {
                    nonzero(l.time_partial_begin)
                        .or(nonzero(l.time_moonrise))
                        .unwrap_or(l.time_maximum)
                        - 0.375
                });
                LocalEclipse {
                    kind: EclipseType::from_flags(l.attr.flags),
                    start,
                    max: l.time_maximum,
                    end,
                    magnitude: l.attr.umbral_magnitude,
                    obscuration: 0.0,
                    sutak_start,
                }
            });
            out.push(Eclipse {
                kind: EclipseKind::Lunar,
                typ,
                greatest: g.time_maximum,
                local,
            });
        }
        out.sort_by(|a, b| a.greatest.total_cmp(&b.greatest));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{calendar_date, julian_day};

    /// Greatest-eclipse dates (UT) and types from NASA's Five Millennium Catalog of Solar and Lunar
    /// Eclipses (eclipse.gsfc.nasa.gov), 2016-2036 sample.
    const NASA: [(EclipseKind, (i32, u32, u32), EclipseType); 12] = [
        (EclipseKind::Solar, (2017, 8, 21), EclipseType::Total),
        (EclipseKind::Solar, (2019, 7, 2), EclipseType::Total),
        (EclipseKind::Solar, (2019, 12, 26), EclipseType::Annular),
        (EclipseKind::Solar, (2023, 4, 20), EclipseType::Hybrid),
        (EclipseKind::Solar, (2024, 4, 8), EclipseType::Total),
        (EclipseKind::Solar, (2026, 8, 12), EclipseType::Total),
        (EclipseKind::Lunar, (2018, 7, 27), EclipseType::Total),
        (EclipseKind::Lunar, (2019, 1, 21), EclipseType::Total),
        (EclipseKind::Lunar, (2021, 11, 19), EclipseType::Partial),
        (EclipseKind::Lunar, (2022, 11, 8), EclipseType::Total),
        (EclipseKind::Lunar, (2025, 9, 7), EclipseType::Total),
        (EclipseKind::Lunar, (2026, 8, 28), EclipseType::Partial),
    ];

    #[test]
    fn matches_nasa_catalogue() {
        let b = SwissBackend::new().unwrap();
        let all = b
            .eclipses(
                julian_day(2016, 1, 1.0),
                julian_day(2036, 12, 31.0),
                &GeoLocation::AHMEDABAD,
            )
            .unwrap();
        // The C Swiss Ephemeris finds 47 solar + 47 lunar eclipses in 2016-2036.
        assert_eq!(all.len(), 94);
        for (kind, (y, m, d), typ) in NASA {
            let e = all
                .iter()
                .find(|e| {
                    let (ey, em, ed, _) = calendar_date(e.greatest);
                    e.kind == kind && (ey, em, ed) == (y, m, d)
                })
                .unwrap_or_else(|| panic!("{kind:?} {y}-{m}-{d} not found"));
            assert_eq!(e.typ, typ, "{kind:?} {y}-{m}-{d}");
        }
    }

    #[test]
    fn ahmedabad_sees_the_2018_blood_moon_and_gets_sutak() {
        // Total lunar eclipse of 2018-07-27: greatest 20:22 UT, i.e. 01:52 IST on the 28th, Moon high in the sky.
        let b = SwissBackend::new().unwrap();
        let all = b
            .eclipses(
                julian_day(2018, 7, 1.0),
                julian_day(2018, 8, 31.0),
                &GeoLocation::AHMEDABAD,
            )
            .unwrap();
        let e = all
            .iter()
            .find(|e| e.kind == EclipseKind::Lunar && e.typ == EclipseType::Total)
            .unwrap();
        let l = e.local.expect("visible from Ahmedabad");
        let ut_hours = (e.greatest - julian_day(2018, 7, 27.0)) * 24.0;
        assert!((ut_hours - 20.37).abs() < 0.05, "greatest {ut_hours} h UT");
        assert!(l.magnitude > 1.5, "umbral magnitude {}", l.magnitude);
        let sutak = l.sutak_start.expect("lunar sutak");
        assert!((l.start - sutak) > 0.3, "sutak starts well before contact");
    }

    #[test]
    fn solar_eclipse_visibility_depends_on_place() {
        // 2019-12-26 annular eclipse: visible from Gujarat (partial, ~Moon near the Sun at 08:00 IST), and
        // the 2024-04-08 total eclipse is not visible from India at all.
        let b = SwissBackend::new().unwrap();
        let find = |y, m, d| {
            b.eclipses(
                julian_day(y, m, d as f64 - 1.0),
                julian_day(y, m, d as f64 + 1.0),
                &GeoLocation::AHMEDABAD,
            )
            .unwrap()
            .into_iter()
            .find(|e| e.kind == EclipseKind::Solar)
            .unwrap()
        };
        let dec = find(2019, 12, 26);
        let l = dec.local.expect("visible from Ahmedabad");
        assert!(l.magnitude > 0.5 && l.obscuration > 0.4);
        assert_eq!(l.kind, EclipseType::Partial);
        assert!(l.end > l.start && (l.start - l.sutak_start.unwrap() - 0.5).abs() < 1e-9);
        assert!(find(2024, 4, 8).local.is_none());
    }
}
