# Engine Assumptions

This document catalogues every assumption the library makes — algorithmic, calendrical, astronomical, and behavioural. A developer integrating this library or extending it should read this before filing a bug or changing core logic.

---

## 1. Calendar Data

### 1.1 Supported range: BS 1975–2100

All BS ↔ AD conversion depends on a pre-computed table of anchor points (first day of each BS year in Gregorian) and the 12 month lengths per year. That table covers **BS 1975–2100 only** (AD 1918–2044). Any date outside this range throws `YorionError::CalendarDataNotFound`.

Source: `data/bs_calendar_data.json`, embedded at compile time via `build.rs`.

### 1.2 Month lengths are tabular, not formulaic

They vary from year to year (29–32 days). The library treats the embedded table as ground truth, and any error in it propagates into every conversion and recurrence.

Through **BS 2083** the table is the published calendar. A Surya Siddhanta calculation of the sankrantis reproduces 1,293 of those 1,308 month starts; the rest differ by one day, nearly all with the sankranti within half an hour of the deciding moment. The rule is: a month starts on the day of its sankranti, counted from solar midnight, except that Shrawan starts the day before when the sankranti falls before sunrise, and Magh the day after when it falls after sunset.

**From BS 2084 the table is a projection.** The official panchanga of a year is published shortly before it starts. The same calculation disagrees with 64 of the 204 projected month starts of 2084–2100, so expect the lengths to change, and treat BS dates past 2083 as provisional (`is_official = false` on generated instances).

### 1.3 BS year ≈ AD year + 57

The conversion service seeds its search with `bs_year ≈ ad_year + 57`. The actual offset drifts slightly around the New Year boundary (before/after 1st Baisakh), so the algorithm also tries `bs_year - 1` as a fallback. The +57 approximation is never used directly as a result — only as a starting point for the anchor-point lookup.

Source: `services/conversion.rs:35`.

### 1.4 BYMONTHDAY=32 is the last-day sentinel

A recurrence rule of `BYMONTHDAY=32` is interpreted as "the last day of every month" because no BS month has more than 32 days. The value is clamped to the actual month length at expansion time. This convention is intentional but not part of the RFC 5545 standard.

Source: `services/instance_generator.rs:265`.

---

## 2. Astronomical Calculations

### 2.1 Ayanamsa: computed Lahiri (linear model)

All sidereal longitude conversions (zodiac, nakshatra, yoga) subtract the **Lahiri (Chitrapaksha) ayanamsa**, computed per date with a linear model: 23°51′11.5″ at the J2000.0 epoch, accumulating ~50.29″ per Julian year. Across the supported range (BS 1975–2100) the model is accurate to well under 0.01°.

This replaced an earlier fixed 24.0° approximation, which was ~0.25° off near the range edges — enough to misassign signs and nakshatras near boundaries. Tithi and karana are unaffected by the ayanamsa either way (they depend on the moon−sun *difference*, from which the ayanamsa cancels).

**The tradition is not configurable.** If a tradition uses a different ayanamsa (Raman, Krishnamurti, etc.) the results will differ. `AstronomicalService::ayanamsa(jd)` exposes the value used.

Source: `services/astronomical.rs` (`ayanamsa`, `LAHIRI_AYANAMSA_J2000`).

### 2.2 Tithi = one-twelfth of the moon-sun elongation cycle

Each tithi spans exactly **12°** of moon-sun elongation. Tithi index = `floor(elongation / 12°) + 1`. This is the standard Vedic definition and is mathematically correct; the approximation here is purely in the planetary positions (see §2.5).

Source: `services/astronomical.rs:127`.

### 2.3 Nakshatra divisions are equal (13°20′ each)

The library divides the ecliptic into **27 equal segments** of 360°/27 ≈ 13.333° each. Some traditions use unequal nakshatra widths. Equal divisions are used universally in software calendar implementations and differ from the unequal scheme only at nakshatra boundaries.

Source: `services/astronomical.rs:318`.

### 2.3a Yoga and Karana complete the five angas

The engine computes all five panchanga angas: tithi, vara (weekday), nakshatra, **yoga** (27 equal divisions of the summed sun+moon sidereal longitudes) and **karana** (half-tithi; 60 half-tithis mapped onto 7 movable + 4 fixed karanas, with Kimstughna at the first half of Shukla Pratipada). Both are part of `DailyAstroInfo` and the month-calendar output.

The end time of the sunrise tithi is exposed via `CalendarEngine::get_tithi_end` / `AstronomicalService::find_tithi_end` (Newton steps at the mean elongation rate to the next 12° boundary, to within 10⁻⁶°).

### 2.4 New-moon and tithi-boundary searches step at the mean rate of 12.19°/day

The new-moon (Amavasya) finders and the tithi-end finder share one search: estimate the instant from the remaining elongation, then repeat `jd += remaining_angle / 12.19`, where 12.19°/day is the mean moon–sun elongation rate. The true rate stays within about a fifth of the mean, so every step shrinks the error at least five-fold and the step may go backwards as well as forwards. Nothing is clamped: a clamped forward-only step is what made the earlier search stop short of, or jump over, a new moon.

The search stops when the elongation is within **10⁻⁶°** of the target (under a hundredth of a second of time) and returns an error if it has not converged after 50 steps. A start that already lies on a new moon is returned as its own next and previous new moon.

Source: `services/astronomical.rs:266–313`.

### 2.5 Planetary positions from VSOP87 (Sun) and ELP-2000/82 (Moon)

These are used for locations that do **not** follow Nepal's calendar. Where `follow_nepal_social_calendar` is set, §2.8 applies.

The `astro` crate implements these theories. VSOP87 is accurate to ~1 arcsecond for the Sun over the period AD 1900–2100. ELP-2000/82 is accurate to ~10 arcseconds for the Moon. Tithi assignment near a boundary (where the elongation is close to a multiple of 12°) can differ by ±1 tithi from a reference calendar using higher-precision ephemeredes.

### 2.6 All astronomical calculations use noon UTC as the reference moment for zodiac/nakshatra

When computing zodiac sign or nakshatra for a date (not at sunrise), the engine uses `date + 12:00:00 UTC` as the reference moment. For tithi, the reference is local sunrise (see §2.7).

Source: `core_api.rs:103, 110, 117`.

### 2.7 Tithi is determined at local sunrise

The tithi assigned to a calendar day is the tithi active at the moment of **local sunrise** at the given location. This is the standard Hindu calendar convention. If a tithi begins or ends during daylight hours, only the sunrise-tithi is recorded for that day.

A tithi recurrence gives every tithi exactly one day, as the official panchanga does:

- **Normally** the day whose sunrise it is current at.
- **A4 — Tithi Kshaya (no sunrise has it):** the day the tithi begins; the instance carries the skipped tithi. The BS 2083 panchanga prints Navami Shraddha on 4 October 2026, whose sunrise tithi is Ashtami.
- **A3 — Tithi Vriddhi (two sunrises have it):** the first day, but the second for Ekadashi. The same panchanga prints Ekadashi for 19 and 20 Falgun and Vijaya Ekadashi on the 20th. A series that starts on the second day keeps that day.

`get_tithi` still names the sunrise tithi, so a skipped tithi is no day's `get_tithi`.

A rule can name another time of day with `X-TITHITIME` (see the BS-RRULE specification, §6.7). The corrections in `tithi_exceptions.csv` are of the sunrise tithi, so they are not used for it. Two observances need it:

- **Purnima fasts** go by the evening. In the published calendars of BS 2078–2083 about four in ten are marked on the day before the sunrise Purnima.
- **Death anniversaries:** shraddha follows the tithi current at midday or in the afternoon, which on about a quarter to a third of days is not the sunrise tithi. A rule that goes by sunrise can be a day later than the panchanga's.

Source: `services/astronomical.rs:138–149`, `services/instance_generator.rs:493–502`.

### 2.8 Nepal's calendar is calculated by the Surya Siddhanta

The Nepal Panchanga Nirnayak Vikas Samiti requires the panchanga section of every almanac to be calculated by the Saura method (सौरोक्त पद्धति; notices for BS 2083 and 2084). Where a location sets `follow_nepal_social_calendar`, the tithi, nakshatra, yoga, karana, sun and moon signs, tithi end times and lunar months all come from it. Modern positions put a tithi's end up to several hours elsewhere, which changes the sunrise tithi on about one day in ten.

The constants are the text's, with one traditional correction: the moon's apogee makes 488,199 turns in an age instead of 488,203. With it, the calculated end times equal the printed ones of the official BS 2083 panchanga to the minute; without it they are up to 16 minutes off. The published tithis of BS 2068, 2072, 2076, 2078, 2081, 2082 and 2083 are reproduced on every day without any correction.

Sunrise is still the modern one (§2.7), about three minutes before the printed time. Moving it by more than a minute either way makes the match with the published tithis worse.

`get_sun_zodiac`, `get_moon_zodiac`, `get_nakshatra`, `get_yoga` and `get_karana`, which take no location, keep modern positions at noon UTC. Use `get_daily_astro_info` for Nepal's values.

Source: `services/surya_siddhanta.rs`, `tests/official_panchanga.rs`.

---

## 3. Location

### 3.1 Kathmandu is the hardcoded default for tithi calculations

When `CalendarEngine::get_tithi()` is called, the location defaults to `Location::KATHMANDU` (27.7172°N, 85.3240°E, +5:45 UTC). All callers of the WASM or UniFFI APIs that do not supply a location receive Kathmandu-based tithi results.

Source: `core_api.rs:95–96`, `domain/tithi.rs:411–417`.

### 3.2 Timezone is a fixed offset in minutes

The `Location` struct stores `timezone_offset_mins: i32`. There is no DST support. Kathmandu is +345 minutes (+5:45) year-round, which is correct for Nepal (Nepal does not observe DST). For locations that do observe DST the caller must supply the correct offset for the date in question — the library never adjusts it.

### 3.3 Nepal social calendar flag controls whether overrides apply

`Location.follow_nepal_social_calendar: bool` gates the tithi override table (§6). It defaults to `true` for `Location::KATHMANDU` and `false` for all other predefined and custom locations. A caller using a custom Kathmandu-area location constructed manually must set this flag to `true` explicitly to receive override-corrected tithis.

Source: `adapters/static_overrides.rs:28`, `domain/tithi.rs:449`.

---

## 4. Recurrence Rules

### 4.1 Week starts on Sunday (SU = 0)

All weekday arithmetic uses Sunday = 0, Monday = 1, …, Saturday = 6. This matches ISO weekday codes used in most iCalendar implementations but differs from ISO 8601 (which defines Monday = 1). There is no option to change this.

Source: `domain/recurrence/rrule_parser.rs:157–172`, `services/instance_generator.rs:231`.

### 4.2 FREQ=MONTHLY with BYMONTH is a *limit*, not an expand

For monthly frequency, `BYMONTH` filters out months that do not match; it does not generate additional months. For yearly frequency, `BYMONTH` *replaces* the month of the anchor date. This follows RFC 5545 §3.8.5.

### 4.3 TithiRecurrenceRule defaults skip_adhik = true

Unless explicitly set to `false`, tithi recurrence rules skip occurrences that fall in an adhik masa (intercalary lunar month). The skip is honoured by the `TithiInstanceGenerator` path, which is the engine's only tithi-expansion path. (A legacy duplicate in `InstanceGenerator` that ignored the flag has been removed.)

Source: `domain/recurrence/tithi_rules.rs:49`, `services/tithi_generator.rs:149`.

### 4.4 Bare tithi name (e.g. "EKADASHI") defaults to the Shukla variant in the parser

When a tithi name is given without a paksha qualifier in the RRULE string (`X-TITHI=EKADASHI`), the parser resolves it to the Shukla variant. However, `TithiRecurrenceRule::ekadashi()` sets `paksha_filter = None`, which means both pakshas match at evaluation time. The asymmetry is in the parser only; the rule struct stores the intent correctly.

Source: `domain/tithi.rs:341–357`, `domain/recurrence/tithi_rules.rs:68–79`.

### 4.5 Lunar month and adhik detection work per lunation and are cached

`lunation_containing()` finds the new moons on both sides of an instant. The lunation is numbered by the sun's sidereal sign at its first new moon and is adhik when the sun is in the same sign at both. When the sun enters two signs in between (kshaya), the lunation answers to both months. `TithiInstanceGenerator` names the lunar month from it as Nepal's panchanga does (purnimanta): the bright half carries the lunation's number, the dark half the next month's, and an adhik lunation keeps its own number for both halves (`bs-rrule-spec.md` §6.3). The lunation is reused until a day falls outside it.

A day's lunation is looked up at the full moon its sunrise tithi belongs to (`mid_lunation_jd`), not at the sunrise instant. The sunrise tithi follows the published table where one exists, and next to a new moon the table and the computed new-moon instant can put the same sunrise on different sides of it.

Source: `services/astronomical.rs:316–345`, `services/tithi_generator.rs:16–135`.

### 4.6 AD recurrence rules are pass-through to the `rrule` crate

`AdRecurrenceRule` stores the raw RRULE string and delegates entirely to the `rrule` v0.14 crate for expansion. All RFC 5545 semantics (EXDATE, RDATE, BYYEARDAY, BYWEEKNO, etc.) are the `rrule` crate's responsibility. The BS engine does no AD-specific validation beyond checking that the string is parseable.

### 4.7 Instance generation is capped at 10,000 occurrences — as an error

`generate_bs_instances_with_clamp()` aborts the expansion after 10,000 instances with `BsCalendarError::InstanceLimitExceeded`. This is a safety guard against unbounded rules (no COUNT, no UNTIL, huge window). It is a hard error, not a silent truncation: a clipped list would be indistinguishable from a complete one. Callers must bound the rule with `COUNT`/`UNTIL` or a smaller window.

Source: `services/instance_generator.rs` (`MAX_INSTANCES`).

---

## 5. Day Clamping (A1 / A2)

### A1 — Non-existent BYMONTHDAY target

When a `BsRecurrenceRule` specifies `BYMONTHDAY=30` and the target month has only 29 days, the occurrence is moved to day 29. The engine signals this by returning `Some(intended_unclamped_date)` alongside the real date in `generate_bs_instances_with_clamp()`. `CalendarEngine::generate_event_instances()` stores this on the resulting `EventInstance` as `is_exception = true` and `original_date = Some(intended)`.

This is silent to callers of `generate_bs_instances()` (the non-clamp variant) — they receive only the clamped date with no indication it was adjusted.

### A2 — Two BYMONTHDAY values clamp to the same day

If `BYMONTHDAY=30,31` is used for a 29-day month, both targets clamp to day 29. The de-duplication step produces one instance, not two. The instance carries the A1 signal for the first target; the second target is silently discarded.

Source: `services/instance_generator.rs:287–295`.

---

## 6. Tithi Overrides

### 6.1 Purpose

The calculated tithi (§2.8) disagrees with the published calendar on a few dates. The override table records known discrepancies and forces the correct value.

### 6.2 Source

Overrides are loaded from `data/tithi_exceptions.csv` at compile time. The CSV has eight columns — `BS Date, AD Date, Published Tithi, Published Paksha, Published Tithi Day, Generated Tithi, Generated Paksha, Generated Tithi Day` — capturing both the published-almanac value and the engine's astronomical (Generated) value for each diverging date. The build script reads the `AD Date` and `Published Tithi` columns and generates a static Rust array `TITHI_OVERRIDES: [((i32, u8, u8), Tithi); N]` mapping the Gregorian date to the almanac tithi.

There are **9 entries**, all in BS 2079 and 2080. BS 2081, 2082 and 2083 need none.

Source: `build.rs:166–222`, `adapters/static_overrides.rs`.

### 6.3 Coverage gap after BS 2083

The reference almanac covers tithi data only through BS 2083 (AD ~2027) — the last reference file is `tests/data/calendar/calendar_2083.csv`, exposed as `core_api::TITHI_VERIFIED_THROUGH_BS`. Override entries beyond this date cannot be verified against an authoritative source. After BS 2083, tithi values come from the calculation alone, which has needed no correction since BS 2081. They stay marked provisional until checked.

This gap is **not** closed automatically as time passes. It must be extended each year when a new official patro is published: add the new `calendar_20XX.csv`, regenerate `tithi_exceptions.csv` (`cargo run --example gen_tithi_exceptions`), and bump `TITHI_VERIFIED_THROUGH_BS`. See [CONTRIBUTING.md → Yearly maintenance](../CONTRIBUTING.md#yearly-maintenance-refreshing-tithi-data-when-a-new-almanac-is-published) for the full runbook. The month lengths of the new year must be checked in the same step (§1.2).

### 6.4 Override is checked before astronomical calculation

When `follow_nepal_social_calendar = true`, the override table is consulted first. If an entry exists for the date, it is returned immediately without performing any astronomical computation. The `is_overridden` flag on `DailyAstroInfo` and `CalendarDay` is set to `true` in this case.

Source: `services/astronomical.rs:109–115`.

---

## 7. Data Integrity

### 7.1 Calendar data is trusted without runtime validation

The embedded `CALENDAR_DATA` array is generated from `bs_calendar_data.json` at build time with no cross-validation at runtime. A corrupt or incorrect `bs_calendar_data.json` will produce incorrect conversions silently.

### 7.2 Tithi overrides are trusted without verification

The override table is applied unconditionally when the location flag is set. There is no runtime check that the override value is plausible (e.g. that the neighbouring tithis are consistent). An incorrect override entry silently propagates into all downstream calculations.

### 7.3 Build-time generation requires correct Tithi names in the CSV

`build.rs` calls `Tithi::from_name()` for each row in `tithi_exceptions.csv`. An unrecognised tithi name causes a **build-time panic**, not a compile error. The error message names the offending row.

Source: `build.rs:198–202`.

---

## 8. API / Serialization

### 8.1 RRULE strings are the serialization format for recurrence rules

`BsRecurrenceRule` and `TithiRecurrenceRule` implement `Serialize`/`Deserialize` as plain strings in BS-RRULE v2.0 format. Any storage layer (database column, JSON field) that holds a recurrence rule holds a string. There is no binary or structured serialization.

### 8.2 BS dates in RRULE strings are always YYYYMMDD

Both `DTSTART` and `UNTIL` use the compact 8-digit format with no separators, no time component, and no timezone suffix. The date is always a BS calendar date in the BS and PANCHANGA families.

### 8.3 FREQ is always MONTHLY in PANCHANGA rules

`TithiRecurrenceRule::to_rrule()` hard-codes `FREQ=MONTHLY` in the serialized string regardless of the actual recurrence pattern. This is a placeholder; the frequency is not used by the tithi generator (which iterates day-by-day). Parsers must not infer "once per month" semantics from this field in a PANCHANGA rule.

Source: `services/tithi_generator.rs` (day-by-day loop), `domain/recurrence/rrule_parser.rs:460`.

---

## 9. Error Handling Gaps

The following cases are handled by `unwrap()` or equivalent and will panic on unexpected input:

| Location | Input | Why it is considered safe |
|---|---|---|
| `astronomical.rs:39` | `date.and_hms_opt(12, 0, 0)` | Noon on a valid `NaiveDate` is always representable |
| `astronomical.rs:40` | `.and_local_timezone(Utc)` | UTC has no ambiguous or non-existent times |

The former hand-rolled `jd_to_utc` in `tithi_generator.rs` (which silently substituted 2000-01-01 on conversion failure) has been replaced by the exact `services::astronomical::jd_to_datetime`, which returns a proper error for out-of-range Julian Days.

These are not defensive unwraps but structural invariants. If the upstream calendar data or JD arithmetic is correct, these cannot fail.
