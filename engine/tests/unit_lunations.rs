// New-moon search, adhik months and tithi end times.
//
// The new moons are the published instants of four solar eclipses; the adhik
// months are the ones every published panchanga lists for 2015–2035.

use chrono::{DateTime, Datelike, Duration, TimeZone, Utc};
use yorion_engine::domain::bs_date::BsMonth;
use yorion_engine::services::astronomical::{jd_to_datetime, AstronomicalService, Lunation};

const DAYS_INTO_A_LUNATION: std::ops::RangeInclusive<i64> = 1..=29;

fn utc(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, hour, minute, 0).unwrap()
}

fn published_new_moons() -> [DateTime<Utc>; 4] {
    [
        utc(2017, 8, 21, 18, 30),
        utc(2023, 10, 14, 17, 55),
        utc(2024, 4, 8, 18, 21),
        utc(2026, 8, 12, 17, 37),
    ]
}

fn assert_within_five_minutes(found_jd: f64, published: DateTime<Utc>, context: &str) {
    let found = jd_to_datetime(found_jd).unwrap();
    let off_by = (found - published).num_seconds().abs();
    assert!(
        off_by <= 300,
        "{context}: found {found}, published {published}"
    );
}

fn month_named_by(lunation: &Lunation) -> BsMonth {
    BsMonth::from_u8(lunation.start_sign as u8 + 1).unwrap()
}

fn tithi_index(astro: &AstronomicalService, at: DateTime<Utc>) -> u8 {
    let (sun, moon) = astro.calculate_longitudes_from_jd(astro.get_julian_day(at));
    ((moon - sun).rem_euclid(360.0) / 12.0).floor() as u8
}

#[test]
fn next_new_moon_is_found_from_every_day_of_the_lunation_before_it() {
    let astro = AstronomicalService::new();

    for new_moon in published_new_moons() {
        for days_before in DAYS_INTO_A_LUNATION {
            let from = astro.get_julian_day(new_moon - Duration::days(days_before));
            let found = astro.find_next_amavasya(from).unwrap();
            assert_within_five_minutes(found, new_moon, &format!("{days_before} days before"));
        }
    }
}

#[test]
fn previous_new_moon_is_found_from_every_day_of_the_lunation_after_it() {
    let astro = AstronomicalService::new();

    for new_moon in published_new_moons() {
        for days_after in DAYS_INTO_A_LUNATION {
            let from = astro.get_julian_day(new_moon + Duration::days(days_after));
            let found = astro.find_prev_amavasya(from).unwrap();
            assert_within_five_minutes(found, new_moon, &format!("{days_after} days after"));
        }
    }
}

#[test]
fn a_new_moon_is_its_own_next_and_previous() {
    let astro = AstronomicalService::new();
    let near = astro.get_julian_day(utc(2026, 8, 1, 0, 0));

    let new_moon = astro.find_next_amavasya(near).unwrap();

    assert_eq!(astro.find_next_amavasya(new_moon).unwrap(), new_moon);
    assert_eq!(astro.find_prev_amavasya(new_moon).unwrap(), new_moon);
}

#[test]
fn lunations_follow_each_other_without_gaps() {
    let astro = AstronomicalService::new();
    let mut lunation = astro
        .lunation_containing(astro.get_julian_day(utc(2026, 1, 1, 0, 0)))
        .unwrap();

    for _ in 0..24 {
        let length = lunation.end_jd - lunation.start_jd;
        assert!((29.2..29.9).contains(&length), "lunation of {length} days");

        let next = astro.lunation_containing(lunation.end_jd + 1.0).unwrap();
        assert!((next.start_jd - lunation.end_jd).abs() < 1e-6);
        lunation = next;
    }
}

#[test]
fn adhik_months_of_2015_to_2035() {
    let astro = AstronomicalService::new();
    let last = astro.get_julian_day(utc(2035, 12, 31, 0, 0));
    let mut lunation = astro
        .lunation_containing(astro.get_julian_day(utc(2015, 1, 1, 0, 0)))
        .unwrap();
    let mut adhik = Vec::new();

    while lunation.start_jd < last {
        let middle = (lunation.start_jd + lunation.end_jd) / 2.0;
        assert_eq!(astro.is_adhik_month(middle).unwrap(), lunation.is_adhik);

        if lunation.is_adhik {
            let year = jd_to_datetime(lunation.start_jd).unwrap().year();
            adhik.push((year, month_named_by(&lunation)));
        }
        lunation = astro.lunation_containing(lunation.end_jd + 1.0).unwrap();
    }

    assert_eq!(
        adhik,
        vec![
            (2015, BsMonth::Ashadh),
            (2018, BsMonth::Jestha),
            (2020, BsMonth::Ashwin),
            (2023, BsMonth::Shrawan),
            (2026, BsMonth::Jestha),
            (2029, BsMonth::Chaitra),
            (2031, BsMonth::Bhadra),
            (2034, BsMonth::Ashadh),
        ]
    );
}

#[test]
fn tithi_end_is_the_instant_the_tithi_changes() {
    let astro = AstronomicalService::new();
    let first = utc(2026, 1, 1, 0, 0);

    for step in 0..200 {
        let from = first + Duration::hours(5 * step);
        let end = astro.find_tithi_end(from).unwrap();
        let current = tithi_index(&astro, from);

        assert!(end > from, "tithi at {from} ends at {end}");
        assert_eq!(
            tithi_index(&astro, end - Duration::seconds(2)),
            current,
            "tithi at {from} already over two seconds before {end}"
        );
        assert_eq!(
            tithi_index(&astro, end + Duration::seconds(2)),
            (current + 1) % 30,
            "tithi at {from} still running two seconds after {end}"
        );
    }
}

/// In early 1983 the sun entered both Makara and Kumbha within one lunation, so
/// no month is named Magh, and an adhik Falgun followed.
#[test]
fn dark_half_of_a_kshaya_lunation_is_named_for_the_month_that_follows() {
    let astro = AstronomicalService::new();
    let kshaya = astro
        .lunation_containing(astro.get_julian_day(utc(1983, 2, 1, 0, 0)))
        .unwrap();

    assert!(!kshaya.is_adhik);
    assert_eq!(month_named_by(&kshaya), BsMonth::Poush);
    assert_eq!(kshaya.end_sign as u8 + 1, BsMonth::Falgun as u8);

    let next = astro.lunation_containing(kshaya.end_jd + 1.0).unwrap();
    assert!(next.is_adhik);
    assert_eq!(month_named_by(&next), BsMonth::Falgun);
}
