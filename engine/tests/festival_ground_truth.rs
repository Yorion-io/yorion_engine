// The rules of docs/festivals.md against the days Nepal's festivals were kept.
//
// The expected dates are the published festival days of BS 2079–2083, from the
// published Nepali calendar and, where that lists none for 2083, the official
// Rastriya Panchangam. They are not calculated by the engine. `None` means no
// day was published.
//
// A rule selects the lunar month and the tithi at sunrise, or at the time of day
// the festival is kept by. When that moment misses the tithi, it gives the day
// the tithi begins after. It gives one day without X-TAKE=FIRST.

use chrono::Duration;
use yorion_engine::core_api::CalendarEngine;
use yorion_engine::domain::bs_date::{BsDate, BsMonth};
use yorion_engine::domain::event::{CalendarVersion, EventInstance};
use yorion_engine::domain::recurrence::{TithiRecurrenceRule, TithiTime};
use yorion_engine::domain::tithi::{Location, Tithi};

const FIRST_YEAR: u16 = 2079;

struct Festival {
    name: &'static str,
    tithi: Tithi,
    lunar_month: BsMonth,
    kept_in_adhik: bool,
    /// BS month and day in 2079, 2080, 2081, 2082 and 2083.
    published: [Option<(u8, u8)>; 5],
}

#[rustfmt::skip]
const FESTIVALS: &[Festival] = &[
    Festival { name: "Akshaya Tritiya", tithi: Tithi::ShuklaTritiya, lunar_month: BsMonth::Baisakh, kept_in_adhik: false, published: [Some((1, 20)), Some((1, 10)), Some((1, 28)), Some((1, 17)), Some((1, 7))] },
    Festival { name: "Buddha Purnima", tithi: Tithi::Purnima, lunar_month: BsMonth::Baisakh, kept_in_adhik: false, published: [Some((2, 2)), Some((1, 22)), Some((2, 10)), Some((1, 29)), Some((1, 18))] },
    Festival { name: "Sithinakha", tithi: Tithi::ShuklaShashti, lunar_month: BsMonth::Jestha, kept_in_adhik: false, published: [Some((2, 22)), Some((2, 11)), Some((2, 30)), Some((2, 18)), Some((3, 6))] },
    Festival { name: "Ganga Dashahara", tithi: Tithi::ShuklaDashami, lunar_month: BsMonth::Jestha, kept_in_adhik: true, published: [Some((2, 26)), Some((2, 16)), Some((3, 2)), Some((2, 22)), Some((2, 12))] },
    Festival { name: "Nirjala Ekadashi", tithi: Tithi::ShuklaEkadashi, lunar_month: BsMonth::Jestha, kept_in_adhik: false, published: [Some((2, 27)), Some((2, 17)), Some((3, 3)), Some((2, 24)), Some((3, 11))] },
    Festival { name: "Hari Shayani Ekadashi", tithi: Tithi::ShuklaEkadashi, lunar_month: BsMonth::Ashadh, kept_in_adhik: false, published: [Some((3, 26)), Some((3, 14)), Some((4, 2)), Some((3, 22)), Some((4, 9))] },
    Festival { name: "Guru Purnima", tithi: Tithi::Purnima, lunar_month: BsMonth::Ashadh, kept_in_adhik: false, published: [Some((3, 29)), None, None, None, None] },
    Festival { name: "Nag Panchami", tithi: Tithi::ShuklaPanchami, lunar_month: BsMonth::Shrawan, kept_in_adhik: false, published: [Some((4, 17)), Some((5, 4)), Some((4, 25)), Some((4, 13)), Some((5, 1))] },
    Festival { name: "Janai Purnima", tithi: Tithi::Purnima, lunar_month: BsMonth::Shrawan, kept_in_adhik: false, published: [Some((4, 27)), Some((5, 14)), Some((5, 3)), Some((4, 24)), Some((5, 12))] },
    Festival { name: "Gai Jatra", tithi: Tithi::KrishnaPratipada, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((4, 27)), Some((5, 14)), Some((5, 4)), Some((4, 25)), Some((5, 13))] },
    Festival { name: "Krishnashtami", tithi: Tithi::KrishnaAshtami, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((5, 3)), Some((5, 20)), Some((5, 10)), Some((4, 31)), Some((5, 19))] },
    Festival { name: "Gokarna Aunsi / Kushe Aunsi", tithi: Tithi::Amavasya, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((5, 11)), Some((5, 28)), Some((5, 17)), Some((5, 7)), Some((5, 26))] },
    Festival { name: "Teej", tithi: Tithi::ShuklaTritiya, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((5, 14)), Some((6, 1)), Some((5, 21)), Some((5, 10)), Some((5, 29))] },
    Festival { name: "Ganesh Chaturthi", tithi: Tithi::ShuklaChaturthi, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((5, 15)), Some((6, 1)), Some((5, 22)), Some((5, 11)), Some((5, 29))] },
    Festival { name: "Rishi Panchami", tithi: Tithi::ShuklaPanchami, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((5, 16)), Some((6, 2)), Some((5, 23)), Some((5, 12)), None] },
    Festival { name: "Radha Ashtami", tithi: Tithi::ShuklaAshtami, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((5, 19)), Some((6, 6)), Some((5, 26)), Some((5, 15)), None] },
    Festival { name: "Indra Jatra", tithi: Tithi::ShuklaChaturdashi, lunar_month: BsMonth::Bhadra, kept_in_adhik: false, published: [Some((5, 24)), Some((6, 11)), Some((6, 1)), Some((5, 21)), None] },
    Festival { name: "Ghatasthapana", tithi: Tithi::ShuklaPratipada, lunar_month: BsMonth::Ashwin, kept_in_adhik: false, published: [Some((6, 10)), Some((6, 28)), Some((6, 17)), Some((6, 6)), Some((6, 25))] },
    Festival { name: "Phulpati", tithi: Tithi::ShuklaSaptami, lunar_month: BsMonth::Ashwin, kept_in_adhik: false, published: [Some((6, 16)), Some((7, 4)), Some((6, 24)), Some((6, 13)), Some((6, 31))] },
    Festival { name: "Maha Ashtami", tithi: Tithi::ShuklaAshtami, lunar_month: BsMonth::Ashwin, kept_in_adhik: false, published: [Some((6, 17)), Some((7, 5)), Some((6, 25)), Some((6, 14)), Some((7, 1))] },
    Festival { name: "Maha Nawami", tithi: Tithi::ShuklaNavami, lunar_month: BsMonth::Ashwin, kept_in_adhik: false, published: [Some((6, 18)), Some((7, 6)), Some((6, 25)), Some((6, 15)), Some((7, 3))] },
    Festival { name: "Bijaya Dashami", tithi: Tithi::ShuklaDashami, lunar_month: BsMonth::Ashwin, kept_in_adhik: false, published: [Some((6, 19)), Some((7, 7)), Some((6, 26)), Some((6, 16)), Some((7, 4))] },
    Festival { name: "Kojagrat Purnima", tithi: Tithi::Purnima, lunar_month: BsMonth::Ashwin, kept_in_adhik: false, published: [Some((6, 23)), Some((7, 11)), Some((6, 30)), Some((6, 20)), Some((7, 8))] },
    Festival { name: "Kaag Tihar", tithi: Tithi::KrishnaTrayodashi, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [Some((7, 6)), Some((7, 25)), Some((7, 14)), Some((7, 2)), Some((7, 21))] },
    Festival { name: "Kukur Tihar", tithi: Tithi::KrishnaChaturdashi, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [Some((7, 7)), Some((7, 26)), Some((7, 15)), Some((7, 3)), Some((7, 22))] },
    Festival { name: "Lakshmi Puja", tithi: Tithi::Amavasya, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [None, None, Some((7, 15)), Some((7, 3)), Some((7, 22))] },
    Festival { name: "Mha Puja", tithi: Tithi::ShuklaPratipada, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [Some((7, 9)), Some((7, 28)), Some((7, 17)), Some((7, 5)), Some((7, 24))] },
    Festival { name: "Bhai Tika", tithi: Tithi::ShuklaDwitiya, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [Some((7, 10)), None, Some((7, 18)), Some((7, 6)), Some((7, 25))] },
    Festival { name: "Chhath", tithi: Tithi::ShuklaShashti, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [Some((7, 13)), Some((8, 3)), Some((7, 22)), Some((7, 10)), Some((7, 29))] },
    Festival { name: "Haribodhini Ekadashi", tithi: Tithi::ShuklaEkadashi, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [Some((7, 18)), Some((8, 7)), Some((7, 27)), Some((7, 15)), Some((8, 4))] },
    Festival { name: "Kartik Purnima", tithi: Tithi::Purnima, lunar_month: BsMonth::Kartik, kept_in_adhik: false, published: [Some((7, 22)), Some((8, 11)), Some((7, 30)), Some((7, 19)), Some((8, 8))] },
    Festival { name: "Bala Chaturdashi", tithi: Tithi::KrishnaChaturdashi, lunar_month: BsMonth::Mangsir, kept_in_adhik: false, published: [Some((8, 6)), Some((8, 25)), Some((8, 15)), Some((8, 3)), Some((8, 21))] },
    Festival { name: "Vivah Panchami", tithi: Tithi::ShuklaPanchami, lunar_month: BsMonth::Mangsir, kept_in_adhik: false, published: [Some((8, 12)), Some((9, 1)), Some((8, 21)), Some((8, 9)), Some((8, 28))] },
    Festival { name: "Basant Panchami", tithi: Tithi::ShuklaPanchami, lunar_month: BsMonth::Magh, kept_in_adhik: false, published: [Some((10, 12)), Some((11, 2)), Some((10, 21)), Some((10, 9)), Some((10, 28))] },
    Festival { name: "Magh Purnima", tithi: Tithi::Purnima, lunar_month: BsMonth::Magh, kept_in_adhik: false, published: [Some((10, 22)), Some((11, 12)), Some((10, 30)), Some((10, 18)), Some((11, 8))] },
    Festival { name: "Maha Shivaratri", tithi: Tithi::KrishnaChaturdashi, lunar_month: BsMonth::Falgun, kept_in_adhik: false, published: [None, Some((11, 25)), Some((11, 14)), None, Some((11, 22))] },
    Festival { name: "Holi / Fagu Purnima", tithi: Tithi::Purnima, lunar_month: BsMonth::Falgun, kept_in_adhik: false, published: [Some((11, 23)), Some((12, 12)), Some((12, 1)), Some((11, 19)), Some((12, 8))] },
    Festival { name: "Ghode Jatra", tithi: Tithi::Amavasya, lunar_month: BsMonth::Chaitra, kept_in_adhik: false, published: [Some((12, 7)), Some((12, 26)), Some((12, 16)), Some((12, 4)), Some((12, 23))] },
    Festival { name: "Chaite Dashain", tithi: Tithi::ShuklaAshtami, lunar_month: BsMonth::Chaitra, kept_in_adhik: false, published: [Some((12, 15)), None, None, None, None] },
    Festival { name: "Ram Navami", tithi: Tithi::ShuklaNavami, lunar_month: BsMonth::Chaitra, kept_in_adhik: false, published: [Some((12, 16)), None, Some((1, 5)), Some((12, 13)), None] },
    Festival { name: "Mahabir Jayanti", tithi: Tithi::ShuklaTrayodashi, lunar_month: BsMonth::Chaitra, kept_in_adhik: false, published: [Some((1, 1)), None, Some((1, 9)), Some((12, 17)), None] },
    Festival { name: "Hanuman Jayanti", tithi: Tithi::Purnima, lunar_month: BsMonth::Chaitra, kept_in_adhik: false, published: [Some((1, 3)), None, Some((1, 11)), Some((12, 19)), None] },
];

/// Festivals that go by another time of day than sunrise.
const KEPT_BY: &[(&str, TithiTime)] = &[
    ("Krishnashtami", TithiTime::Midnight),
    ("Ganesh Chaturthi", TithiTime::Midday),
    ("Rishi Panchami", TithiTime::Midday),
    ("Kojagrat Purnima", TithiTime::Midnight),
    ("Lakshmi Puja", TithiTime::Evening),
    ("Maha Shivaratri", TithiTime::Midnight),
    ("Ghode Jatra", TithiTime::Midday),
];

fn time_of(festival: &Festival) -> TithiTime {
    KEPT_BY
        .iter()
        .find(|(name, _)| *name == festival.name)
        .map_or(TithiTime::Sunrise, |(_, time)| *time)
}

/// The years in which going by sunrise would give the day after the published one.
const SUNRISE_IS_A_DAY_LATE: &[(&str, u16)] = &[
    ("Krishnashtami", 2080),
    ("Krishnashtami", 2081),
    ("Ganesh Chaturthi", 2080),
    ("Ganesh Chaturthi", 2083),
    ("Rishi Panchami", 2080),
    ("Kojagrat Purnima", 2081),
    ("Kojagrat Purnima", 2082),
    ("Kojagrat Purnima", 2083),
    ("Lakshmi Puja", 2081),
    ("Lakshmi Puja", 2082),
    ("Lakshmi Puja", 2083),
    ("Maha Shivaratri", 2080),
    ("Maha Shivaratri", 2081),
    ("Maha Shivaratri", 2083),
    ("Ghode Jatra", 2082),
];

fn rule_for(festival: &Festival) -> TithiRecurrenceRule {
    let anchor = BsDate::new(FIRST_YEAR, 1, 1).unwrap();
    TithiRecurrenceRule::with_paksha(vec![festival.tithi], festival.tithi.paksha(), anchor)
        .with_by_lunar_month(vec![festival.lunar_month])
        .with_skip_adhik(!festival.kept_in_adhik)
        .with_take_first(festival.kept_in_adhik)
        .with_time(time_of(festival))
}

fn expand(engine: &CalendarEngine, rule: &TithiRecurrenceRule, last_year: u16) -> Vec<EventInstance> {
    engine
        .generate_tithi_instances(
            "festival",
            "festival",
            rule,
            rule.anchor,
            BsDate::new(last_year, 12, 30).unwrap(),
            CalendarVersion::official("test".to_string()),
            Location::kathmandu(),
        )
        .unwrap()
}

fn assert_published_days(
    rule_for: impl Fn(&Festival) -> TithiRecurrenceRule,
    a_day_late: &[(&str, u16)],
) {
    let engine = CalendarEngine::new();
    let mut problems = Vec::new();

    for festival in FESTIVALS {
        let days: Vec<_> = expand(&engine, &rule_for(festival), 2083)
            .iter()
            .map(|instance| instance.ad_date)
            .collect();

        for (year, published) in (FIRST_YEAR..).zip(festival.published) {
            let Some((month, day)) = published else { continue };
            let published = engine
                .bs_to_gregorian(BsDate::new(year, month, day).unwrap())
                .unwrap();
            let expected = if a_day_late.contains(&(festival.name, year)) {
                published + Duration::days(1)
            } else {
                published
            };

            let nearby: Vec<_> = days
                .iter()
                .copied()
                .filter(|found| (*found - published).num_days().abs() < 60)
                .collect();
            if nearby != [expected] {
                problems.push(format!(
                    "{} {year}: published {published}, expected {expected}, rule gives {nearby:?}",
                    festival.name
                ));
            }
        }
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn rules_give_the_published_festival_days() {
    assert_published_days(rule_for, &[]);
}

#[test]
fn a_rule_without_a_time_goes_by_sunrise() {
    let by_sunrise = |festival: &Festival| rule_for(festival).with_time(TithiTime::Sunrise);
    assert_published_days(by_sunrise, SUNRISE_IS_A_DAY_LATE);
}

#[test]
fn a_festival_is_given_once_every_lunar_year() {
    let engine = CalendarEngine::new();

    for festival in FESTIVALS {
        let days = expand(&engine, &rule_for(festival), 2099);
        for pair in days.windows(2) {
            let gap = (pair[1].ad_date - pair[0].ad_date).num_days();
            assert!((320..400).contains(&gap), "{}: {} and {}", festival.name, pair[0].ad_date, pair[1].ad_date);
        }
    }
}

/// Neither night of Krishna Ashtami had it at midnight in BS 2082 and 2083: it
/// began after one and ended before the next. Nepal kept the day after.
#[test]
fn a_tithi_that_misses_midnight_is_kept_on_the_day_that_has_it_from_sunrise() {
    let engine = CalendarEngine::new();
    let krishnashtami = FESTIVALS.iter().find(|f| f.name == "Krishnashtami").unwrap();
    let days: Vec<_> = expand(&engine, &rule_for(krishnashtami), 2083)
        .iter()
        .map(|instance| instance.ad_date.to_string())
        .collect();
    assert_eq!(days[3..], ["2025-08-16", "2026-09-04"]);
}
