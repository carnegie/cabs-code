//! Time point handling.
//!
//! Speciaties:
//!
//! * Leap second awareness!!
//! * Partial dates and times...
//!
//! ## Leap seocnd awareness
//! Time points are stores as pairs of day number (in MJD), and seconds/subseconds within that day.
//!
//! ## Partial dates and times
//! All Time objects store a "granularity", which specifies to which precision the ...
//!
//! Use term "precision" ?
//! Do not use term "accuracy" - we cannot assure accuracy in here!
//!
//! ## TODO Advanced topics (mostly concerning validation)
//! Potential leap second detection upon validation: (and how about overflow dates?)
//!
//! More Ideas:
//! Use "Calendar" objects as builders and extractors/formatters. ???


pub const FRACS_PER_SECOND: u64 = 1000000;
pub const FRACS_PER_DAY: u64 = FRACS_PER_SECOND * 86400;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]       // FIXME: default!
pub struct Time {
    pub day: i32, // FIXME pub???
    pub usec: u64,
    pub granularity: u32,
}

use std::fmt;



// TODO Something like this to specify resolution (or "precision") (NOT "accuracy"):
pub enum Resolution {
    Years,
    Months,
    Days,
    Hours,
    Seconds(u8)
}


// Make functions generic to work with different ints...???
// private function, no checking!
#[inline]
fn ymd_to_mjd(yr: u32, mo: u32, dy: u32) -> i32 {
    let y = yr as i32 + 4800;
    let p = (mo as i32 - 14) / 12;  // part of year: 0 for Jan/Feb, 1 otherwise
    let m = mo as i32 - 2;  // reduced month (month 1 is March)
    let d = dy as i32 - 2432076;
    (1461 * (y + p)) / 4 + (367 * (m - 12 * p)) / 12 - (3 * ((y + 100 + p) / 100)) / 4 + d
}

#[inline]
fn yo_to_mjd(yr: u32, od: u32) -> i32 {
    let y = yr as i32 + 4800;
    let d = od as i32 - 2431740;
    (1461 * (y - 1)) / 4 - (3 * ((y + 99) / 100)) / 4 + d
}

// NEW NEW NEW

pub struct TimeFormat {
    pub date_sep: char,
    pub datetime_sep: char,
    pub time_sep: char,
    pub min_res: u32
}


pub const ISO8601: TimeFormat = TimeFormat {
    date_sep: '-',
    datetime_sep: 'T',
    time_sep: ':',
    min_res: 0
};


pub struct TimeFormatter<'a> {
    time: &'a Time,
    format: &'a TimeFormat
}


impl fmt::Display for TimeFormatter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (yr, mo, dy, _) = date_from_mjd(self.time.day);
        let ds = self.format.date_sep;
        let dts = self.format.datetime_sep;
        let ts = self.format.time_sep;
        let (hr, mn, sc) = self.time.hms();
        let us = self.time.usec % FRACS_PER_SECOND;
        let ms = us / 1000;

        let g = ::std::cmp::max(self.time.granularity, self.format.min_res);
        if g > 0 {
            write!(f, "{yr:04}")?;
        }
        if g > 1 {
            write!(f, "{ds}{mo:02}")?;
        }
        if g > 2 {
            write!(f, "{ds}{dy:02}")?;
        }
        if g > 3 {
            write!(f, "{dts}{hr:02}")?;
        }
        if g > 4 {
            write!(f, "{ts}{mn:02}")?;
        }
        if g > 5 {
            write!(f, "{ts}{sc:02}")?;
        }
        if g > 6 {
            write!(f, ".{ms:03}")?;  // always a dot?
        }

        Ok(())
    }
}


// ---





/*
/// A wrapper around a `Tm` and format string that implements Display.
pub struct TimeFmt<'a> {
    time: &'a Time, // instant
    // might want to make the following a pointer?
    /// separator between date components (normally '-', or ',' for SEED)
    date_sep: char,
    /// separator between date and time (normally ' ' or 'T')
    datetime_sep: char,
    /// separator between time fields (normally ':', or ',' for SEED)
    time_sep: char,
}


impl<'a> fmt::Display for TimeFmt<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (yr, mo, dy, _) = date_from_mjd(self.time.day);
        let ds = self.date_sep;
        let dts = self.datetime_sep;
        let ts = self.time_sep;
        let (hr, mn, sc) = self.time.hms();
        let us = self.time.usec % FRACS_PER_SECOND;
        let ms = us / 1000;

        let g = self.time.granularity;
        if g > 0 {
            write!(f, "{:04}", yr)?;
        }
        if g > 1 {
            write!(f, "{}{:02}", ds, mo)?;
        }
        if g > 2 {
            write!(f, "{}{:02}", ds, dy)?;
        }
        if g > 3 {
            write!(f, "{}{:02}", dts, hr)?;
        }
        if g > 4 {
            write!(f, "{}{:02}", ts, mn)?;
        }
        if g > 5 {
            write!(f, "{}{:02}", ts, sc)?;
        }
        if g > 6 {
            write!(f, ".{:03}", ms)?;  // always a dot?
        }

        Ok(())
    }
}
*/


// --------------

// A simple default formatter to make life a little easier...
impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        TimeFormatter {
            time: self,
            format: &ISO8601
        }.fmt(f)
    }
}


// ----------------

impl Time {
    #[inline]
    pub fn format<'a>(&'a self, format: &'a TimeFormat) -> TimeFormatter<'a> {
        TimeFormatter {
            time: self,
            format
        }
    }

/*
    // How's the borrowing stuff coming along???
    pub fn iso8601(&self) -> TimeFmt {
        TimeFmt {
            time: self,
            date_sep: '-',
            datetime_sep: 'T',
            time_sep: ':',
        }
    }

    pub fn custom(&self, ds: char, dts: char, ts: char) -> TimeFmt {
        TimeFmt {
            time: self,
            date_sep: dts,
            datetime_sep: ds,
            time_sep: ts,
        }
    }
*/

    /// Construct date from optional year, month, and day components.
    ///
    /// Unlike `from_ymd`, input arguments are optional. Depending, on how many of them
    /// are specified, a time object of varying granularity will be constructed.
    /// Panics if finer granularity components are given with coarser components missing,
    /// e.g. if a month is specified without a year.
    pub fn from_opt_ymd(yr: Option<u32>, mo: Option<u32>, dy: Option<u32>) -> Time {
        if let Some(yr) = yr {
            if let Some(mo) = mo {
                if let Some(dy) = dy {
                    Time {
                        day: ymd_to_mjd(yr, mo, dy),
                        usec: 0,
                        granularity: 3,
                    }
                } else {
                    Time {
                        day: ymd_to_mjd(yr, mo, 1),
                        usec: 0,
                        granularity: 2,
                    }
                }
            } else {
                assert!(dy.is_none());
                Time {
                    day: ymd_to_mjd(yr, 1, 1),
                    usec: 0,
                    granularity: 1,
                }
            }
        } else {
            assert!(mo.is_none() && dy.is_none());
            Time {
                day: 0,
                usec: 0,
                granularity: 0,
            }     // hmm, or return None???
        }
    }

    /// Construct from date in year, month, and day representation.
    pub fn from_ymd(yr: u32, mo: u32, dy: u32) -> Time {
        // validity checks?
        Time {
            day: ymd_to_mjd(yr, mo, dy),
            usec: 0,
            granularity: 3,
        }
    }

    pub fn with_hms(&self, hr: u8, mn: u8, sc: u8) -> Time {
        let usec = FRACS_PER_SECOND * (u64::from(sc) + 60 * (u64::from(mn) + 60 * u64::from(hr)));
        Time {
            day: self.day,
            usec,
            granularity: 6,
        }               // FIXME max(granularity) ??
    }


    /// Construct from date in year and ordinal day (day-of-year) representation.
    pub fn from_od(yr: u32, od: u32) -> Time {
        // validity checks?
        Time {
            day: yo_to_mjd(yr, od),
            usec: 0,
            granularity: 3,
        }
    }

    /// Modified Julian Day number (MJD) of stored date.
    pub fn mjd(&self) -> i32 {
        self.day
    }

    pub fn from_mjd(mjd: i32) -> Time {
        Time {
            day: mjd,
            usec: 0,
            granularity: 3,
        }
    }
    pub fn with_secs(&self, secs: u32) -> Time {
        assert!(secs < 86401);   // TODO and the latter only on leap-sec-days?!
        Time {
            day: self.day,
            usec: u64::from(secs) * FRACS_PER_SECOND,
            granularity: 6,
        }
    }

    pub fn with_ms(&self, ms: u32) -> Time {
        let fracs = u64::from(ms) * (FRACS_PER_SECOND / 1000);
        let secs = self.usec / FRACS_PER_SECOND;
        Time {
            day: self.day,
            usec: secs * FRACS_PER_SECOND + fracs,
            granularity: 9,
        }
    }

    pub fn with_us(&self, us: u32) -> Time {
        let fracs = u64::from(us) * (FRACS_PER_SECOND / 1000000);
        let secs = self.usec / FRACS_PER_SECOND;
        Time {
            day: self.day,
            usec: secs * FRACS_PER_SECOND + fracs,
            granularity: 9,
        }
    }



    pub fn yo(&self) -> (i32, u32) {
        let (yr, _, _, od) = date_from_mjd(self.day);
        (yr, od)
    }

    pub fn hms(&self) -> (u8, u8, u8) {
        let s = self.usec / FRACS_PER_SECOND;
        if s == 86400 {
            // special case: leap second
            (23, 59, 60)
        } else {
            ((s / 3600) as u8, (s % 3600 / 60) as u8, (s % 60) as u8)
        }
    }

    pub fn ms(&self) -> u16 {
        let frac = self.usec % FRACS_PER_SECOND;
        let ms = frac / (FRACS_PER_SECOND / 1000);
        ms as u16
    }
}







// =============================================================================================

// might allow for integer year...? also, make them all uint_fast16_t?
// fn date_from_mjd(yr: &mut i32, mo: &mut u32, dy: &mut u32, od: &mut u32, mjd: i32) {
// let l = mjd + 68569 + 2400000 + 1; /* ??? */
// let n = (4 * l) / 146097;
// let l = l - (146097 * n + 3) / 4;
// let i = (4000 * (l + 1)) / 1461001;
// let l = l - (1461 * i) / 4 + 31;           // day number in adjusted year + 31
// let j = (80 * l) / 2447;               // shifted month number
// let lll = j / 11;
//
// dy = (l - (2447 * j) / 80) as u32;
// mo = (j + 2 - (12 * lll)) as u32;
// let y = 100 * (n - 49) + i + lll;
// yr = y;
// printf(">> l=%d j=%d L=%d       -> %04d:%02d:%02d\n",
//    l, j,   L, *yr, *mo, *dy);
//
// od = yr; // FIXME
// if l > 336 { // Jan/Feb
// od = (l - 336) as u32;
// } else {
// let leap = (y % 4000) == 0 || ((y % 100) != 0 && (y % 4) == 0);
// let lleap = if leap { 1 } else { 0 };
// od = (l + 29 + lleap) as u32;    // FIXME -- what a mess!
// }
// }
//


fn date_from_mjd(mjd: i32) -> (i32, u32, u32, u32) {
    let l = mjd + 68569 + 2400000 + 1;     // ??? MJD to JD stuff...
    let n = (4 * l) / 146097;
    let l = l - (146097 * n + 3) / 4;
    let i = (4000 * (l + 1)) / 1461001;
    let l = l - (1461 * i) / 4 + 31;          // day number in adjusted year + 31
    let j = (80 * l) / 2447;                  // shifted month number (Mar = 1 .. Feb = 12)
    let lll = j / 11;                         // Mar .. Dec = 0, Jan .. Feb = 1

    let dy = (l - (2447 * j) / 80) as u32;    // reversal of j calculation
    let mo = (j + 2 - (12 * lll)) as u32;     // month from j,lll
    let y = 100 * (n - 49) + i + lll;
    let yr = y;
    // printf(">> l=%d j=%d L=%d       -> %04d:%02d:%02d\n",
    //    l, j,   L, *yr, *mo, *dy);

    let od = if lll > 0 {
        // Jan/Feb
        (l - 336) as u32
    } else {
        let leap = (y % 4000) == 0 || ((y % 100) != 0 && (y % 4) == 0);
        let lleap = if leap {
            1
        } else {
            0
        };
        (l + 29 + lleap) as u32
    };

    (yr, mo, dy, od)
}


#[cfg(test)]
mod tests {
    // Some test dates from the Web:
    // Gregorian Date         Julian Day     MJD
    // Noon     1752-09-14    2361222
    // Noon     1858-11-16    2400000
    // Midnight 1858-11-17    2400000.5        0
    // Noon     1858-11-17    2400001          0.5
    // Midnight 1900-01-01    2415020.5    15020
    // Noon     1996-09-03    2450330      50329.5
    // Midnight 2000-01-01    2451544.5    51544
    // Midnight 2100-01-01    2488069.5    88069
    // Midnight 2132-08-31    2499999.5    99999
    // Midnight 2132-09-01    2500000.5   100000

    use super::{Time, TimeFormat, ISO8601};

    #[test]
    fn test_mjd() {
        assert_eq!(0, Time::from_ymd(1858, 11, 17).mjd());
        assert_eq!(15020, Time::from_ymd(1900, 1, 1).mjd());
        assert_eq!(51544, Time::from_ymd(2000, 1, 1).mjd());
        assert_eq!(88069, Time::from_ymd(2100, 1, 1).mjd());
        assert_eq!(88069, Time::from_od(2100, 1).mjd());
        assert_eq!(99999, Time::from_ymd(2132, 8, 31).mjd());
        assert_eq!(100000, Time::from_ymd(2132, 9, 1).mjd());
    }

    #[test]
    fn test_time_fmt() {
        let t = Time::from_ymd(1988, 1, 1);
    //    let s = format!("{}", t.iso8601());
        let s = format!("{}", t.format(&ISO8601));
        assert_eq!("1988-01-01", s);
        let f = TimeFormat { min_res: 5, ..ISO8601 };
        let s = format!("{}", t.format(&f));
        assert_eq!("1988-01-01T00:00", s);
    }
}
