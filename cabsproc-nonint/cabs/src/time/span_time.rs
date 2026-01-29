use std::fmt;
//use super::epoch::Epoch;
use super::Timescale;


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Completeness {   // use repr(u8) or such???
    None = 0, Minutes = 1, Hours = 2, Cycles = 3, Days = 4
}

impl Default for Completeness {
    fn default() -> Self {
        Self::None
    }
}

impl Completeness {
    fn raise(self, other: Self) -> Self {
        std::cmp::max(self, other)
    }
}


// -----------


/// Start time of a `Span`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpanTime {
    // minutes since start of epoch
    inner: u32,
    // completeness of time information (only minutes or minutes+hours, etc.)
    completeness: Completeness
}


// TODO: Unify SpanTime
// Perhaps just use a 12h clock for SpanTime throughout and convert to 24h
// clock only when converting from SpanTime to output Time. This might remove
// a bunch of special case handling for gen1 vs gen2 clocks, which has proven
// error prone.

// when comparing, do need the clock and epoch information...
// clock for hour checks, epoch for day numbers (epoch holds not only year!)

// TODO following helper class is probabaly useless
/// Helper struct for printing span times with [`format!`] and `{}`.
// TODO perhaps don't link full timescale, but just one or two flags that matter...
pub struct Display<'a> {
    time: SpanTime,
    timescale: &'a Timescale
}


// HACK: used for displaying "REDUNDANT" flags in Hint applicator
// TODO: comparison should be moved to SpanTime -- doesn't really make sense for Display(?)
impl PartialEq for Display<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.time.inner == other.time.inner
    }
}


impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (_, od, hr, mn) = self.time.parts2(self.timescale);

        if self.time.completeness == Completeness::Days {
            write!(f, "{od:03}")?;
        } else {
            write!(f, "---")?;
        }

        if self.time.completeness >= Completeness::Hours {
            if self.timescale.has_24h_clock() {
                write!(f, " {hr:02}")?;
            } else {
                let cycle_hr = hr % 12 + u32::from(hr % 12 == 0) * 12;
                write!(f, " {cycle_hr:02}")?;
            }
        } else {
            write!(f, " --")?;
        }

        if self.time.completeness >= Completeness::Minutes {
            write!(f, ":{mn:02}")?;
        } else {
            write!(f, ":--")?;
        }

        if !self.timescale.has_24h_clock() {
            if self.time.completeness >= Completeness::Cycles {
                let cycle_id = ['A', 'P'][usize::from(hr >= 12)];
                write!(f, "{cycle_id}")?;
            } else {
                write!(f, "-")?;
            }
        }

        Ok(())
    }    
}


impl SpanTime {
    pub fn display<'a>(self, timescale: &'a Timescale) -> Display<'a> {
        Display { time: self, timescale }
    }

    pub fn display_at_index<'a>(self, timescale: &'a Timescale, index: u32) -> Display<'a> {
        Display {
            time: SpanTime { inner: self.inner + index, .. self },
            timescale
        }
    }

    pub fn is_complete(&self, completeness: Completeness) -> bool {
        self.completeness >= completeness
    }

    /// Extracts a tuple of ordinal day, hour and minute from a `SpanTime`.
    /// This function uses regular day numbering ranging from 1 through 365/366.
    #[must_use] pub fn parts2(self, timescale: &Timescale) -> (u16, u32, u32, u32) {
        let (rd, hr, mn) = self.raw_parts();
        let (yr, od, _) = timescale.year_and_day(rd);
        (yr, od, hr, mn)
    }

    /// Extracts a tuple of ordinal day, hour and minute from a `SpanTime`.
    /// This function uses alternate day numbering as used in tape BCD timestamps,
    /// assigning the number 0 to the final day of the year.
    #[must_use] pub fn stamp_parts(self, timescale: &Timescale) -> (u32, u32, u32) {
        let (rd, hr, mn) = self.raw_parts();
        let (_, _, od) = timescale.year_and_day(rd);
        (od, hr, mn)
    }

    /// Extracts ordinal day, hour and minute ONLY if complete time stamp.
    #[must_use] pub fn parts_if_good(self, timescale: &Timescale) -> Option<(u16, u32, u32, u32)> {
        if self.completeness == Completeness::Days {
            Some(self.parts2(timescale))
        } else {
            None
        }
    }

    /// Creates a `TimeSpan` that starts `minutes` later than the original.
    #[must_use] pub fn add_minutes(self, minutes: u32) -> SpanTime {
        SpanTime {
            inner: self.inner + minutes,
            completeness: self.completeness.raise(Completeness::Minutes)
        }
    }

    /// Creates a `TimeSpan` that starts `hours` later than the original.
    pub fn add_hours(self, hours: u32) -> SpanTime {
        assert!(self.completeness <= Completeness::Hours); //??
        SpanTime {
            inner: self.inner + hours * 60,
            completeness: self.completeness.raise(Completeness::Hours)
        }
    }

    /// Creates a `TimeSpan` that starts `days` later than the original.
    pub fn add_days(self, days: u32) -> SpanTime {
        SpanTime {
            inner: self.inner + days * 1440,
            completeness: self.completeness.raise(Completeness::Days)
        }
    }

    pub fn update_day(&mut self, index: u32, day_at_index: u32) {
        // FIXME may need to change using epoch-pivot day
        let old_day = self.inner / 1440;
        let old_day_at_index = (self.inner + index) / 1440;
        let new_day = old_day + day_at_index - old_day_at_index;
        //println!("HINT: {old_day} {old_day_at_index} {day_at_index} => {new_day}");
        self.inner = new_day * 1440 + self.inner % 1440;
        self.completeness = Completeness::Days;
    }

    fn raw_parts(&self) -> (u32, u32, u32) {
        let o = self.inner / 1440;
        let h = self.inner % 1440 / 60;
        let m = self.inner % 60;
        (o, h, m)
    }

    // TODO update_hour may require different handling for 12h vs 24h clocks
    pub fn update_hour(&mut self, index: u32, hour_at_index: u32) {
        let (old_od, old_hr, old_mn) = self.raw_parts();
        let old_hr_at_index = (self.inner + index) % 1440 / 60;
        let shifted_hr = old_hr + hour_at_index - old_hr_at_index;
        let new_hr = shifted_hr % 24; // TODO 12h clock handling?
        self.inner = old_od * 1440 + new_hr * 60 + old_mn;
        self.completeness.raise(Completeness::Hours);
    }

    pub fn update_cycle(&mut self, index: u32, cycle_at_index: u32) {
        let old_od = self.inner / 1440;
        let old_cycle = self.inner % 1440 / 720;
        let old_hr = self.inner % 720 / 60; // 0..11 within cycle
        let old_mn = self.inner % 60;
        let old_cycle_at_index = (self.inner + index) % 1440 / 720;
        let shifted_cycle = old_cycle + cycle_at_index - old_cycle_at_index;
        let new_cycle = shifted_cycle % 2;
        self.inner = old_od * 1440 + new_cycle * 720 + old_hr * 60 + old_mn;
        self.completeness.raise(Completeness::Cycles);
    }

    pub fn update_minute(&mut self, index: u32, minute_at_index: u32) {
        let (old_od, old_hr, old_mn) = self.raw_parts();
        let old_mn_at_index = (self.inner + index) % 60;
        let shifted_mn = old_mn + minute_at_index - old_mn_at_index;
        let new_mn = shifted_mn % 60;
        self.inner = old_od * 1440 + old_hr * 60 + new_mn;
        self.completeness.raise(Completeness::Minutes);
    }

    /// Test if `next` time follows `prev` time by exactly `offset` minutes.
    /// TODO expand to test of hours/days with report on how far stuff matches?
    pub fn test_continuity(self, next: SpanTime, offset: u32) -> bool {
//        let pred = self.add_minutes(offset);
//        println!("REDUCE GAPS:          pred: {pred} // next: {next}", pred.display());

        if self.completeness < Completeness::Minutes || next.completeness < Completeness::Minutes {
            return false
        }
//        let pred = self.add_minutes(offset);
//        println!("REDUCE GAPS: {pred} {next}");
        let pred = self.inner + offset;
        println!("test_continuity: {:02} {:02}", pred % 60, next.inner % 60);
        if pred % 60 != next.inner % 60 {
            return false // minutes mismatch
        }
        // may continue with test for hours if minutes did match
        true
    }

    /// Return the minutes since the start of the `Epoch`.
    ///
    /// TODO: This method may not be necessary; it is currently only
    /// used for create plottable diagnosic output (sample rate graph).
    #[must_use] pub fn minute_since_epoch(self) -> u32 {
        self.inner
    }
}

