use crate::domain::bs_date::{BsDate, BsMonth};
use crate::domain::event::{CalendarVersion, EventInstance};
use crate::domain::recurrence::tithi_rules::{TithiRecurrenceRule, TithiTime};
use crate::domain::tithi::{Location, Paksha, Tithi};
use crate::domain::zodiac::ZodiacSign;
use crate::error::Result;
use crate::services::astronomical::{AstronomicalService, Lunation};
use crate::services::conversion::ConversionService;
use chrono::{Duration, NaiveDate};
use std::sync::Arc;

const EKADASHI: u8 = 11;

/// Whether a paksha of `lunation` belongs to the lunar month `month`.
///
/// Nepal's panchanga names months full moon to full moon: the bright half keeps
/// the name set by the sun's sign at the new moon, the dark half that follows
/// takes the next month's name. In an adhik lunation both halves keep the adhik
/// name. In a kshaya lunation the sun enters two signs, so two months share it
/// and each half answers to both names; otherwise the rites of a whole month
/// would have no day that year.
fn is_in_lunar_month(lunation: &Lunation, paksha: Paksha, month: BsMonth) -> bool {
    let named_by = |sign: ZodiacSign| {
        BsMonth::from_u8(sign as u8 + 1)
            .unwrap_or_else(|_| unreachable!("the twelve signs map onto the twelve months"))
    };
    let first_name = named_by(lunation.start_sign);
    let last_name = named_by(lunation.end_sign);
    let is_kshaya = !lunation.is_adhik && last_name != first_name.next();

    match paksha {
        Paksha::Shukla => month == first_name || (is_kshaya && month == first_name.next()),
        Paksha::Krishna => month == last_name || (is_kshaya && month == last_name.prev()),
    }
}

/// The year within which X-TAKE=FIRST keeps one occurrence.
///
/// It is the BS year unless the rule names a lunar month. A lunar month drifts
/// about a month against the solar calendar, so lunar Chaitra falls on either
/// side of 1 Baisakh and two of its occurrences can share a BS year. The cycle
/// then starts two solar months ahead of the lunar month, where it never is.
struct YearlyCycle {
    first_month: BsMonth,
}

impl YearlyCycle {
    fn of(rule: &TithiRecurrenceRule) -> Self {
        let first_lunar_month = rule
            .by_lunar_month
            .iter()
            .flatten()
            .min_by_key(|month| month.to_u8());

        YearlyCycle {
            first_month: first_lunar_month.map_or(BsMonth::Baisakh, |month| month.prev().prev()),
        }
    }

    fn year_of(&self, date: BsDate) -> u16 {
        if date.month_u8() >= self.first_month.to_u8() {
            date.year
        } else {
            date.year - 1
        }
    }

    fn start_of_cycle_with(&self, date: BsDate) -> Result<BsDate> {
        BsDate::new(self.year_of(date), self.first_month.to_u8(), 1)
    }
}

/// Generator for tithi-based event instances
pub struct TithiInstanceGenerator {
    conversion_service: Arc<ConversionService>,
    astronomical_service: Arc<AstronomicalService>,
}

impl TithiInstanceGenerator {
    pub fn new(
        conversion_service: Arc<ConversionService>,
        astronomical_service: Arc<AstronomicalService>,
    ) -> Self {
        TithiInstanceGenerator {
            conversion_service,
            astronomical_service,
        }
    }

    /// Generate tithi-based instances within a date range
    #[allow(clippy::too_many_arguments)]
    pub fn generate_instances(
        &self,
        event_id: &str,
        title: &str,
        rule: &TithiRecurrenceRule,
        start_date: BsDate,
        end_date: BsDate,
        version: CalendarVersion,
        location: Location,
    ) -> Result<Vec<EventInstance>> {
        rule.validate()?;

        let mut instances = Vec::new();

        let first_wanted = start_date.max(rule.anchor);
        let last_wanted = rule.until.map_or(end_date, |until| until.min(end_date));
        if first_wanted > last_wanted {
            return Ok(instances);
        }

        // COUNT and X-TAKE=FIRST are defined on the whole series, so the days
        // before the window still have to be walked for the answer not to
        // depend on where the window starts.
        let yearly_cycle = YearlyCycle::of(rule);
        let scan_start = if rule.count.is_some() {
            rule.anchor
        } else if rule.take_first {
            rule.anchor.max(yearly_cycle.start_of_cycle_with(start_date)?)
        } else {
            first_wanted
        };

        let needs_lunar_month = rule.skip_adhik || rule.by_lunar_month.is_some();
        let mut lunation: Option<Lunation> = None;
        let mut count = 0u32;
        let mut last_cycle_taken: Option<u16> = None;
        let mut next_bs = Some(scan_start);

        while let Some(current_bs) = next_bs.filter(|date| *date <= last_wanted) {
            if rule.count.is_some_and(|max_count| count >= max_count) {
                break;
            }
            next_bs = self.next_day(current_bs);

            if rule
                .by_month
                .as_ref()
                .is_some_and(|months| !months.contains(&current_bs.month))
            {
                continue;
            }

            let gregorian = self.conversion_service.bs_to_gregorian(current_bs)?;
            let Some(tithi) = self.matching_tithi(rule, gregorian, &location)? else {
                continue;
            };

            if needs_lunar_month {
                let instant = self
                    .astronomical_service
                    .instant_of(gregorian, rule.time, &location)?;
                let mid_lunation_jd = self
                    .astronomical_service
                    .mid_lunation_jd(self.astronomical_service.get_julian_day(instant), tithi);
                let current_lunation = match lunation {
                    Some(known) if known.contains(mid_lunation_jd) => known,
                    _ => self
                        .astronomical_service
                        .lunation_at_location(mid_lunation_jd, &location)?,
                };
                lunation = Some(current_lunation);

                if rule.skip_adhik && current_lunation.is_adhik {
                    continue;
                }
                if rule.by_lunar_month.as_ref().is_some_and(|months| {
                    !months
                        .iter()
                        .any(|&month| is_in_lunar_month(&current_lunation, tithi.paksha(), month))
                }) {
                    continue;
                }
            }

            if rule.take_first {
                let cycle = yearly_cycle.year_of(current_bs);
                if last_cycle_taken == Some(cycle) {
                    continue;
                }
                last_cycle_taken = Some(cycle);
            }

            count += 1;
            if current_bs < start_date {
                continue;
            }

            let instance_id = format!("{}-{}", event_id, current_bs.format());
            let mut instance = EventInstance::new(
                instance_id,
                current_bs,
                gregorian,
                title.to_string(),
                version.clone(),
            );
            instance.tithi = Some(tithi);
            instance.parent_event_id = Some(event_id.to_string());
            instances.push(instance);
        }

        Ok(instances)
    }

    /// The tithi for which `date` is an occurrence of the rule, if any.
    ///
    /// Every tithi has one day, as in the official panchanga. Normally that is
    /// the day whose sunrise, or other time the rule goes by, it is current at.
    fn matching_tithi(
        &self,
        rule: &TithiRecurrenceRule,
        date: NaiveDate,
        location: &Location,
    ) -> Result<Option<Tithi>> {
        let current = self
            .astronomical_service
            .tithi_of_day_at(date, rule.time, location)?;
        if rule.matches_tithi(current) {
            let is_its_day = self.is_the_day_of(current, rule, date, location)?;
            return Ok(is_its_day.then_some(current));
        }

        // A tithi can begin after the moment the rule goes by and end before the
        // same moment a day later. It is kept on the day it begins, whose midday,
        // afternoon and evening it covers. One that begins after dark is kept on
        // the day after, which has it from sunrise.
        let (missed, days_to_other) = if rule.time.is_after_dark() {
            (current.previous(), -1)
        } else {
            (current.next(), 1)
        };
        if !rule.matches_tithi(missed) {
            return Ok(None);
        }
        let on_the_other_side = if rule.time.is_after_dark() {
            missed.previous()
        } else {
            missed.next()
        };
        let is_missed =
            self.tithi_days_after(date, days_to_other, rule.time, location)? == Some(on_the_other_side);
        Ok(is_missed.then_some(missed))
    }

    /// Whether `date`, on which the rule finds `tithi`, is the day it is kept.
    ///
    /// Of two days with the same tithi the first counts, but an Ekadashi fast,
    /// which goes by sunrise, is kept on the second.
    fn is_the_day_of(
        &self,
        tithi: Tithi,
        rule: &TithiRecurrenceRule,
        date: NaiveDate,
        location: &Location,
    ) -> Result<bool> {
        if tithi.day_in_paksha() == EKADASHI && rule.time == TithiTime::Sunrise {
            return Ok(self.tithi_days_after(date, 1, rule.time, location)? != Some(tithi));
        }
        let is_series_start = self.conversion_service.gregorian_to_bs(date)? == rule.anchor;
        Ok(is_series_start || self.tithi_days_after(date, -1, rule.time, location)? != Some(tithi))
    }

    fn tithi_days_after(
        &self,
        date: NaiveDate,
        days: i64,
        time: TithiTime,
        location: &Location,
    ) -> Result<Option<Tithi>> {
        date.checked_add_signed(Duration::days(days))
            .map(|day| {
                self.astronomical_service
                    .tithi_of_day_at(day, time, location)
            })
            .transpose()
    }

    /// Helper to increment one day in BS
    fn next_day(&self, date: BsDate) -> Option<BsDate> {
        let provider = self.conversion_service.calendar();
        let month = crate::domain::bs_date::BsMonth::from_u8(date.month_u8()).ok()?;
        let days_in_month = provider.get_month_days(date.year, month).ok()?;

        if date.day < days_in_month {
            Some(BsDate::new(date.year, date.month_u8(), date.day + 1).ok()?)
        } else if date.month_u8() < 12 {
            Some(BsDate::new(date.year, date.month_u8() + 1, 1).ok()?)
        } else {
            Some(BsDate::new(date.year + 1, 1, 1).ok()?)
        }
    }
}
