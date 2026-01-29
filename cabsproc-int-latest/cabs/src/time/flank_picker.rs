#![warn(clippy::pedantic)]
#![allow(clippy::similar_names)]

use num_traits::cast::FromPrimitive;

use super::RateEst;
use crate::chunk::Chunk;
use std::io::Write;
use super::Flank;
use super::FlankPicks;
use super::FlankParam;

use std::ops::RangeInclusive;

use crate::config::Clock;

use crate::util::fir;


/// Reusable work buffer for picking flanks.
pub struct FlankPicker<'a> {
    flanks: Vec<Flank>,

    /// Optional output for diagnostics.
    pub log_input: Option<&'a mut dyn Write>, // may have multiple logs for different stages?

    /// Optional output for diagnostics.
    flank_picks_log: Option<&'a mut dyn Write>,
    log_active: Option<usize>,


    /// NEW experiment
    flank_subset: Vec<Flank>,

    //clock: Clock
    marker_freq: usize,
    filter: fir::FirFilter
}


impl<'a> FlankPicker<'a> {
    #[must_use] pub fn new(clock: &Clock) -> Self {
        log::debug!("MARKER-CPS: {}", clock.marker_cycles_per_second());

        let filter = if let Clock::Gen1 { .. } = clock {
            fir::SAVITZKY_GOLAY_N15_D1
            //fir::SAVITZKY_GOLAY_N11_D1
            //fir::SAVITZKY_GOLAY_N7_D1  // working weel for late MAT phase 1 tapes
            
        } else {
            fir::SAVITZKY_GOLAY_N11_D1
        };

        Self {
            flanks: Vec::new(),
            log_input: None,
            flank_picks_log: None,
            log_active: None,
            flank_subset: Vec::new(),
            marker_freq: clock.seconds_per_pulse() * clock.marker_cycles_per_second(),
            filter
        }
    }



    /// Set output for writing optional plottable diagnostics.
    pub fn log_flank_picks(&mut self, flank_picks_log: &'a mut dyn Write) {
        self.flank_picks_log = Some(flank_picks_log);
    }

    /// Enable or disable optional plottable diagnostics.
    /// Helpful for writing diagnostics only for a subset of data.
    pub fn set_log_status(&mut self, log_active: Option<usize>) {
        self.log_active = log_active;
    }

    /// Pick flanks (main method).
    pub fn pick<'b>(&'b mut self, chunk: &'b Chunk) -> FlankPicks<'b> {
        use std::cmp::min;

        let samples = &chunk.samples;

        self.flanks.clear();

        let mut prev_d1 = 0;
        let mut prev_d2 = 0;

        // candidate zero-crossing
        let mut cand: Option<usize> = None;
        // previous extremum (last prior to candidate)
        let mut prev_ext: Option<(usize, i32, i32)> = None;


        // -----
        for (i, win) in samples.windows(self.filter.len()).enumerate() {
            let j = i + self.filter.offset();
            let d0 = win[self.filter.offset()]; // raw input value (could replace by filtered)
            let d1 = self.filter.filter(win);

            let d2 = d1 - prev_d1;

            // check 1st derivative for local extrema
            if d1 > 0 && prev_d2 > 0 && d2 <= 0 {
                // found local maximum
                if let Some(prev_ext) = prev_ext
                    && prev_ext.1 < 0 {
                        // previous extremum was local minimum separated by zero crossing

                        // of the two extrema get the one closer to zero
                        let v = min(-prev_ext.1, d1); // v positive

                        if v > 2
                            && let Some(cand) = cand.take() { // better be true!
                                // previous zero crossing marked a negative flank
                                self.flanks.push(Flank { offset: cand, level: -v });
                            }
                    }
                prev_ext = Some((j, d1, d0));
            } else if d1 < 0 && prev_d2 < 0 && d2 >= 0 {
                // found local minimum
                if let Some(prev_ext) = prev_ext
                    && prev_ext.1 > 0 {
                        // previous extremum was local maximum separated by zero crossing

                        // of the two extrema get the one closer to zero
                        let v = min(prev_ext.1, -d1); // v positive

                        if v > 2
                            && let Some(cand) = cand.take() {
                                // previous zero crossing marked a positive flank
                                self.flanks.push(Flank { offset: cand, level: v });
                            }
                    }
                prev_ext = Some((j, d1, d0));
            }

            // check for zero crossings of first derivative
            if prev_d1 > 0 && d1 <= 0 {
                // found crossing from plus to minus
                cand = Some(j);
            } else if prev_d1 < 0 && d1 >= 0 {
                // found crossing from minus to plus
                cand = Some(j);
            }

            prev_d1 = d1;
            prev_d2 = d2;
        }

        let fit = self.estimate_rate();

        // NEW 24
        self.subset(); // REALIZATION -> subset is not relevant (already taken care of?!)

        // return results in FlankPicks object
        let flanks = FlankPicks {
            chunk,
            flanks: &self.flank_subset, // NEW 24
            fit  // TODO rename to rate (or use TickRate???)
        };

        if let Some(offset) = self.log_active {
            if let Some(ref mut w) = self.log_input {
                let _ = chunk.dump(w, offset);
            }
            if let Some(ref mut w) = self.flank_picks_log {
                let _ = flanks.dump(w, offset);
            }
        }

        flanks
    }

    fn subset(&mut self) {
        self.flank_subset.clear();
        for window in self.flanks.windows(3) {
            if window[0].level > 0 || window[1].level < 0 || window[2].level > 0 {
                self.flank_subset.push(window[1]); // local maximum
            } else if window[0].level < 0 || window[1].level > 0 || window[2].level < 0 {
                self.flank_subset.push(window[1]); // local minimum
            }
        }
    }

    /// Estimate a new set of stats. (V2)
    fn estimate_rate(&self) -> Option<FlankParam> {
        use std::cmp;

        // Step 1: Determine min, max of inter-flank spacing to bound step 2 search space
        let mut extrema: Option<(usize, usize)> = None;

        for window in self.flanks.windows(3) {
            if window[0].level > 0 || window[1].level < 0 || window[2].level > 0 {
                let delta = window[2].offset - window[0].offset;
                match &mut extrema {
                    Some((min, max)) => {
                        *min = cmp::min(*min, delta);
                        *max = cmp::max(*max, delta);
                    },
                    None => {
                        extrema = Some((delta, delta));
                    }
                }
            }
        }

        let Some((min, max)) = extrema else {
            log::warn!("WARNING: NO FLANKS DETECTED IN CHUNK!");
            return None
        };

        // Step 2: Loop over all rates within the search space established in
        // the previous step, to find the rate that maximises the count of flanks
        // that are spaced approximately consistent with this rate.
        let mut best: Option<(i32, i32, i32, usize, usize)> = None;
        for rate in min..max {
            // Calculate 10% tolerance range around given rate
            fn tol_range(offset: usize, rate: usize) -> RangeInclusive<usize> {
                let tol = rate / 10; // TODO may use div_ceil here...
                offset + rate - tol ..= offset + rate + tol
            }

            let mut count_1hz: usize = 0;
            let mut count_nhz: usize = 0;
            let mut q_sum_1hz = 0;
            let mut q_sum_nhz = 0;
            let mut delta_1hz = 0;
            let mut delta_nhz = 0;

            for window in self.flanks.windows(8) {
                // Only consider pairs of positive flanks with one between
                // TODO test more of them
                if window[0].level > 0 && window[1].level < 0 {
                    let tol_range_nhz = tol_range(window[0].offset, rate);
                    let tol_range_1hz = tol_range(window[0].offset, rate * self.marker_freq);
        
                    if window[2].level > 0 && tol_range_nhz.contains(&window[2].offset) {
                        q_sum_nhz += window[0].level * i32::from(count_nhz == 0);
                        q_sum_nhz += window[2].level;
                        delta_nhz += window[2].offset - window[0].offset;
                        count_nhz += 1;
                    }
                    
                    let mut max_q = window[0].level / 4;
                    for n in 2..window.len() {
                        if window[n].level > max_q * 2 && tol_range_1hz.contains(&window[n].offset) {
                            q_sum_1hz += window[0].level * i32::from(count_1hz == 0);
                            q_sum_1hz += window[n].level;
                            delta_1hz += window[n].offset - window[0].offset;
                            count_1hz += 1;
                        } else {
                            max_q = cmp::max(max_q, window[n].level);
                        }
                    }
                }
            }


/*
    New search routine: scan over significant window size...
    If found a hit: only accept it if level is larger than any of the intermediate level's

    nhz is special: can *only* be +-+
    ..already gotten in pass 1

    pass 2: search how many of these work with n-multiples
    (perhaps restrict search range to within <n multiple???)
*/


            // Total count (optional: may add unequal weights here - doesn't seem to matter)
            let fitness = q_sum_1hz + q_sum_nhz;

            if best.is_some_and(|(best, ..)| best >= fitness ) {
                continue
            }
            let q_avg_nhz = q_sum_nhz / (i32::from_usize(count_nhz).unwrap() + 1);
            let q_avg_1hz = q_sum_1hz / (i32::from_usize(count_1hz).unwrap() + 1);

            let rrate = if count_1hz > 0 && count_nhz > 0 {
                let rrate_1hz = delta_1hz / count_1hz;
                let rrate_nhz = delta_nhz / count_nhz * self.marker_freq;
                usize::midpoint(rrate_1hz, rrate_nhz)
            } else { rate };

            best = Some((fitness, q_avg_nhz, q_avg_1hz, rate, rrate));
        }

        let best = best?;
        log::debug!(">> Best rate estimate: {} {:5} {:5} {:5} {:5} {:5} {:5}",
        if self.log_active.is_some() { '*' } else { ' ' },
        best.0,
        best.1, best.2, best.3, best.3 * self.marker_freq, best.4);

        // FIXME new addition -- think more about this
        // is there a better way to bound rate estimate search or something?
        if best.0 < 1000 || best.4 > 1000 {
            log::debug!(">> BAD rate estimate -> discarding.");
            return None
        }

        // HACK:
        if best.2 == 0 {
            Some(FlankParam {
                rate: RateEst::from_sps(best.3),
                avg_second_level: best.1,
                avg_marker_level: best.1,
                count: 0
            })
        } else {
            Some(FlankParam {
                rate: RateEst::from_sps(best.4),
                avg_second_level: best.2,
                avg_marker_level: best.1,
                count: 0 //best.0 // TODO put actual count in here???
            })
        }
    }
}
