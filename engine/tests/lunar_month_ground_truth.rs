// Lunar-month ground truth from the official Rastriya Panchangam.
//
// The government panchanga prints one page per paksha, headed with the lunar
// month it belongs to ("Kartik Krishna Paksha", "Adhik Jestha Shukla Paksha").
// tests/data/calendar/official_paksha_2082-2083.csv lists those headings for
// BS 2082 and 2083 with the first day of each page. 2083 holds an adhik Jestha.
//
// Every tithi day of a page must carry that page's lunar month under X-BYLUNARMONTH,
// and X-SKIPADHIK must drop exactly the two adhik pages.
//
// Run with output:  cargo test --test lunar_month_ground_truth -- --nocapture

use chrono::NaiveDate;
use yorion_engine::core_api::CalendarEngine;
use yorion_engine::domain::bs_date::{BsDate, BsMonth};
use yorion_engine::domain::event::CalendarVersion;
use yorion_engine::domain::recurrence::TithiRecurrenceRule;
use yorion_engine::domain::tithi::{Location, Paksha, Tithi};

const OFFICIAL_PAKSHAS: &str = include_str!("data/calendar/official_paksha_2082-2083.csv");

struct OfficialPaksha {
    first_day: NaiveDate,
    lunar_month: BsMonth,
    paksha: Paksha,
    is_adhik: bool,
    days: usize,
}

fn official_pakshas() -> Vec<OfficialPaksha> {
    OFFICIAL_PAKSHAS
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.trim().split(',').collect();
            OfficialPaksha {
                first_day: NaiveDate::parse_from_str(fields[1], "%Y-%m-%d").unwrap(),
                lunar_month: month_named(fields[2]),
                paksha: match fields[3] {
                    "Shukla" => Paksha::Shukla,
                    "Krishna" => Paksha::Krishna,
                    other => panic!("unknown paksha {other}"),
                },
                is_adhik: fields[4] == "true",
                days: fields[5].parse().unwrap(),
            }
        })
        .collect()
}

fn month_named(name: &str) -> BsMonth {
    (1..=12)
        .map(|number| BsMonth::from_u8(number).unwrap())
        .find(|month| month.name() == name)
        .unwrap_or_else(|| panic!("unknown month {name}"))
}

fn every_tithi_of(paksha: Paksha) -> Vec<Tithi> {
    (1..=15)
        .map(|day| Tithi::from_paksha_day(paksha, day).unwrap())
        .collect()
}

fn days_matching(
    engine: &CalendarEngine,
    page: &OfficialPaksha,
    lunar_month: Option<BsMonth>,
    skip_adhik: bool,
) -> usize {
    let start: BsDate = engine.gregorian_to_bs(page.first_day).unwrap();
    let last_day = page.first_day + chrono::Duration::days(page.days as i64 - 1);
    let end = engine.gregorian_to_bs(last_day).unwrap();

    let mut rule = TithiRecurrenceRule::with_paksha(every_tithi_of(page.paksha), page.paksha, start)
        .with_skip_adhik(skip_adhik);
    rule.by_lunar_month = lunar_month.map(|month| vec![month]);

    engine
        .generate_tithi_instances(
            "page",
            "page",
            &rule,
            start,
            end,
            CalendarVersion::official("test".to_string()),
            Location::kathmandu(),
        )
        .unwrap()
        .len()
}

#[test]
fn official_table_covers_both_years() {
    let pages = official_pakshas();

    assert_eq!(pages.len(), 51);
    assert_eq!(pages.iter().map(|page| page.days).sum::<usize>(), 730);
    assert_eq!(pages.iter().filter(|page| page.is_adhik).count(), 2);
}

#[test]
fn every_day_carries_the_lunar_month_of_its_official_page() {
    let engine = CalendarEngine::new();
    let mut mismatches = Vec::new();

    for page in official_pakshas() {
        let occurrences = days_matching(&engine, &page, None, false);
        let matching = days_matching(&engine, &page, Some(page.lunar_month), false);
        if matching != occurrences || matching + 2 < page.days {
            mismatches.push(format!(
                "page starting {}: {matching} of {occurrences} tithi days are {} {:?}",
                page.first_day, page.lunar_month, page.paksha
            ));
        }
    }

    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn no_day_carries_a_neighbouring_lunar_month() {
    let engine = CalendarEngine::new();

    for page in official_pakshas() {
        for neighbour in [page.lunar_month.prev(), page.lunar_month.next()] {
            assert_eq!(
                days_matching(&engine, &page, Some(neighbour), false),
                0,
                "page starting {} is {}, not {neighbour}",
                page.first_day,
                page.lunar_month
            );
        }
    }
}

#[test]
fn skip_adhik_drops_exactly_the_adhik_pages() {
    let engine = CalendarEngine::new();

    for page in official_pakshas() {
        let expected = if page.is_adhik {
            0
        } else {
            days_matching(&engine, &page, None, false)
        };
        assert_eq!(
            days_matching(&engine, &page, Some(page.lunar_month), true),
            expected,
            "page starting {} (adhik: {})",
            page.first_day,
            page.is_adhik
        );
    }
}
