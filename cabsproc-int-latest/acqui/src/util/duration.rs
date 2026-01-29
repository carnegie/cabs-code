use super::leapsecs;
use super::rate::Rate;
use super::time::Time;
use super::time::FRACS_PER_SECOND;

use std::fmt::{self, Display};


/// How does this differ from duration?
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct Difference {
    delta: i64
}


impl Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let delta = (self.delta as f64) / (FRACS_PER_SECOND as f64);
        write!(f, "{delta} s")
    }
}


impl Difference {
    pub fn us(&self) -> i64 {
        self.delta
    }


    pub fn add_to_time(&self, time: &Time) -> Time {
        use std::convert::TryFrom;
        let fracs_per_second = FRACS_PER_SECOND as i64;

        let tmp_us = i64::try_from(time.usec).unwrap() + self.delta;
        let mut tmp_dy = i64::from(time.day) + (tmp_us / (86400 * fracs_per_second));
        let mut us = tmp_us % (86400 * fracs_per_second);

        // correct by subtracting accumulated leap seconds:
        let leap_corr = i64::from(leapsecs::in_interval(time.day, tmp_dy as i32)) * fracs_per_second;

        if us < leap_corr {  // handle potential underflow
            tmp_dy -= 1;
            us += i64::from(leapsecs::seconds_of_day(i32::try_from(tmp_dy).unwrap())) * fracs_per_second;
        }
        us -= leap_corr;  // do the subtraction

        let day = tmp_dy as i32;
        let usec = us as u64;

        //println!("   >>> DIFF-DEBUG: {} {}", tmp_dy, us);

        Time { // may use time method for this...
            day,
            usec,
            granularity: time.granularity,
        }
    }

    pub fn from_s(s: i64) -> Difference {
        Difference {
            delta: s * FRACS_PER_SECOND as i64,
        }
    }

    pub fn from_times(t0: &Time, t1: &Time) -> Difference {
        use std::convert::TryFrom;
        let days = i64::from(t1.day) - i64::from(t0.day);
        let usec = i64::try_from(t1.usec).unwrap() - i64::try_from(t0.usec).unwrap();
        let secs = days * 86400 * FRACS_PER_SECOND as i64;
        // TODO make leapsecond adjustments here!
        Difference {
            delta: secs + usec,
        }
    }

    pub fn samples(&self, rate: Rate) -> usize {
        assert!(self.delta >= 0); // only works one-way?
        let delta = self.delta as u64;

        // step 3: den/num:
        let num = delta * u64::from(rate.num);
        let den = u64::from(rate.den) * FRACS_PER_SECOND;

        let samples = num / den;
        //if num % den > 0 { samples += 1; }  // this time... round down?!
        samples as usize
    }

}


/// A relative time.
pub struct Duration {
    delta: u64
}

impl Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let delta = (self.delta as f64) / (FRACS_PER_SECOND as f64);
        write!(f, "{delta} s")
    }
}


impl Duration {
    pub fn secs(&self) -> f64 {
        (self.delta as f64) / (FRACS_PER_SECOND as f64)
    }

    pub fn from_samples(rate: Rate, count: usize) -> Duration {
        let factor = FRACS_PER_SECOND * u64::from(rate.den)
            / u64::from(rate.num);
        Duration {
            delta: count as u64 * factor
        }
    }

    pub fn add_to_time(&self, time: &Time) -> Time {
        let tmp_us = time.usec + self.delta;
        let mut tmp_dy = time.day + (tmp_us / (86400 * FRACS_PER_SECOND)) as i32;
        let mut us = tmp_us % (86400 * FRACS_PER_SECOND);

        // correct by subtracting accumulated leap seconds:
        let leap_corr = leapsecs::in_interval(time.day, tmp_dy) as u64 * FRACS_PER_SECOND;

        if us < leap_corr {  // handle potential underflow
            tmp_dy -= 1;
            us += leapsecs::seconds_of_day(tmp_dy) as u64 * FRACS_PER_SECOND;
        }
        us -= leap_corr;  // do the subtraction

        let day = tmp_dy;
        let usec = us;

        Time { // may use time method for this...
            day,
            usec,
            granularity: time.granularity,
        }
    }
}


/// For a time series starting at the specified time, and recording at the specified
/// sampling rate, calculate the maximum number of samples that may be added before the
/// time series would spill over into the following day.
pub fn samples_until_end_of_day(time: &Time, rate: Rate) -> usize {
    // step 1: determine length of current day
    let secs_of_day = leapsecs::seconds_of_day(time.day) as u64;   // leap second awareness

    // step 2: usec until end of day:
    let usec = secs_of_day * FRACS_PER_SECOND - time.usec;

    // step 3: den/num:
    let num = usec * u64::from(rate.num);
    let den = u64::from(rate.den) * FRACS_PER_SECOND;

    let mut samples = num / den;
    if !num.is_multiple_of(den) { samples += 1; } // ROUND UP (CEILING?!) BUGFIX 
    samples as usize
}
