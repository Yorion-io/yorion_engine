use crate::domain::recurrence::TithiTime;
use crate::domain::tithi::{Location, Paksha, Tithi};
use crate::domain::zodiac::{DailyAstroInfo, Karana, Nakshatra, Yoga, ZodiacSign};
use crate::error::{BsCalendarError, Result};
use astro::time::{julian_day, CalType, Date};
use astro::{lunar, sun};
use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Timelike, Utc};
use suncalc::{get_times, Timestamp};

use crate::ports::TithiOverrideProvider;
use crate::services::surya_siddhanta;

/// Julian Day of the J2000.0 epoch (2000-01-01 12:00 TT).
const J2000_JD: f64 = 2_451_545.0;

/// Lahiri (Chitrapaksha) ayanamsa at the J2000.0 epoch, in degrees
/// (23°51′11.5″). Source: Indian Astronomical Ephemeris.
const LAHIRI_AYANAMSA_J2000: f64 = 23.85319;

/// Mean accumulation rate of the ayanamsa (general precession),
/// ~50.29 arcseconds per Julian year, in degrees per day.
const AYANAMSA_RATE_DEG_PER_DAY: f64 = 50.2888 / 3600.0 / 365.25;

/// Mean moon-sun relative angular velocity in degrees per day, used to seed
/// iterative searches (new-moon finder, tithi transition finder).
const MEAN_ELONGATION_RATE: f64 = 12.19;

/// How close, in degrees of elongation, a search must land on its target
/// (under a hundredth of a second of time).
const ELONGATION_TOLERANCE_DEG: f64 = 1e-6;

const MAX_ELONGATION_SEARCH_STEPS: usize = 50;

/// The middle of pradosha, the first part of the night, which evening rites go by.
const EVENING_AFTER_SUNSET: chrono::Duration = chrono::Duration::minutes(72);

/// Normalize an angle in degrees to the range [0, 360).
fn normalize_degrees(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Normalize an angle in degrees to the range (-180, 180].
fn signed_degrees(deg: f64) -> f64 {
    let wrapped = normalize_degrees(deg);
    if wrapped > 180.0 {
        wrapped - 360.0
    } else {
        wrapped
    }
}

/// Nakshatras and yogas divide the circle into 27 parts of 13°20′.
const SEGMENT_27_DEG: f64 = 360.0 / 27.0;

fn sign_at(sidereal_longitude: f64) -> ZodiacSign {
    let index = ((sidereal_longitude / 30.0).floor() as u8 % 12) + 1;
    ZodiacSign::from_index(index)
        .unwrap_or_else(|| unreachable!("index is always 1..=12 by modular arithmetic"))
}

fn nakshatra_at(sidereal_moon: f64) -> Nakshatra {
    let index = ((sidereal_moon / SEGMENT_27_DEG).floor() as u8 % 27) + 1;
    Nakshatra::from_index(index)
        .unwrap_or_else(|| unreachable!("index is always 1..=27 by modular arithmetic"))
}

fn yoga_at(sidereal_sun: f64, sidereal_moon: f64) -> Yoga {
    let sum = normalize_degrees(sidereal_sun + sidereal_moon);
    let index = ((sum / SEGMENT_27_DEG).floor() as u8 % 27) + 1;
    Yoga::from_index(index)
        .unwrap_or_else(|| unreachable!("index is always 1..=27 by modular arithmetic"))
}

/// Where the sun and moon are taken from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LongitudeModel {
    /// VSOP87 and ELP-2000/82 with the Lahiri ayanamsa.
    Modern,
    /// The method of Nepal's official panchanga.
    SuryaSiddhanta,
}

impl LongitudeModel {
    fn for_location(location: &Location) -> Self {
        if location.follow_nepal_social_calendar {
            LongitudeModel::SuryaSiddhanta
        } else {
            LongitudeModel::Modern
        }
    }
}

/// The span between two consecutive new moons (amavasyas).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lunation {
    pub start_jd: f64,
    pub end_jd: f64,
    /// Sidereal sign of the sun at the starting new moon, which names the month.
    pub start_sign: ZodiacSign,
    /// The same at the ending one, which names the month that follows.
    pub end_sign: ZodiacSign,
    /// No sankranti falls inside: the sun is in the same sign at both new moons.
    pub is_adhik: bool,
}

impl Lunation {
    pub fn contains(&self, jd: f64) -> bool {
        self.start_jd <= jd && jd < self.end_jd
    }
}

/// Convert a Julian Day to a UTC datetime (exact, via the Unix epoch).
pub fn jd_to_datetime(jd: f64) -> Result<DateTime<Utc>> {
    // Unix epoch 1970-01-01T00:00:00Z is JD 2440587.5.
    let unix_secs = (jd - 2_440_587.5) * 86_400.0;
    DateTime::<Utc>::from_timestamp_millis((unix_secs * 1000.0).round() as i64).ok_or_else(|| {
        BsCalendarError::AstronomicalError(format!("Julian Day {jd} is out of representable range"))
    })
}

/// Astronomical service for sun and moon calculations
pub struct AstronomicalService {
    override_provider: Option<Box<dyn TithiOverrideProvider>>,
}

impl AstronomicalService {
    pub fn new() -> Self {
        AstronomicalService {
            override_provider: None,
        }
    }
}

impl Default for AstronomicalService {
    fn default() -> Self {
        Self::new()
    }
}

impl AstronomicalService {
    pub fn with_overrides(provider: Box<dyn TithiOverrideProvider>) -> Self {
        AstronomicalService {
            override_provider: Some(provider),
        }
    }

    /// Get accurate sunrise time for a given date and location
    pub fn get_sunrise(&self, date: NaiveDate, location: &Location) -> Result<NaiveTime> {
        let dt = date.and_hms_opt(12, 0, 0).expect("12:00:00 is always a valid time");
        let timestamp_ms = dt.and_local_timezone(Utc).single().expect("UTC has no ambiguous times").timestamp_millis();

        let times = get_times(
            Timestamp(timestamp_ms),
            location.latitude,
            location.longitude,
            None,
        );

        // Convert timestamp (ms) back to DateTime<Utc>
        let sunrise_secs = times.sunrise.0 / 1000;
        let sunrise_nanos = ((times.sunrise.0 % 1000) * 1_000_000) as u32;

        let sunrise_dt =
            DateTime::<Utc>::from_timestamp(sunrise_secs, sunrise_nanos).ok_or_else(|| {
                BsCalendarError::AstronomicalError("Failed to calculate sunrise".to_string())
            })?;

        // Adjust to local time using the location's offset
        let sunrise_local =
            sunrise_dt + chrono::Duration::minutes(location.timezone_offset_mins as i64);

        Ok(sunrise_local.time())
    }

    /// Get accurate sunset time for a given date and location
    pub fn get_sunset(&self, date: NaiveDate, location: &Location) -> Result<NaiveTime> {
        let dt = date.and_hms_opt(12, 0, 0).expect("12:00:00 is always a valid time");
        let timestamp_ms = dt.and_local_timezone(Utc).single().expect("UTC has no ambiguous times").timestamp_millis();

        let times = get_times(
            Timestamp(timestamp_ms),
            location.latitude,
            location.longitude,
            None,
        );

        // Convert timestamp (ms) back to DateTime<Utc>
        let sunset_secs = times.sunset.0 / 1000;
        let sunset_nanos = ((times.sunset.0 % 1000) * 1_000_000) as u32;

        let sunset_dt =
            DateTime::<Utc>::from_timestamp(sunset_secs, sunset_nanos).ok_or_else(|| {
                BsCalendarError::AstronomicalError("Failed to calculate sunset".to_string())
            })?;

        // Adjust to local time using the location's offset
        let sunset_local =
            sunset_dt + chrono::Duration::minutes(location.timezone_offset_mins as i64);

        Ok(sunset_local.time())
    }

    /// Calculate the Tithi at a specific moment for a given location.
    pub fn calculate_tithi_with_location(
        &self,
        date_time: DateTime<Utc>,
        location: &Location,
    ) -> Result<Tithi> {
        self.calculate_tithi_full_with_location(date_time, location)
            .map(|(t, _)| t)
    }

    pub fn calculate_tithi_full_with_location(
        &self,
        date_time: DateTime<Utc>,
        location: &Location,
    ) -> Result<(Tithi, bool)> {
        // Check for overrides first
        if let Some(ref provider) = self.override_provider {
            let offset = chrono::FixedOffset::east_opt(location.timezone_offset_mins * 60)
                .expect("timezone_offset_mins is within ±24h");
            let local_dt = date_time.with_timezone(&offset);
            if let Some(overridden) = provider.get_override(local_dt.date_naive(), location) {
                return Ok((overridden, true));
            }
        }

        self.calculated_tithi(date_time, location).map(|tithi| (tithi, false))
    }

    fn calculated_tithi(&self, date_time: DateTime<Utc>, location: &Location) -> Result<Tithi> {
        let jd = self.get_julian_day(date_time);
        let diff = self.elongation(jd, LongitudeModel::for_location(location));

        let tithi_index = (diff / 12.0).floor() as u8 + 1;

        if tithi_index <= 15 {
            Tithi::from_paksha_day(Paksha::Shukla, tithi_index)
        } else {
            Tithi::from_paksha_day(Paksha::Krishna, tithi_index - 15)
        }
    }

    /// The instant on `date` that `time` stands for.
    pub fn instant_of(
        &self,
        date: NaiveDate,
        time: TithiTime,
        location: &Location,
    ) -> Result<DateTime<Utc>> {
        let offset = chrono::FixedOffset::east_opt(location.timezone_offset_mins * 60)
            .expect("timezone_offset_mins is within ±24h");
        let in_utc = |day: NaiveDate, local: NaiveTime| {
            day.and_time(local)
                .and_local_timezone(offset)
                .single()
                .expect("a fixed offset has no ambiguous times")
                .with_timezone(&Utc)
        };

        let sunrise = in_utc(date, self.get_sunrise(date, location)?);
        if time == TithiTime::Sunrise {
            return Ok(sunrise);
        }
        let sunset = in_utc(date, self.get_sunset(date, location)?);
        let daylight = sunset - sunrise;
        Ok(match time {
            TithiTime::Sunrise => sunrise,
            TithiTime::Midday => sunrise + daylight / 2,
            TithiTime::Afternoon => sunrise + daylight * 7 / 10,
            TithiTime::Evening => sunset + EVENING_AFTER_SUNSET,
            TithiTime::Midnight => {
                let tomorrow = date + chrono::Duration::days(1);
                let next_sunrise = in_utc(tomorrow, self.get_sunrise(tomorrow, location)?);
                sunset + (next_sunrise - sunset) / 2
            }
        })
    }

    /// The tithi that counts for `date` when it is read at `time`.
    ///
    /// The corrections are of the sunrise tithi, so another time does not take
    /// them.
    pub fn tithi_of_day_at(
        &self,
        date: NaiveDate,
        time: TithiTime,
        location: &Location,
    ) -> Result<Tithi> {
        let instant = self.instant_of(date, time, location)?;
        match time {
            TithiTime::Sunrise => self.calculate_tithi_with_location(instant, location),
            _ => self.calculated_tithi(instant, location),
        }
    }

    /// Calculate the primary Tithi for a given calendar date at a specific location.
    /// This is the Tithi active at the moment of local sunrise.
    pub fn calculate_tithi_for_date(&self, date: NaiveDate, location: &Location) -> Result<Tithi> {
        let sunrise = self.get_sunrise(date, location)?;
        let offset = chrono::FixedOffset::east_opt(location.timezone_offset_mins * 60)
            .expect("timezone_offset_mins is within ±24h");

        let sunrise_dt = date
            .and_time(sunrise)
            .and_local_timezone(offset)
            .single()
            .expect("local sunrise time is unambiguous")
            .with_timezone(&Utc);

        self.calculate_tithi_with_location(sunrise_dt, location)
    }

    /// Combined calculation of all daily astronomical info
    /// Optimized to reuse intermediate calculations (JD, longitudes)
    pub fn get_daily_astro_info(
        &self,
        date_time: DateTime<Utc>,
        location: &Location,
    ) -> Result<DailyAstroInfo> {
        let (tithi, is_overridden) =
            self.calculate_tithi_full_with_location(date_time, location)?;

        let jd = self.get_julian_day(date_time);
        let (sun, moon) =
            self.sidereal_longitudes(jd, LongitudeModel::for_location(location));
        let elongation = normalize_degrees(moon - sun);

        Ok(DailyAstroInfo {
            tithi,
            sun_sign: sign_at(sun),
            moon_sign: sign_at(moon),
            nakshatra: nakshatra_at(moon),
            yoga: yoga_at(sun, moon),
            karana: self.get_karana_from_elongation(elongation),
            is_overridden,
        })
    }

    /// Calculate the primary astronomical info for a given date at sunrise.
    pub fn get_daily_astro_info_for_date(
        &self,
        date: NaiveDate,
        location: &Location,
    ) -> Result<DailyAstroInfo> {
        let sunrise = self.get_sunrise(date, location)?;
        let offset = chrono::FixedOffset::east_opt(location.timezone_offset_mins * 60)
            .expect("timezone_offset_mins is within ±24h");

        let sunrise_dt = date
            .and_time(sunrise)
            .and_local_timezone(offset)
            .single()
            .expect("local sunrise time is unambiguous")
            .with_timezone(&Utc);

        self.get_daily_astro_info(sunrise_dt, location)
    }

    /// Moon-sun elongation in degrees, in [0, 360): zero at the new moon.
    fn elongation(&self, jd: f64, model: LongitudeModel) -> f64 {
        let (sun, moon) = self.sidereal_longitudes(jd, model);
        normalize_degrees(moon - sun)
    }

    fn sidereal_longitudes(&self, jd: f64, model: LongitudeModel) -> (f64, f64) {
        match model {
            LongitudeModel::SuryaSiddhanta => surya_siddhanta::sidereal_longitudes(jd),
            LongitudeModel::Modern => {
                let (sun, moon) = self.calculate_longitudes_from_jd(jd);
                (
                    self.get_sidereal_longitude(sun, jd),
                    self.get_sidereal_longitude(moon, jd),
                )
            }
        }
    }

    /// Move `jd` onto the instant the elongation equals `target` degrees.
    ///
    /// `jd` must start within half a turn of that instant. The true elongation
    /// rate stays within a fifth of the mean, so each step leaves at most a
    /// fifth of the previous error.
    fn refine_elongation_crossing(
        &self,
        mut jd: f64,
        target: f64,
        model: LongitudeModel,
    ) -> Result<f64> {
        for _ in 0..MAX_ELONGATION_SEARCH_STEPS {
            let remaining = signed_degrees(target - self.elongation(jd, model));
            if remaining.abs() < ELONGATION_TOLERANCE_DEG {
                return Ok(jd);
            }
            jd += remaining / MEAN_ELONGATION_RATE;
        }
        Err(BsCalendarError::AstronomicalError(
            "Elongation search did not converge".to_string(),
        ))
    }

    /// Find the JD of the first Amavasya (new moon) at or after `jd`.
    pub fn find_next_amavasya(&self, jd: f64) -> Result<f64> {
        self.next_amavasya(jd, LongitudeModel::Modern)
    }

    fn next_amavasya(&self, jd: f64, model: LongitudeModel) -> Result<f64> {
        let elongation = self.elongation(jd, model);
        if signed_degrees(elongation).abs() < ELONGATION_TOLERANCE_DEG {
            return Ok(jd);
        }
        let days_ahead = (360.0 - elongation) / MEAN_ELONGATION_RATE;
        self.refine_elongation_crossing(jd + days_ahead, 0.0, model)
    }

    /// Find the JD of the last Amavasya (new moon) at or before `jd`.
    pub fn find_prev_amavasya(&self, jd: f64) -> Result<f64> {
        self.prev_amavasya(jd, LongitudeModel::Modern)
    }

    fn prev_amavasya(&self, jd: f64, model: LongitudeModel) -> Result<f64> {
        let elongation = self.elongation(jd, model);
        if signed_degrees(elongation).abs() < ELONGATION_TOLERANCE_DEG {
            return Ok(jd);
        }
        let days_back = elongation / MEAN_ELONGATION_RATE;
        self.refine_elongation_crossing(jd - days_back, 0.0, model)
    }

    /// Find the UTC instant at which the tithi active at `from` ends — i.e.
    /// when the moon-sun elongation next crosses a multiple of 12°.
    ///
    /// Published panchangas list tithi start/end times; this exposes the end
    /// boundary of the current tithi. The start of the current tithi is the
    /// end of the previous one.
    pub fn find_tithi_end(&self, from: DateTime<Utc>) -> Result<DateTime<Utc>> {
        self.tithi_end(from, LongitudeModel::Modern)
    }

    /// [`find_tithi_end`](Self::find_tithi_end) as the calendar of `location` has it.
    pub fn find_tithi_end_at_location(
        &self,
        from: DateTime<Utc>,
        location: &Location,
    ) -> Result<DateTime<Utc>> {
        self.tithi_end(from, LongitudeModel::for_location(location))
    }

    fn tithi_end(&self, from: DateTime<Utc>, model: LongitudeModel) -> Result<DateTime<Utc>> {
        let start_jd = self.get_julian_day(from);
        let start_elongation = self.elongation(start_jd, model);
        // Next 12° boundary strictly ahead of the current elongation.
        let boundary = ((start_elongation / 12.0).floor() + 1.0) * 12.0;
        let days_ahead = (boundary - start_elongation) / MEAN_ELONGATION_RATE;

        jd_to_datetime(self.refine_elongation_crossing(start_jd + days_ahead, boundary, model)?)
    }

    /// The lunation (new moon to new moon) that contains `jd`.
    pub fn lunation_containing(&self, jd: f64) -> Result<Lunation> {
        self.lunation(jd, LongitudeModel::Modern)
    }

    /// [`lunation_containing`](Self::lunation_containing) as the calendar of
    /// `location` has it.
    pub fn lunation_at_location(&self, jd: f64, location: &Location) -> Result<Lunation> {
        self.lunation(jd, LongitudeModel::for_location(location))
    }

    fn lunation(&self, jd: f64, model: LongitudeModel) -> Result<Lunation> {
        let start_jd = self.prev_amavasya(jd, model)?;
        let end_jd = self.next_amavasya(start_jd + 1.0, model)?;
        let start_sign = sign_at(self.sidereal_longitudes(start_jd, model).0);
        let end_sign = sign_at(self.sidereal_longitudes(end_jd, model).0);

        Ok(Lunation {
            start_jd,
            end_jd,
            start_sign,
            end_sign,
            is_adhik: start_sign == end_sign,
        })
    }

    /// A moment near the full moon of the lunation that `tithi`, observed at
    /// `jd`, belongs to.
    ///
    /// A published tithi can differ from the computed one by a day, so close to
    /// a new moon `jd` itself may already lie in the neighbouring lunation. The
    /// middle of the lunation never does.
    pub fn mid_lunation_jd(&self, jd: f64, tithi: Tithi) -> f64 {
        let tithis_to_full_moon = 15.5 - f64::from(tithi.index_1_to_30());
        jd + tithis_to_full_moon * 12.0 / MEAN_ELONGATION_RATE
    }

    /// Check if the lunar month containing the given JD is an Adhik (Extra) month.
    /// A lunar month is Adhik if no solar Sankranti occurs within it.
    pub fn is_adhik_month(&self, jd: f64) -> Result<bool> {
        Ok(self.lunation_containing(jd)?.is_adhik)
    }

    /// Get the zodiac sign (1-12) the sun is currently in (Nirayana/Sidereal)
    /// 1 = Mesh (Aries), 12 = Meen (Pisces)
    pub fn get_sun_zodiac_sign(&self, jd: f64) -> ZodiacSign {
        let (sun_long, _) = self.calculate_longitudes_from_jd(jd);
        self.get_sun_zodiac_sign_from_long(sun_long, jd)
    }

    /// Helper: Get Sun Sign from a tropical longitude already computed for `jd`
    /// (avoids recalculating the ephemeris; `jd` is still needed for the ayanamsa).
    pub fn get_sun_zodiac_sign_from_long(&self, sun_long: f64, jd: f64) -> ZodiacSign {
        sign_at(self.get_sidereal_longitude(sun_long, jd))
    }

    /// Get the zodiac sign the moon is currently in (Nirayana/Sidereal)
    pub fn get_moon_zodiac_sign(&self, jd: f64) -> ZodiacSign {
        let (_, moon_long) = self.calculate_longitudes_from_jd(jd);
        self.get_moon_zodiac_sign_from_long(moon_long, jd)
    }

    /// Helper: Get Moon Sign from a tropical longitude already computed for `jd`.
    pub fn get_moon_zodiac_sign_from_long(&self, moon_long: f64, jd: f64) -> ZodiacSign {
        sign_at(self.get_sidereal_longitude(moon_long, jd))
    }

    /// Get the Nakshatra for a given JD based on Moon's longitude
    pub fn get_nakshatra(&self, jd: f64) -> Nakshatra {
        let (_, moon_long) = self.calculate_longitudes_from_jd(jd);
        self.get_nakshatra_from_long(moon_long, jd)
    }

    /// Helper: Get Nakshatra from a tropical longitude already computed for `jd`.
    pub fn get_nakshatra_from_long(&self, moon_long: f64, jd: f64) -> Nakshatra {
        nakshatra_at(self.get_sidereal_longitude(moon_long, jd))
    }

    /// Get the Yoga for a given JD.
    pub fn get_yoga(&self, jd: f64) -> Yoga {
        let (sun_long, moon_long) = self.calculate_longitudes_from_jd(jd);
        self.get_yoga_from_longs(sun_long, moon_long, jd)
    }

    /// Helper: Get Yoga from tropical longitudes already computed for `jd`.
    ///
    /// Yoga is the sum of the sidereal longitudes of sun and moon, divided
    /// into 27 segments of 13°20′ each.
    pub fn get_yoga_from_longs(&self, sun_long: f64, moon_long: f64, jd: f64) -> Yoga {
        yoga_at(
            self.get_sidereal_longitude(sun_long, jd),
            self.get_sidereal_longitude(moon_long, jd),
        )
    }

    /// Get the Karana for a given JD.
    pub fn get_karana(&self, jd: f64) -> Karana {
        let (sun_long, moon_long) = self.calculate_longitudes_from_jd(jd);
        self.get_karana_from_elongation(normalize_degrees(moon_long - sun_long))
    }

    /// Helper: Get Karana from a moon-sun elongation already normalized to [0, 360).
    ///
    /// A karana is half a tithi: half-tithi index = floor(elongation / 6°),
    /// mapped onto the 11 karanas (see [`Karana::from_half_tithi_index`]).
    pub fn get_karana_from_elongation(&self, elongation: f64) -> Karana {
        let k = (elongation / 6.0).floor() as u8 % 60;
        Karana::from_half_tithi_index(k)
            .unwrap_or_else(|| unreachable!("index is always 0..=59 by modular arithmetic"))
    }

    /// Lahiri (Chitrapaksha) ayanamsa in degrees for a given Julian Day.
    ///
    /// Linear model: 23°51′11.5″ at J2000.0 accumulating ~50.29″ per Julian
    /// year. Accurate to well under 0.01° across the supported BS 1975–2100
    /// range, replacing the previous fixed 24.0° approximation (which was
    /// ~0.25° off near the range edges — enough to misassign signs and
    /// nakshatras near boundaries).
    pub fn ayanamsa(&self, jd: f64) -> f64 {
        LAHIRI_AYANAMSA_J2000 + (jd - J2000_JD) * AYANAMSA_RATE_DEG_PER_DAY
    }

    /// Helper to convert tropical longitude to sidereal using the Lahiri ayanamsa.
    fn get_sidereal_longitude(&self, tropical_long: f64, jd: f64) -> f64 {
        normalize_degrees(tropical_long - self.ayanamsa(jd))
    }

    /// Internal helper for longitude calculation from JD
    pub fn calculate_longitudes_from_jd(&self, jd: f64) -> (f64, f64) {
        // High-precision Sun position (VSOP87)
        let (sun_pos, _) = sun::geocent_ecl_pos(jd);
        let sun_long = sun_pos.long.to_degrees() % 360.0;

        // High-precision Moon position (ELP-2000/82)
        let (moon_pos, _) = lunar::geocent_ecl_pos(jd);
        let moon_long = moon_pos.long.to_degrees() % 360.0;

        (sun_long, moon_long)
    }

    pub fn get_julian_day(&self, dt: DateTime<Utc>) -> f64 {
        let decimal_day = dt.day() as f64
            + (dt.hour() as f64 / 24.0)
            + (dt.minute() as f64 / 1440.0)
            + (dt.second() as f64 / 86400.0);

        let date = Date {
            year: dt.year() as i16,
            month: dt.month() as u8,
            decimal_day,
            cal_type: CalType::Gregorian,
        };

        julian_day(&date)
    }
}
