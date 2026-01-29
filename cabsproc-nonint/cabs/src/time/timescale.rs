use super::Clock;
use super::Epoch;
use super::Minute;
use super::span_time::{SpanTime, Completeness};
use crate::util::fit::Fit;

use acqui::util::time::Time;


#[derive(Debug, Clone)]
pub struct Timescale {
    clock: Clock,
    epoch: Epoch
}

impl Timescale {
    pub fn has_24h_clock(&self) -> bool {
        match self.clock {
            Clock::Gen1 { .. } => false,
            Clock::Gen2 { .. } => true
        }
    }


    pub fn new(clock: &Clock, epoch: &Epoch) -> Timescale {
        Timescale {
            clock: clock.clone(),
            epoch: epoch.clone()
        }
    }

    pub fn start_year(&self) -> u16 {
        self.epoch.start_year
    }

    // internal: estimate a span start time
    pub fn est_start(&self, minutes: &[Minute]) -> SpanTime {
        /*if minutes.len() < 60 { // HACK disable time decoding for short spans (assuming 12h clock)
            return SpanTime::new(&self.epoch, false)
        }*/

        /*let mut start = self.est_start_minute(minutes);
        if start.is_complete(Completeness::Minutes) {
            start = self.est_start_hour(minutes, start);
        }*/

        let mut start = self.est_start_minute_and_cycle(minutes);


        if start.is_complete(Completeness::Hours) {
            start = self.est_start_ordinal_day(minutes, start);
        }
        start
    }

// ======

    // helper function (for now)
    fn est_start_minute_and_cycle(&self, minutes: &[Minute]) -> SpanTime {
        assert!(!minutes.is_empty());
        let start = SpanTime::default();
        let mut best_fit = None;
        for hr in 0u32 .. self.clock.cycle_length() {
            for mn in 0u32 .. 60u32 {
                let mut fit = Fit::new(start.add_minutes(mn).add_hours(hr));
                for (i, minute) in (0u32..).zip(minutes) {
                    let test = fit.parameter.add_minutes(i);
                    let (_, test_h, test_m) = test.stamp_parts(self);
                    // TODO fit.add_misfit(minute.stamp.test_minute(&self.clock, test_m));
                    fit.add_misfit(minute.stamp.test_hour_and_minute(&self.clock, test_h, test_m));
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


// ========


    // helper function (for now)
    fn _est_start_minute(&self, minutes: &[Minute]) -> SpanTime {
        assert!(!minutes.is_empty());
        //let position = minutes[0].position(); // minutes may not be zero

        let start = SpanTime::default();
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

    // helper function (for now)
    fn _est_start_hour(&self, minutes: &[Minute], start: SpanTime) -> SpanTime {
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


    fn est_start_ordinal_day(&self, minutes: &[Minute], start: SpanTime) -> SpanTime {
        let is_leap_year = self.epoch.is_leap_year();
        let year_len = 365 + u32::from(is_leap_year);

        let mut best_fit = None;
        for od in 1u32 ..= year_len {
            // FIXME following seems necessary but is VERY CLUNKY:
            let od2 = od + year_len * u32::from(od < self.epoch.start_day as u32);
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




        /// Convert a tape-specific `TimeStamp` into an absolute Time.
    /// This step merges the year number stored in the Epoch into
    /// the `TimeStamp`, making it a "stand-alone" object.
    #[must_use] pub fn time(&self, time: SpanTime) -> Option<Time> {
        if let Some((y, o, h, m)) = time.parts_if_good(self) {
            // second within day:
            let s = h * 3600 + m * 60;

            let mut t = Time::from_od(y as u32, o);
            t.usec = u64::from(s) * ::acqui::util::time::FRACS_PER_SECOND;
            t.granularity = 5; //7;   // only has minute-resolution

            // NEW: apply shift due to timezone!!!
            assert!(self.epoch.time_zone_offset >= 0); // haven't tested other case yet
            // this should be precomputed:
            let offset = self.epoch.time_zone_offset as u64 * 3600 * ::acqui::util::time::FRACS_PER_SECOND;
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




    pub fn year_and_day(&self, rd: u32) -> (u16, u32, u32) {
        fn days_in_year(yr: u16) -> u32 {
            let is_leap = (yr % 4 == 0) && ((yr % 100 != 0) || (yr % 400 == 0));
            365 + u32::from(is_leap)
        }
        let mut yr = self.epoch.start_year;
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

