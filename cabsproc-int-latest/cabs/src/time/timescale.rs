#![warn(missing_docs)]

use crate::config::Clock;
use crate::config::Epoch;
//use crate::config::Tape;
//use crate::time::minute_picker;

use super::Minute;
use super::span_time::{TapeTime, Completeness};
use crate::util::fit::Fit;
use crate::InvariantLifetime;
use acqui::util::time::Time;


pub fn est_threshold(minutes: &[Minute]) -> f32 {
    fn est_avg_level(minutes: &[Minute]) -> f32 {
        let mut sum = 0.0;
        for minute in minutes {
            sum += f64::from(minute.stamp.discriminator());
        }
        let avg = sum / f64::from(u32::try_from(minutes.len()).unwrap());
        avg as f32
    }
    est_avg_level(minutes) * 2.0 // FIXME make this adjustable
}

/// A tape's "timescale", i.e. all the conventions/configuration
/// used to measure time during this tape's recording.
/// This consists of the clock model and configuration plus the start year
/// and month of the tape.
#[derive(Debug)]
pub struct TapeTimescale<'t> {
    /// Clock parameters.
    pub clock: Clock,
    /// The year in which the recording was started.
    pub start_year: u16,
    /// A day of the year equal to or precending the start of the
    /// recording. Any day number from the recording's time track
    /// that precedes this pivot day is assumed to belong to the year
    /// following the recording's start year.
    pub start_day: u16,
    /// Fixed offset to apply when transforming to 'true' time.
    pub time_zone_offset: i16,
    // Private: invariant lifetime marker.
    _marker: InvariantLifetime<'t>
}

impl<'t> TapeTimescale<'t> {
    /// Returns whether the clock was a 24h clock.
    /// TODO perhaps change/simplify this to generation check.
    pub fn has_24h_clock(&self) -> bool {
        match self.clock {
            Clock::Gen1 { .. } => false,
            Clock::Gen2 { .. } => true
        }
    }

    /// Create a new `Timescale` from clock model and tape epoch information.
    /// TODO unify epoch into timescale.
    pub fn new(clock: &Clock, epoch: &Epoch) -> TapeTimescale<'t> {
        TapeTimescale {
            clock: clock.clone(),
            start_year: epoch.start_year,
            start_day: epoch.pivot_day,
            time_zone_offset: epoch.time_zone_offset,
            _marker: InvariantLifetime::new()
        }
    }

    /// Create a temporary new `TapeTimescale` and use it via the closure `f`
    /// to produce a result of type `R`.
    pub fn use_new<F, R>(clock: &Clock, epoch: &Epoch, f: F) -> R
    where
        F: for<'new_id> FnOnce(TapeTimescale<'new_id>) -> R,
    {
        let timescale = TapeTimescale {
            clock: clock.clone(),
            start_year: epoch.start_year,
            start_day: epoch.pivot_day,
            time_zone_offset: epoch.time_zone_offset,
            _marker: InvariantLifetime::new()
        };
        f(timescale)
    }


    /// Estimate a span's start time from a slice of `Minute`s.
    pub fn est_start(&self, minutes: &[Minute], threshold: f32) -> TapeTime<'t> {
//        let mut start = self.est_start_minute_and_cycle(minutes, level_threshold);
        let mut start = self.est_start_minute_and_cycle_new(minutes, threshold);

        if start.is_complete(Completeness::Hours) {
            start = self.est_start_ordinal_day(minutes, start);
        }
        start
    }

// ======

    // Internal: helper function (for now)
    fn _est_start_minute_and_cycle(&self, minutes: &[Minute], level_threshold: f32) -> TapeTime<'t> {
        assert!(!minutes.is_empty());

/*
        let mut temp = Vec::new();
        for minute in minutes {
            temp.push(minute.stamp.discriminator());
        }
        temp.sort_unstable_by(f32::total_cmp);
        let median_disc = temp[temp.len()/2];
        //println!("AVERAGE discriminator: {avg} {med} {}", med * 1.5);
*/
        let clock = &self.clock;
        let start = TapeTime::new();
        let mut best_fit = None;
        for hr in 0u32 .. self.clock.cycle_length() {
            for mn in 0u32 .. 60u32 {
                let mut fit = Fit::new(start.add_minutes(mn).add_hours(hr));
                for (i, minute) in (0u32..).zip(minutes) {
                    let stamp = &minute.stamp;
                    let test = fit.parameter.add_minutes(i);
                    let (_, test_h, test_m) = test.stamp_parts(self);
                    fit.add_misfit(match clock {
                        Clock::Gen1{..} => stamp.test_12hour_and_minute(clock, test_h, test_m, level_threshold),
                        Clock::Gen2{..} => stamp.test_hour_and_minute(clock, test_h, test_m),
                    });
                }
                //if fit.count < 20 { continue } // NEW: don't accept fits that don't have a minimum amount of evidence
                fit.try_to_improve(&mut best_fit);
            }
        }
        log::debug!("Fitting minute: {:08} {best_fit:?}", minutes[0].position());
        if let Some(best_fit) = best_fit {
            if best_fit.duplicate == 0 {
                return best_fit.parameter
            }
            log::warn!("Duplicate misfits: {}", best_fit.duplicate);
        }
        start
    }


// ========================



    // Internal: helper function (for now)
    fn est_start_minute_and_cycle_new(&self, minutes: &[Minute], level_threshold: f32) -> TapeTime<'t> {
        use crate::util::fit::Fit2;
        use crate::time::Stamp;

        #[derive(Debug, Clone, Default, PartialEq, Eq)]
        pub struct Stats {
            // number of positive discriminator matches relevant to hour estimation
            hour_pos_disc_match: isize,
            // number of positive discriminator matches relevant to minute estimation
            minute_pos_disc_match: isize,
            // number of negative discriminator matches (relevant to hours and minutes alike)
            neg_disc_match: isize,
            // total number of discriminator mismatches
            // optional: some may be left out or weighted
            disc_mismatch: isize
        }

        let clock = &self.clock;
        let update_stats = |stats: &mut Stats, stamp: &Stamp, h: u32, m: u32| {
            if let Some(discriminator) = stamp.discriminator2() {
                if discriminator > level_threshold {
                    if m < clock.default_discriminator_count() {
                        // disc. signal present and in early part of hour
                        stats.minute_pos_disc_match += 1;
                    } else if h.is_multiple_of(12) {
                        // disc. signal present and in late part of cycle-start hour
                        stats.hour_pos_disc_match += 1;
                    } else if m == clock.default_discriminator_count() {
                        // false positives quite common on this minute, downweight
                        // by not counting as either positive or negative
                    } else {
                        // disc. signal present and in late part of non-cycle-start hour
                        stats.disc_mismatch += 1;
                    }
                } else {
                    if m >= clock.default_discriminator_count() && !h.is_multiple_of(12) {
                        // disc. signal absent and in late part of non-cycle-start hour
                        stats.neg_disc_match += 1;
                    } else {
                        // disc. signal absent when it should be present
                        stats.disc_mismatch += 1;
                    }
                }
            }
            // BONUS check hour markers
            if stamp.has_hour_mark() {
                if m < clock.default_discriminator_count() {
                    //stats.minute_pos_disc_match += 8; // strong
                } else {
                    stats.disc_mismatch += 8; // strong
                }
            }

            // optional: may add match on hour marker here
        };

        fn fitness_metric(stats: &Stats) -> isize {
            stats.disc_mismatch // just trying to minimize mismatches??
            - stats.hour_pos_disc_match - stats.minute_pos_disc_match - stats.neg_disc_match
        }

        let mut best_fit = None;

        for hr in 0u32 .. clock.cycle_length() {

            for mn in 0u32 .. 60u32 {
                let parameter = TapeTime::new().add_minutes(mn).add_hours(hr);
                let mut fit = Fit2::new(parameter);

                for (i, minute) in (0u32..).zip(minutes) {
                    let j = hr * 60 + mn + i;
                    let hr = j / 60; let mn = j % 60;
                    update_stats(fit.stats_mut(), &minute.stamp, hr, mn);
                }
                fit.improve_best(&mut best_fit, fitness_metric);
            }
        }

        if let Some(best_fit) = best_fit {
            // TODO check unique ---> NOT WORKING if hour marker not found
            println!("FINFIT: {:09} {best_fit:?}", minutes[0].position());

            let stats = best_fit.stats().clone();
            let minutes = best_fit.parameter().minute_since_epoch();
            let mut start = TapeTime::new();
            if stats.minute_pos_disc_match > 20 && stats.neg_disc_match > 20 {
                start = start.add_minutes(minutes % 60);
                if stats.hour_pos_disc_match > 20 {
                    start = start.add_hours(minutes / 60);
                }
            } 
            return start;
        }
        TapeTime::new()
    }


// ========


    // Internal: helper function (for now)
    fn _est_start_minute(&self, minutes: &[Minute]) -> TapeTime<'t> {
        assert!(!minutes.is_empty());
        //let position = minutes[0].position(); // minutes may not be zero

        let start = TapeTime::new();
        let mut best_fit = None;
        for mn in 0u32 .. 60u32 {
            let mut fit = Fit::new(start.add_minutes(mn));
            for (i, minute) in (0u32..).zip(minutes) {
                let test = fit.parameter.add_minutes(i);
                let (_, _, test_m) = test.stamp_parts(self);
                fit.add_misfit(minute.stamp.test_minute(&self.clock, test_m));
            }
            fit.try_to_improve(&mut best_fit);
        }
        //println!("Fitting minute: {position:08} {best_fit:?}");
        if let Some(best_fit) = best_fit {
            if best_fit.duplicate == 0 { // NEW
                return best_fit.parameter
            } else {
                log::warn!("Duplicate fit parameter: {best_fit:?}");
            }
        }
        //println!("Fitting minute: {position:08} failed");
        start
    }

    // Internal: helper function (for now)
    fn _est_start_hour(&self, minutes: &[Minute], start: TapeTime<'t>) -> TapeTime<'t> {
        let mut best_fit = None;
        for hr in 0u32 .. 24u32 {
            let mut fit = Fit::new(start.add_hours(hr));
            for (i, minute) in (0u32..).zip(minutes) {
                let test = fit.parameter.add_minutes(i);
                let (_, test_h, test_m) = test.stamp_parts(self);
                fit.add_misfit(minute.stamp.test_hour(&self.clock, test_h, test_m));
            }
            if fit.count < 20 { continue } // NEW: don't accept fits that don't have a minimum amount of evidence
            fit.try_to_improve(&mut best_fit);
        }
        if let Some(best_fit) = best_fit {
            // TODO check unique?
            return best_fit.parameter
        }
        start
    }

    // Internal
    fn est_start_ordinal_day(&self, minutes: &[Minute], start: TapeTime<'t>) -> TapeTime<'t> {
        let is_leap_year = is_leap_year(self.start_year);
        let year_len = 365 + u32::from(is_leap_year);

        let mut best_fit = None;
        for od in 1u32 ..= year_len {
            // FIXME following seems necessary but is VERY CLUNKY:
            let od2 = od + year_len * u32::from(od < self.start_day as u32);
            let mut fit = Fit::new(start.add_days(od2));
            for (i, minute) in (0u32..).zip(minutes) {
                let test = fit.parameter.add_minutes(i);
                let (stamp_day, _, _) = test.stamp_parts(self);
                fit.add_misfit(minute.stamp.test_day(stamp_day));
                // FIXME does above test really make sense?
            }
            fit.try_to_improve(&mut best_fit);
        }
        //println!("Fitting day: {best_fit:?}");
        if let Some(best_fit) = best_fit {
            // TODO check unique?
            return best_fit.parameter
        }
        //println!("Fitting day: failed");
        start
    }    


    /// Convert a tape-specific `SpanTime` into an absolute Time.
    /// This step merges the year number stored in the Epoch into
    /// the `TimeStamp`, making it a "stand-alone" object.
    #[must_use] pub fn time(&self, time: TapeTime) -> Option<Time> {
        if let Some((y, o, h, m)) = time.parts_if_good(self) {
            // second within day:
            let s = h * 3600 + m * 60;

            let mut t = Time::from_od(y as u32, o);
            t.usec = u64::from(s) * ::acqui::util::time::FRACS_PER_SECOND;
            t.granularity = 5; //7;   // only has minute-resolution

            // NEW: apply shift due to timezone!!!
            assert!(self.time_zone_offset >= 0); // haven't tested other case yet
            // this should be precomputed:
            let offset = self.time_zone_offset as u64 * 3600 * ::acqui::util::time::FRACS_PER_SECOND;
            if t.usec < offset {
                t.usec += 24 * 3600 * ::acqui::util::time::FRACS_PER_SECOND;
                t.day -= 1;
            } 
            t.usec -= offset;
            Some(t)
        } else {
            None
        }
    }

    /// Return year and day for a day number counted from the tape's epoch.
    /// FIXME this is awkward - need to better integrate
    pub fn year_and_day(&self, rd: u32) -> (u16, u32, u32) {
        fn days_in_year(year: u16) -> u32 {
            365 + u32::from(is_leap_year(year))
        }
        let mut yr = self.start_year;
        let mut od = rd;
        let mut max = days_in_year(yr);
        while od > max {
            od -= max;
            yr += 1;
            max = days_in_year(yr);
        }
        let od_stamp = if od == max { 0 } else { od };
        (yr, od, od_stamp)
    }
}


// internal helper function
fn is_leap_year(year: u16) -> bool {
    year.is_multiple_of(4) && !year.is_multiple_of(100) && year.is_multiple_of(400)
}
