use crate::domain::bs_date::{BsDate, BsMonth};
use crate::domain::event::{CalendarVersion, EventInstance};
use crate::domain::recurrence::tithi_rules::TithiRecurrenceRule;
use crate::domain::tithi::{Location, Paksha};
use crate::error::Result;
use crate::services::astronomical::{AstronomicalService, Lunation};
use crate::services::conversion::ConversionService;
use std::sync::Arc;

/// The lunar month a paksha of `lunation` belongs to, and whether it is adhik.
///
/// Nepal's panchanga names months full moon to full moon: the bright half keeps
/// the name set by the sun's sign at the new moon, the dark half that follows
/// takes the next month's name. In an adhik lunation both halves keep the adhik
/// name. In a kshaya lunation the sun enters two signs, so the next month is not
/// simply the one after.
fn lunar_month_of(lunation: &Lunation, paksha: Paksha) -> (BsMonth, bool) {
    let sign = match paksha {
        Paksha::Shukla => lunation.start_sign,
        Paksha::Krishna => lunation.end_sign,
    };
    let month = BsMonth::from_u8(sign as u8 + 1)
        .unwrap_or_else(|_| unreachable!("the twelve signs map onto the twelve months"));

    (month, lunation.is_adhik)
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
        let scan_start = if rule.count.is_some() {
            rule.anchor
        } else if rule.take_first {
            rule.anchor.max(BsDate::new(start_date.year, 1, 1)?)
        } else {
            first_wanted
        };

        let needs_lunar_month = rule.skip_adhik || rule.by_lunar_month.is_some();
        let mut lunation: Option<Lunation> = None;
        let mut count = 0u32;
        let mut take_first_last_year: Option<u16> = None;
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
            let sunrise_time = self.astronomical_service.get_sunrise(gregorian, &location)?;

            let sunrise_dt = gregorian
                .and_time(sunrise_time)
                .and_local_timezone(
                    chrono::FixedOffset::east_opt(location.timezone_offset_mins * 60).unwrap(),
                )
                .unwrap()
                .with_timezone(&chrono::Utc);

            let tithi = self
                .astronomical_service
                .calculate_tithi_with_location(sunrise_dt, &location)?;
            if !rule.matches_tithi(tithi) {
                continue;
            }

            if needs_lunar_month {
                let sunrise_jd = self.astronomical_service.get_julian_day(sunrise_dt);
                let mid_lunation_jd = self
                    .astronomical_service
                    .mid_lunation_jd(sunrise_jd, tithi);
                let current_lunation = match lunation {
                    Some(known) if known.contains(mid_lunation_jd) => known,
                    _ => self
                        .astronomical_service
                        .lunation_containing(mid_lunation_jd)?,
                };
                lunation = Some(current_lunation);

                let (lunar_month, is_adhik) = lunar_month_of(&current_lunation, tithi.paksha());
                if rule.skip_adhik && is_adhik {
                    continue;
                }
                if rule
                    .by_lunar_month
                    .as_ref()
                    .is_some_and(|months| !months.contains(&lunar_month))
                {
                    continue;
                }
            }

            // X-TAKE=FIRST: within each BS year, keep only the first qualifying hit.
            if rule.take_first {
                if take_first_last_year == Some(current_bs.year) {
                    continue;
                }
                take_first_last_year = Some(current_bs.year);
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
