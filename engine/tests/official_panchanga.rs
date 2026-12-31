// The engine against the printed Rastriya Panchangam, to the minute.
//
// The end times are read from the official panchanga of BS 2083 (Nepal Panchanga
// Nirnayak Vikas Samiti): the bright halves of Baisakh and Ashwin. As printed
// there, hours past 24 belong to the night after the day in the first column.
//
// The whole-year checks use the published Nepali calendar. They run without the
// correction table, so they show what the calculation gives on its own.

use chrono::{Duration, NaiveDate};
use yorion_engine::core_api::CalendarEngine;
use yorion_engine::domain::bs_date::{BsDate, BsMonth};
use yorion_engine::domain::event::CalendarVersion;
use yorion_engine::domain::recurrence::TithiRecurrenceRule;
use yorion_engine::domain::tithi::{Location, Paksha, Tithi};
use yorion_engine::services::astronomical::{jd_to_datetime, AstronomicalService};

const BAISAKH_BRIGHT_HALF: [(&str, &str); 14] = [
    ("2026-04-18", "15:43"),
    ("2026-04-19", "13:31"),
    ("2026-04-20", "11:10"),
    ("2026-04-21", "8:44"),
    ("2026-04-22", "6:18"),
    ("2026-04-23", "25:48"),
    ("2026-04-24", "23:53"),
    ("2026-04-25", "22:16"),
    ("2026-04-26", "21:01"),
    ("2026-04-27", "20:13"),
    ("2026-04-28", "19:54"),
    ("2026-04-29", "20:05"),
    ("2026-04-30", "20:47"),
    ("2026-05-01", "21:57"),
];

const ASHWIN_BRIGHT_HALF: [(&str, &str); 15] = [
    ("2026-10-11", "20:39"),
    ("2026-10-12", "21:15"),
    ("2026-10-13", "22:20"),
    ("2026-10-14", "23:51"),
    ("2026-10-15", "25:43"),
    ("2026-10-16", "27:47"),
    ("2026-10-17", "29:54"),
    ("2026-10-19", "7:53"),
    ("2026-10-20", "9:34"),
    ("2026-10-21", "10:51"),
    ("2026-10-22", "11:40"),
    ("2026-10-23", "11:58"),
    ("2026-10-24", "11:46"),
    ("2026-10-25", "11:04"),
    ("2026-10-26", "9:56"),
];

const FULLY_MATCHING_YEARS: [(u16, &str); 7] = [
    (2068, include_str!("data/calendar/calendar_2068.csv")),
    (2072, include_str!("data/calendar/calendar_2072.csv")),
    (2076, include_str!("data/calendar/calendar_2076.csv")),
    (2078, include_str!("data/calendar/calendar_2078.csv")),
    (2081, include_str!("data/calendar/calendar_2081.csv")),
    (2082, include_str!("data/calendar/calendar_2082.csv")),
    (2083, include_str!("data/calendar/calendar_2083.csv")),
];

fn date(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

fn yearly_days(tithi: Tithi, lunar_month: BsMonth, years: (u16, u16), take_first: bool) -> Vec<String> {
    let start = BsDate::new(years.0, 1, 1).unwrap();
    let rule = TithiRecurrenceRule::with_paksha(vec![tithi], tithi.paksha(), start)
        .with_by_lunar_month(vec![lunar_month])
        .with_take_first(take_first);
    CalendarEngine::new()
        .generate_tithi_instances(
            "yearly",
            "yearly",
            &rule,
            start,
            BsDate::new(years.1, 12, 29).unwrap(),
            CalendarVersion::official("test".to_string()),
            Location::kathmandu(),
        )
        .unwrap()
        .iter()
        .map(|instance| instance.bs_date.format())
        .collect()
}

#[test]
fn tithis_end_at_the_printed_minute() {
    let engine = CalendarEngine::new();
    let kathmandu = Location::kathmandu();
    let nepal_offset = Duration::minutes(kathmandu.timezone_offset_mins.into());

    for (day, printed) in BAISAKH_BRIGHT_HALF.iter().chain(&ASHWIN_BRIGHT_HALF) {
        let (hours, minutes) = printed.split_once(':').unwrap();
        let expected = date(day).and_hms_opt(0, 0, 0).unwrap()
            + Duration::hours(hours.parse().unwrap())
            + Duration::minutes(minutes.parse().unwrap());
        let end = engine.get_tithi_end(date(day), &kathmandu).unwrap().naive_utc() + nepal_offset;

        let seconds_off = (end - expected).num_seconds().abs();
        assert!(seconds_off <= 60, "{day}: printed {printed}, calculated {end}");
    }
}

#[test]
fn whole_years_match_the_published_tithis_without_corrections() {
    let calculation = AstronomicalService::new();
    let kathmandu = Location::kathmandu();
    let mut problems = Vec::new();

    for (year, csv) in FULLY_MATCHING_YEARS {
        let mut days = 0;
        for line in csv.lines().skip(1) {
            let fields: Vec<&str> = line.trim().split(',').collect();
            let published = Tithi::from_name(fields[2]).unwrap();
            let calculated = calculation
                .calculate_tithi_for_date(date(fields[1]), &kathmandu)
                .unwrap();
            if calculated != published {
                problems.push(format!("{}: {calculated:?}, published {published:?}", fields[0]));
            }
            days += 1;
        }
        assert!(days >= 359, "BS {year} has only {days} days");
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn locations_outside_nepals_calendar_keep_modern_positions() {
    let service = AstronomicalService::new();
    let jd = service.get_julian_day(date("2026-05-20").and_hms_opt(0, 0, 0).unwrap().and_utc());

    let modern = service.lunation_containing(jd).unwrap();
    let abroad = service.lunation_at_location(jd, &Location::london()).unwrap();
    let nepal = service.lunation_at_location(jd, &Location::kathmandu()).unwrap();

    assert_eq!(abroad, modern);
    assert_ne!(nepal, modern);
    assert!(nepal.is_adhik);
}

/// Lunar Chaitra lies on both sides of 1 Baisakh, so BS 2081 holds the Chaitra
/// Shukla Navami of two lunar years. Both are Ram Navami.
#[test]
fn take_first_keeps_both_lunar_years_that_share_a_bs_year() {
    let days = yearly_days(Tithi::ShuklaNavami, BsMonth::Chaitra, (2081, 2082), true);
    assert_eq!(days, ["2081-01-05", "2081-12-24", "2082-12-13"]);
}

#[test]
fn take_first_does_not_depend_on_where_the_window_starts() {
    let engine = CalendarEngine::new();
    let anchor = BsDate::new(2079, 1, 1).unwrap();
    let end = BsDate::new(2085, 12, 29).unwrap();
    let rule = TithiRecurrenceRule::with_paksha(
        vec![Tithi::ShuklaAshtami],
        Tithi::ShuklaAshtami.paksha(),
        anchor,
    )
    .with_by_lunar_month(vec![BsMonth::Ashwin])
    .with_take_first(true);
    let days_from = |start: BsDate| -> Vec<BsDate> {
        engine
            .generate_tithi_instances(
                "e",
                "e",
                &rule,
                start,
                end,
                CalendarVersion::official("test".to_string()),
                Location::kathmandu(),
            )
            .unwrap()
            .iter()
            .map(|instance| instance.bs_date)
            .collect()
    };

    // Maha Ashtami is the sunrise tithi on 1 and 2 Kartik 2083.
    let all = days_from(anchor);
    for start in [(2083, 6, 31), (2083, 7, 1), (2083, 7, 2), (2083, 7, 3)] {
        let start = BsDate::new(start.0, start.1, start.2).unwrap();
        let expected: Vec<_> = all.iter().copied().filter(|day| *day >= start).collect();
        assert_eq!(days_from(start), expected, "window from {start}");
    }
}

/// The lunation from 16 December 2028 holds two sankrantis, so it stands for both
/// Mangsir and Poush. Without that, a yearly Poush rite would have no day in BS 2085.
#[test]
fn a_kshaya_month_keeps_the_rites_of_both_its_months() {
    let service = AstronomicalService::new();
    let kathmandu = Location::kathmandu();
    let january_2029 = service.get_julian_day(date("2029-01-01").and_hms_opt(0, 0, 0).unwrap().and_utc());
    let kshaya = service.lunation_at_location(january_2029, &kathmandu).unwrap();
    assert!(!kshaya.is_adhik);
    assert_eq!((kshaya.end_sign as i8 - kshaya.start_sign as i8).rem_euclid(12), 2);
    assert_eq!(
        jd_to_datetime(kshaya.start_jd).unwrap().date_naive(),
        date("2028-12-16")
    );

    let days_in_2085 = |tithi, month| yearly_days(tithi, month, (2085, 2085), true);
    let mangsir = days_in_2085(Tithi::ShuklaPanchami, BsMonth::Mangsir);
    assert_eq!(mangsir.len(), 1);
    assert_eq!(mangsir, days_in_2085(Tithi::ShuklaPanchami, BsMonth::Poush));

    let magh = days_in_2085(Tithi::KrishnaPanchami, BsMonth::Magh);
    assert_eq!(magh.len(), 1);
    assert_eq!(magh, days_in_2085(Tithi::KrishnaPanchami, BsMonth::Poush));
}

/// The official page for Ashwin Krishna 2083 prints Navami Shraddha on 4 October
/// 2026, although Ashtami is that day's sunrise tithi and Dashami the next day's.
#[test]
fn a_skipped_tithi_is_kept_on_the_day_it_begins() {
    let days = yearly_days(Tithi::KrishnaNavami, BsMonth::Ashwin, (2083, 2083), false);
    assert_eq!(days, ["2083-06-18"]);
}

/// Every tithi of every lunar month, as a birthday or a death anniversary.
#[test]
fn a_yearly_tithi_has_a_day_in_every_lunar_year() {
    for month in 1..=12 {
        let month = BsMonth::from_u8(month).unwrap();
        for paksha in [Paksha::Shukla, Paksha::Krishna] {
            for day in 1..=15 {
                let tithi = Tithi::from_paksha_day(paksha, day).unwrap();
                let days = yearly_days(tithi, month, (2070, 2095), true);
                let engine = CalendarEngine::new();
                let dates: Vec<NaiveDate> = days
                    .iter()
                    .map(|day| {
                        let parts: Vec<u16> = day.split('-').map(|p| p.parse().unwrap()).collect();
                        let bs = BsDate::new(parts[0], parts[1] as u8, parts[2] as u8).unwrap();
                        engine.bs_to_gregorian(bs).unwrap()
                    })
                    .collect();
                assert!(dates.len() >= 24, "{month} {tithi:?}: {days:?}");
                for pair in dates.windows(2) {
                    let gap = (pair[1] - pair[0]).num_days();
                    assert!((320..=400).contains(&gap), "{month} {tithi:?}: {pair:?}");
                }
            }
        }
    }
}

fn days_between(rule: &TithiRecurrenceRule, from: (u16, u8, u8), to: (u16, u8, u8)) -> Vec<String> {
    CalendarEngine::new()
        .generate_tithi_instances(
            "monthly",
            "monthly",
            rule,
            BsDate::new(from.0, from.1, from.2).unwrap(),
            BsDate::new(to.0, to.1, to.2).unwrap(),
            CalendarVersion::official("test".to_string()),
            Location::kathmandu(),
        )
        .unwrap()
        .iter()
        .map(|instance| instance.bs_date.format())
        .collect()
}

/// Magh Snan and Swasthani ended on 8 Falgun 2083, the day this Purnima begins.
#[test]
fn every_purnima_includes_one_that_no_sunrise_has() {
    let rule = TithiRecurrenceRule::purnima(BsDate::new(2083, 1, 1).unwrap());
    assert_eq!(days_between(&rule, (2083, 11, 1), (2083, 11, 29)), ["2083-11-08"]);
}

/// The official page prints Ekadashi for 19 and 20 Falgun 2083 and the fast on the 20th.
#[test]
fn a_doubled_ekadashi_is_kept_on_the_second_day() {
    let rule = TithiRecurrenceRule::ekadashi(BsDate::new(2083, 1, 1).unwrap());
    assert_eq!(
        days_between(&rule, (2083, 11, 9), (2083, 12, 10)),
        ["2083-11-20", "2083-12-04"]
    );
}

/// Father's Day of BS 2081 was on 17 Bhadra; Amavasya also has the sunrise of the 18th.
#[test]
fn a_doubled_tithi_is_kept_on_the_first_day() {
    let anchor = BsDate::new(2081, 1, 1).unwrap();
    let rule = TithiRecurrenceRule::new(vec![Tithi::Amavasya], anchor);
    assert_eq!(days_between(&rule, (2081, 5, 1), (2081, 5, 31)), ["2081-05-17"]);
    assert!(days_between(&rule, (2081, 5, 18), (2081, 5, 31)).is_empty());

    let starting_on_the_second = TithiRecurrenceRule {
        anchor: BsDate::new(2081, 5, 18).unwrap(),
        ..rule
    };
    assert_eq!(
        days_between(&starting_on_the_second, (2081, 5, 1), (2081, 5, 31)),
        ["2081-05-18"]
    );
}

#[test]
fn every_tithi_repeats_once_a_lunar_month() {
    let engine = CalendarEngine::new();
    let start = BsDate::new(2075, 1, 1).unwrap();
    let end = BsDate::new(2095, 12, 29).unwrap();

    for index in 0..30 {
        let paksha = if index < 15 { Paksha::Shukla } else { Paksha::Krishna };
        let tithi = Tithi::from_paksha_day(paksha, index % 15 + 1).unwrap();
        let rule =
            TithiRecurrenceRule::with_paksha(vec![tithi], paksha, start).with_skip_adhik(false);
        let days = engine
            .generate_tithi_instances(
                "monthly",
                "monthly",
                &rule,
                start,
                end,
                CalendarVersion::official("test".to_string()),
                Location::kathmandu(),
            )
            .unwrap();

        assert!(days.len() > 255, "{tithi:?}");
        for pair in days.windows(2) {
            let gap = (pair[1].ad_date - pair[0].ad_date).num_days();
            assert!((28..=31).contains(&gap), "{tithi:?}: {} days after {}", gap, pair[0].ad_date);
        }
    }
}
