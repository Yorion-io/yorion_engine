//! Sun and moon by the Surya Siddhanta, the method Nepal's panchanga is made with.
//!
//! The Nepal Panchanga Nirnayak Vikas Samiti requires the panchanga section of
//! every almanac to be calculated this way (notice of 2083-05-21, "सौरोक्त पद्धति").
//! Modern positions put the end of a tithi up to several hours elsewhere, which
//! changes the sunrise tithi on about one day in ten.

const CIVIL_DAYS_PER_AGE: f64 = 1_577_917_828.0;
const SUN_TURNS_PER_AGE: f64 = 4_320_000.0;
const MOON_TURNS_PER_AGE: f64 = 57_753_336.0;

/// The text has 488,203. Nepal's panchanga uses the traditional correction of
/// four turns less: with it the calculated end times equal the printed ones to
/// the minute, without it they are up to 16 minutes off.
const MOON_APOGEE_TURNS_PER_AGE: f64 = 488_199.0;
const MOON_APOGEE_AT_EPOCH_DEG: f64 = 90.0;

/// Moves one degree in about 31,000 years.
const SUN_APOGEE_DEG: f64 = 77.2867;

const SUN_EPICYCLE_DEG: f64 = 14.0;
const MOON_EPICYCLE_DEG: f64 = 32.0;
const EPICYCLE_SHRINK_DEG: f64 = 1.0 / 3.0;

/// Start of the Kali age, midnight at Ujjain, in Ujjain local mean time.
const EPOCH_JD_UJJAIN: f64 = 588_465.5;
const UJJAIN_LONGITUDE_DEG: f64 = 75.7683;

/// Sidereal longitudes of the sun and the moon in degrees, each in [0, 360),
/// at a Julian Day in universal time.
pub fn sidereal_longitudes(jd: f64) -> (f64, f64) {
    let days = jd + UJJAIN_LONGITUDE_DEG / 360.0 - EPOCH_JD_UJJAIN;

    let sun = true_longitude(
        mean_longitude(days, SUN_TURNS_PER_AGE),
        SUN_APOGEE_DEG,
        SUN_EPICYCLE_DEG,
    );
    let moon = true_longitude(
        mean_longitude(days, MOON_TURNS_PER_AGE),
        MOON_APOGEE_AT_EPOCH_DEG + mean_longitude(days, MOON_APOGEE_TURNS_PER_AGE),
        MOON_EPICYCLE_DEG,
    );

    (sun, moon)
}

fn mean_longitude(days: f64, turns_per_age: f64) -> f64 {
    (days * turns_per_age / CIVIL_DAYS_PER_AGE).rem_euclid(1.0) * 360.0
}

/// The mean longitude corrected by an epicycle that shrinks away from the apsides.
fn true_longitude(mean: f64, apogee: f64, epicycle: f64) -> f64 {
    let sine = (mean - apogee).to_radians().sin();
    let circumference = (epicycle - EPICYCLE_SHRINK_DEG * sine.abs()) / 360.0;
    let correction = (circumference * sine).asin().to_degrees();
    (mean - correction).rem_euclid(360.0)
}
