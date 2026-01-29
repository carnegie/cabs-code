#![warn(clippy::pedantic)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_possible_truncation)]

use num_traits::cast::FromPrimitive;

use super::FlankPicks;
use super::FlankParam;
use super::{PulseGroup, PulseWeight, Pulse, PulsePicks};
use super::Flank;

use crate::meta::Clock;
use std::cmp::Ordering;
use crate::util::{reset_vec, clear_vec};
use std::mem::swap;

use crate::meta::MinuteMarkStyle;

// ==================

/*// Helper: calculate sample rate from a number of samples and a number of
// time intervals (typically seconds).
fn rounded_rate(samples: usize, intervals: usize) -> usize {
    (dividend + divisor / 2) / divisor
}

// Helper: Calculate the best (rounded) fit of whole intervals inside a given gap
// width assuming a given interval rate. Returns the number of fits and the absolute
// deviation.
fn rounded_gap_fit(width: usize, rate: usize) -> (usize, usize) {
    let (mut div, mut rem) = (width / rate, width % rate);
    if rem * 2 > spm { // integer rounding (TODO make better!!!)
        div += 1; rem = spm - rem; // rem guaranteed positive
    }
    (div, rem)
}*/

// ==================
const INTERVALS: usize = 3;
const SETBACK: usize = 1;

// internal helper type to collect info about gaps between continuos pulse groups
struct Gap {
    position: std::ops::Range<usize>,
    fill_count: usize,
    abs_remainder: f64
}

impl Gap {
    /// Determine gap parameters from surrounding groups
    fn from_groups(lhs: &PulseGroup, rhs: &PulseGroup, lhs_marks: &[Pulse], rhs_marks: &[Pulse]) -> Gap {
        const TOTAL_INTERVALS: usize = 2 * INTERVALS;

        let gap_start = lhs.end(lhs_marks).offset;
        let gap_end = rhs.start(rhs_marks).offset;
        assert!(gap_start <= gap_end); // sort array and remove overlaps before running merge!
        // TODO equals case may be special???

        //let gap_width = gap_end - gap_start;

        // new calc:
        let lhs_samples = lhs.end_samples(lhs_marks, INTERVALS);
        let rhs_samples = rhs.start_samples(rhs_marks, INTERVALS);
        let (lhs_samples, lhs_pos) = lhs_samples.unwrap();
        let (rhs_samples, rhs_pos) = rhs_samples.unwrap();

        let samples = lhs_samples + rhs_samples;
        let rate = (10 * samples + TOTAL_INTERVALS / 2) / TOTAL_INTERVALS;

        let ext_gap_width = rhs_pos - lhs_pos;
        // TODO do this in integer arithmetic:
        let temp = ext_gap_width as f64 / (rate as f64 / 10.0);
        let ext_fill_count = usize::from_f64(temp.round()).unwrap();
        let abs_remainder = (temp - ext_fill_count as f64).abs();
        let fill_count = ext_fill_count - SETBACK * 2;
        // TODO assert that fill_count >= 1 ???

        Gap {
            position: gap_start .. gap_end,
            fill_count,
            abs_remainder
        }
    }


    fn fill_rate(&self) -> f64 {
        let width = self.position.end - self.position.start;
        width as f64 / self.fill_count as f64
    }
}


// ==========================================================
use std::io::Write;


pub struct PulsePicker<'a> {
    pulses: Vec<Pulse>,
    groups: Vec<PulseGroup>,

    pulse_picks_log: Option<&'a mut dyn Write>, // may have multiple logs for different stages?
    phase_log: Option<&'a mut dyn Write>,
    log_active: Option<usize>,

    merged_pulses: Vec<Pulse>,
    merged_groups: Vec<PulseGroup>,

    temp: Vec<(usize, Option<usize>)>,

    second_flanks: Vec<bool>,
    marker_flanks: Vec<bool>,

    seconds_per_pulse: usize,
    //minute_mark_style: MinuteMarkStyle,
    // number of hour marker cycles per regular pulse cycle
    // (normally 5, 10 for TCC, but may be different elsewhere?)
    marker_freq: usize,

    minute_mark_scanner: MinuteMarkScanner
}

impl<'a> PulsePicker<'a> {
    #[must_use] pub fn new(clock: &Clock) -> Self {
        Self {
            pulses: Vec::new(),
            groups: Vec::new(),
            pulse_picks_log: None,
            phase_log: None,
            log_active: None,
            temp: Vec::new(),
            merged_pulses: Vec::new(),
            merged_groups: Vec::new(),
            second_flanks: Vec::new(),
            marker_flanks: Vec::new(),
            seconds_per_pulse: clock.seconds_per_pulse(),
//            minute_mark_style: clock.minute_mark_style(),
            marker_freq: clock.seconds_per_pulse() * 5, // TODO calculate
            minute_mark_scanner: MinuteMarkScanner::new(clock.minute_mark_style())
        }
    }

    // minute_pulse_style
    // hour_mark_period
    // hour_mark_count
    // default_early_minutes_count
    // sec_pulse_period
    // seconds_per_sec_pulse

    // something clearer such as:
    // samples_per_second_pulse
    // seconds_per_second_pulse
    // samples_per_marker_cycle
    // seconds_per_second_pulse seconds_per_pulse
    // samples_per_second_pulse second_pulse_period
    // samples_per_marker_pulse marker_pulse_period


    /// Set an output writer to log plottable pulse pick diagnostics.
    pub fn log_pulse_picks(&mut self, pulse_picks_log: &'a mut dyn Write) {
        self.pulse_picks_log = Some(pulse_picks_log);
    }

    /// Set an output writer to log plottable phase pick diagnostics.
    pub fn log_phase(&mut self, phase_log: &'a mut dyn Write) {
        self.phase_log = Some(phase_log);
    }

    /// Toggle on or off the logging of pulse and phase pick diagnostics.
    pub fn set_log_status(&mut self, log_active: Option<usize>) {
        self.log_active = log_active;
    }

    // Remove very short groups and groups that overlap.
    fn prune_groups(&mut self) {
        let pulses = &self.pulses;
        //let len_before = self.groups.len();

        // Step 1: Sort groups in place by their starting pulse offsets.
        self.groups.sort_by( |lhs, rhs| {
            let lhs_start = lhs.start(pulses).offset;
            let rhs_start = rhs.start(pulses).offset;
            lhs_start.cmp(&rhs_start)
        });

        // TODO MAY NOT BE NECESSARY
        // removal of very short groups may need to happen in separate step (if necessary at all)
        self.groups.retain(|this| {
            this.interval_count() > 4 // something like this
        });

        self.groups.dedup_by(|this, prev| {
            // decide whether next should be removed based on next and prev

            let prev_end = prev.end(pulses).offset;
            let this_start = this.start(pulses).offset;
            if this_start < prev_end {
                // overlap detected

                // if there is an overlap detected, keep the "better" of the two groups:
                match prev.flank_count(pulses).cmp(&this.flank_count(pulses)) {
                    Ordering::Less => {
                        // `prev` shorter than `this` => remove `prev`
                        *prev = this.clone();
                        return true
                    },
                    Ordering::Greater => {
                        // `this` shorther than `prev` => remove 'this`
                        return true
                    },
                    Ordering::Equal => {
                        // length tie => compare rate variance next
                        let prev_variance = prev.rate_variance(pulses);
                        let this_variance = this.rate_variance(pulses);
                        if prev_variance < this_variance {
                            // prev was as good or better than this => remove `this`
                            return true
                        }
                        // this is better than prev => remove `prev`
                        *prev = this.clone();
                        return true
                    }
                }
            }
            false
        });

        self.consistency_check();
    }


    fn consistency_check(&self) {
        let pulses = &self.pulses;
        for window in self.groups.windows(2) {
            let prev_end = window[0].end(pulses).offset;
            let next_start = window[1].start(pulses).offset;
            assert!(prev_end <= next_start, "Pulse groups overlapping or out of order.");
        }
    }


// ------- END PRUNING -------------------------------------------------------


    /// Create fill-ins if appropriate for gaps between adjacent groups
    // This one important:
    #[allow(clippy::too_many_lines)]
    fn merge_groups(&mut self, flank_picks: &FlankPicks, mode: bool) {
        fn offset_n_cycles_later(offset: usize, rate: f64, n: usize) -> usize {
            let delta = f64::from_usize(n).unwrap() * rate;
            offset + usize::from_f64(delta.round()).unwrap()
        }

        // test if two adjacent groups can be merged producing a Gap
        fn test_merge(lhs: &PulseGroup, rhs: &PulseGroup, lhs_marks: &[Pulse], rhs_marks: &[Pulse]) -> Option<Gap> {
            // calculate modifier based on lhs/rhs phase information
            fn adjust(lhs_count: usize, lhs_phase: usize, fill_count: usize, rhs_phase: usize) -> Option<(usize, usize)> {
                let pre_phase = (lhs_count + fill_count + rhs_phase) % 60;
                let adjusted = if pre_phase < lhs_phase {
                    let diff = lhs_phase - pre_phase;
                    if diff > 30 {
                        if fill_count >= 60 - diff {
                            Some((fill_count + diff - 60, 60 - diff))
                        } else {
                            None
                        }
                    } else {
                        Some((fill_count + diff, diff))
                    }
                } else {
                    let diff = pre_phase - lhs_phase;
                    if diff > 30 {
                        Some((fill_count + 60 - diff, 60 - diff))
                    } else if fill_count >= diff {
                        Some((fill_count - diff, diff))
                    } else {
                        None
                    }
                };
                if let Some((adj_fill_count, abs_adj)) = adjusted {
                    assert_eq!(fill_count.abs_diff(adj_fill_count), abs_adj);
                }
                adjusted
            }

            // TODO the marker check could be moved one level up and turned into assert here
            if lhs.is_marker() != rhs.is_marker() {
                // only merge similar groups, keep second and marker groups separate
                return None
            }
            let mut gap = Gap::from_groups(lhs, rhs, lhs_marks, rhs_marks);

            if let (Some(lhs_phase), Some(rhs_phase)) = (lhs.phase(), rhs.phase()) {
                let lhs_count = lhs.interval_count();

                let adjusted = adjust(lhs_count, lhs_phase, gap.fill_count, rhs_phase); // FIXME testing!
                if let Some((adj_fill_count, abs_adj)) = adjusted {
                    if abs_adj > 0 && adj_fill_count / abs_adj < 50 {
                        return None   // NEW 2025-01-09 percentage wise cutoff: number of adjusted seconds shall not exceed 2% of total number of infilled seconds
                    }
                    if abs_adj > 11 || adj_fill_count > 620 { // ~10 minutes maximum gap fill
                        return None
                    }
                    gap.fill_count = adj_fill_count;
                } else {
                    //println!("        -> NO merge");
                    return None
                }
            } else {
                //println!("TEST_merge: {position:08} {:3} {:4.2}", gap.fill_count, gap.abs_remainder);
                // CRITICAL TEST:
                // TODO: MAKE THESE THRESHOLDS CONSTANTS:
                // raising abs_remainder threshold from 0.1 to 0.125 (1/8) [optional..]
                if gap.abs_remainder > 0.125 || gap.fill_count > 10 {
                    return None
                }    
            }

            Some(gap)
        }

        // START OF MERGE OUTER FUNCTION

        let samples = flank_picks.chunk.samples;


        // reset work buffers
        self.merged_pulses.clear();
        let merged_pulses = &mut self.merged_pulses;
        self.merged_groups.clear();
        let merged_groups = &mut self.merged_groups;
        let mut output_group: Option<PulseGroup> = None;
        let pulses = &self.pulses;

        let mut skipped_markers = 0;

        // loop over all groups
        for rhs_group in &self.groups {
            if rhs_group.is_marker() {
                // skip over marker
                skipped_markers += rhs_group.pulse_count();
                continue
            }
            // NEW 2025-01-02
            if mode && rhs_group.phase().is_none() {
                // skip over groups without phase information
                continue
            }

            if let Some(lhs_group) = output_group {
                // test if rhs and lhs groups can be merged
                if let Some(gap) = test_merge(&lhs_group, rhs_group, merged_pulses, pulses) {
                    if gap.fill_count > 0 {
                        // fill in interpolated seconds
                        let rate = gap.fill_rate();
                        for n in 1..gap.fill_count { // TODO adjust for multi-seconds
                            let offset = offset_n_cycles_later(gap.position.start, rate, n);
                            let rate = 100; // TODO
                            // HACK whole integral stuff needs some renames etc
//                            let weight = if skipping_over_marker {
                            let weight = if skipped_markers > 50*5 {
                                    None
                            } else {
                                PulseWeight::try_new(samples, offset, rate)
                            }; // TODO may also put marker flag inside Pulse?
                            merged_pulses.push(Pulse::new(offset, None, weight));
                        }
                        let rhs_marks = rhs_group.pulses(pulses);
                        merged_pulses.extend_from_slice(rhs_marks);
                        output_group = Some(lhs_group.extend(merged_pulses.len(), merged_pulses));
                    } else {
                        //println!("SPECIAL 0 infill merge!!");

                        // TODO THIS CASE IS NOT HANDLED PROPERLY YET:

                        // special case of tiny gap
                        // may have subcases?!   0+min..  1+
                        let rhs_marks = rhs_group.pulses(&self.pulses);
                        // and perhaps fudge last preceding pulse???
                        merged_pulses.extend_from_slice(&rhs_marks[1..]); // skip 1st pulse?

                        output_group = Some(lhs_group.extend(merged_pulses.len(), merged_pulses));
                    }
                } else {
                    // merge not possible, push current output group out and reset
                    merged_groups.push(lhs_group);
                    output_group = None;
                }
                skipped_markers = 0; // TODO review if this is correct here
            }

            if output_group.is_none() {
                // no merge has happened. start a new output_group by copying the rhs into it
                let start = merged_pulses.len();
                let pulses = rhs_group.pulses(&self.pulses);
                merged_pulses.extend_from_slice(pulses);
                let mut temp = PulseGroup::new(start..merged_pulses.len(), rhs_group.is_marker(), merged_pulses);
                temp.set_phase(rhs_group.phase()); // FIXME copy the phase from rhs group to get started
                output_group = Some(temp);
            }
        }
        // the last group needs to be pushed out manually
        if let Some(lhs_group) = output_group {
            merged_groups.push(lhs_group);
        }

        // ---- phase 2: post-processing ----
        // swap main and temporary buffers
        swap(&mut self.pulses, &mut self.merged_pulses);
        swap(&mut self.groups, &mut self.merged_groups);
    }


    fn plot_minute_marks(&mut self) {
        fn plot_minutes(w: &mut dyn Write, mark: MinuteMarkStyle, offset: usize, pulses: &[Pulse], phase: usize) {
            let start_phase = (60 - phase) % 60;

            for i in 0..pulses.len() {
                let position = pulses[i].offset + offset;
                let phase = (i + start_phase) % 60;

                write!(w, "{position:8} {phase:2}").unwrap();
                // TODO better handle filter delay
                if i > 1 && i + super::delay(mark) < pulses.len() {
                    let window = &pulses[i - 1 ..];
                    let weight = window[super::delay(mark)].weight;
                    let filtered = super::filter(mark, window);
                    if let (Some(weight), Some(filtered)) = (weight, filtered) {
                        let PulseWeight {pos_weight, neg_weight} = weight;
                        write!(w, " {pos_weight:6} {neg_weight:6} {:6} {:6}", filtered.0, filtered.1).unwrap();
                    }
                }
                writeln!(w).unwrap();
            }
            writeln!(w).unwrap();
        }

        let mark = self.minute_mark_scanner.style;
        if let Some(offset) = self.log_active
            && let Some(ref mut w) = self.phase_log {
                for group in &self.groups {
                    if group.is_marker() { continue }
                    let pulses = group.pulses(&self.pulses);
                    if let Some(phase) = group.phase() {
                        plot_minutes(w, mark, offset, pulses, phase);
                    }
                }
            }
    }


        // Marks up all groups with phase information:
    // experimental, just for feasibility study [REALLY?]
    fn scan_for_minute_marks(&mut self) {
        // scan over all groups to estimate phase within each group:
        for group in &mut self.groups {
            if !group.is_marker() {  // only do this for 1Hz groups
                let pulses = group.pulses(&self.pulses);
                let phase = self.minute_mark_scanner.find_phase(pulses);
                group.set_phase(phase);
            }
        }
    }



    // THIS IS THE MAIN ESTIMATOR ROUTINE!!!
    pub fn pick<'b>(&'b mut self, flanks: &'b FlankPicks<'b>) -> PulsePicks<'b> {
        self.clear();
        if let Some(fit) = flanks.fit {
            log::debug!("Inital rate: {:?}", fit.rate);

            self.fit_groups(flanks, &fit);

            if true {   // DEBUG
                self.prune_groups();


                //self.merge_groups(flanks, false); // NEW!!!
                self.scan_for_minute_marks();


                // TODO repeat the following steps iteratively?

                self.merge_groups(flanks, true);
                self.plot_minute_marks();

                //self.scan_for_minute_marks();
                //self.plot_minute_marks();
            }
        }

        let picks = PulsePicks {
            chunk: flanks.chunk,
            pulses: &self.pulses,
            groups: &self.groups,
        };
        // TODO this is for logging final picks, may add stuff for intermediate steps

        if let Some(offset) = self.log_active
            && let Some(ref mut w) = self.pulse_picks_log {
                let _ = picks.dump(w, offset);
            }

        picks
    }



    // only using integers:
    fn fill_in(temp: &mut Vec<(usize, Option<usize>)>, f0: usize, f1: usize, count: usize) {
        assert!(f1 > f0 && count > 0);
        let delta = f1 - f0;
        for i in 1..count {
            let pred = f0 + i * delta / count;
            temp.push((pred, None));
        }
    }


    fn clear(&mut self) {
        self.groups.clear();
        self.merged_pulses.clear();
        self.temp.clear();
        self.pulses.clear();
    }

    // <<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<<

    // Internal: update used_flank work buffer
    fn flag_used_flanks(used_flanks: &mut [bool], temp: &[(usize, Option<usize>)]) {
        for (_, flank) in temp {
            if let Some(flank) = flank {
                used_flanks[*flank] = true;
            }
        }
    }


    // This is the primary fitter algorithm:
    fn fit_groups(&mut self, flank_picks: &FlankPicks, param: &FlankParam) {
        log::debug!("Fit groups: {param:?}");
        let flanks = flank_picks.flanks;


        // --- start of main function section ---

        let new_len = flanks.len();
        let marker_flanks = reset_vec(&mut self.marker_flanks, new_len);
        let second_flanks = reset_vec(&mut self.second_flanks, new_len);
        let groups = clear_vec(&mut self.groups);
        let pulses = clear_vec(&mut self.pulses);

        let buf = &mut self.temp;

        let mut iter = flanks.iter().enumerate();

        while let Some(this) = iter.next() {

            // attempt to fit marker pulses first
            if !marker_flanks[this.0] {
                // TODO update!!
                let marker_period = self.marker_freq;
                let mut fitter = PulseFitter::marker_fitter(param, marker_period);

                if fitter.check_level(this.1) && fitter.try_fit(this, &iter, buf, marker_flanks, second_flanks) {
                                    let start = 0; // = verify_fit(&self.temp_marks, &mut fitter, flanks);
                                    if start > 0 {
                                        // do nothing for now? TODO match 1Hz use case?
                                    }
                
                                    //assert!(Pulse::consistency_check_slice(&self.temp_marks));
                
                                    let temp = &buf[start..];
                                    if temp.len() >= fitter.min_marks_in_group {
                                        Self::flag_used_flanks(marker_flanks, temp);
                                        groups.push(Self::insert_group(1, pulses, temp, true, flank_picks));
                                    }
                                }
            }

            // fit second pulses
            if !second_flanks[this.0] {
                let mut fitter = PulseFitter::second_fitter(param);

                if fitter.check_level(this.1) && fitter.try_fit(this, &iter, buf, second_flanks, marker_flanks) {
                    let start= fitter.verify_fit(buf, flanks);

                    let temp = &buf[start..];
                    if temp.len() >= fitter.min_marks_in_group {
                        Self::flag_used_flanks(second_flanks, temp);
                        groups.push(Self::insert_group(self.seconds_per_pulse, pulses, temp, false, flank_picks));
                    }
                }
            }
        }
    }

    // =================================== END BUILD GROUPS ============================



    // Insert a group using pulses stored in the temp_marks vector
    fn insert_group(seconds_per_pulse: usize, pulses: &mut Vec<Pulse>, temp: &[(usize, Option<usize>)], is_marker: bool, flank_picks: &FlankPicks) -> PulseGroup {
        let flanks = flank_picks.flanks;
        let samples = flank_picks.chunk.samples;

        assert!(!temp.is_empty());
        // append temp_marks to pulses and make new group point to appended range
        let start = pulses.len();
        let mut prev_offset = None;
        for &(offset, flank) in temp {
            let rise = flank.map(|i| flanks[i]);

            // Insert optional filler seconds between previous and current pulse:
            if let Some(prev_offset) = prev_offset {
                // TODO insert filler(s) for multi-seconds
                let delta = offset - prev_offset;
                for n in 1 .. seconds_per_pulse {
                    let insert_offset = prev_offset + delta * n / seconds_per_pulse;
                    let rate = 100;
                    let weight = PulseWeight::try_new(samples, insert_offset, rate);
                    pulses.push(Pulse::new(insert_offset, None, weight));
                }
            }
            prev_offset = Some(offset);

            let rate = 100; // TODO
            let weight = PulseWeight::try_new(samples, offset, rate);
            pulses.push(Pulse::new(offset, rise, weight));
        }
        let range = start..pulses.len();
        PulseGroup::new(range, is_marker, pulses)
    }
}



// ======================

/// Pulse fitting parameters
#[derive(Clone, Copy)]
pub struct PulseFitter {
    pub rate: f64,
    pub tolerance: f64,
    pub min_tolerance: f64,
    pub level: f64,
    pub max_misfits: usize,
    pub min_marks_in_group: usize,
    pub fit_count: usize,
    //
}

impl PulseFitter {
    // tolerance value for fit
    const MAX_TOL: f64 = 0.2; // at 20% and 2 allowed misfits, 4 waves of 5Hz signal wil be matched as a second
    //const MAX_TOL: f64 = 0.3; // at 20% and 2 allowed misfits, 4 waves of 5Hz signal wil be matched as a second
    const MIN_TOL: f64 = 0.1; // once frequency converges, no more than 10% tolerance seems needed
                                // may also insert rate dampening ratio
    //const CONV_RATE: f64 = 0.8; // filter constant for rate and tolerance adjustments
    //const CONV_RATE: f64 = 0.85; // filter constant for rate and tolerance adjustments
    //const RATE_CONV: f64 = 0.8;
    const LEVEL_CONV: f64 = 0.8; // still needed?

    const MAX_TICKS: usize = 4; // what's this again??? -- should that test be based on same params?

    //const CUTOFF_LEVEL_FACT: f64 = 0.25;
    const CUTOFF_LEVEL_FACT: f64 = 0.2;
    //const CUTOFF_LEVEL_FACT: f64 = 0.5;



    #[must_use] pub fn second_fitter(param: &FlankParam) -> Self {
        //println!("FLANK PARAM (second): {param:?}");
        Self {
            rate: f64::from(param.rate.sps::<u32>()),
            tolerance: Self::MAX_TOL,
            min_tolerance: Self::MIN_TOL,
            level: f64::from(param.avg_second_level),
            max_misfits: 2, // allow for two misfits between pulses
            // TODO could we allow for more misfits IF those misfits have smaller amplitude?
            min_marks_in_group: 5, // or fits?
            fit_count: 0
        }
    }


    #[must_use] pub fn marker_fitter(param: &FlankParam, marker_period: usize) -> Self {
        //println!("FLANK PARAM (marker): {param:?}");
        Self {
            rate: f64::from(param.rate.sps::<u32>()) / f64::from_usize(marker_period).unwrap(),
            tolerance: Self::MAX_TOL * marker_period as f64, // huh? why so big?
            min_tolerance: Self::MIN_TOL * marker_period as f64,
            level: f64::from(param.avg_marker_level),
            max_misfits: 0, // allow no misfits
            min_marks_in_group: 10, // or fits?
            fit_count: 0
        }
    } 



    // Better explain this function!
    fn try_fit<'a, I>(&mut self, this: (usize, &'a Flank), iter: &I,
        buf: &mut Vec<(usize, Option<usize>)>, used_this: &[bool], used_other: &[bool]) -> bool
    where I: Iterator<Item = (usize, &'a Flank)> + Clone
    {
        let ini_rate = self.rate;

        let iter = iter.clone();
        let mut lhs = this;
        // clear work buffer
        buf.clear();

        let mut misfits = 0;
        for rhs in iter {
            // EXPERIMENT MON: RE-ENABLED BREAK ON USE THIS
            if used_other[rhs.0] || used_this[rhs.0] { break }
            // OPTIONAL EXPERIMENTAL FEATURE!!!
            // NEW: skip used-test for first few fits? ...hmm maybe not...
            if self.fit_count > 4 && used_this[rhs.0] { break } // FIXME redundant?!
            if rhs.1.level <= 0 { continue } // skip negative flanks and don't count them as misfits

            if self.check_level(rhs.1) {
                assert!(rhs.1.offset > lhs.1.offset);
                let delta = rhs.1.offset - lhs.1.offset;
                if let Some(count) = self.test(delta) {
                    // Found one or more matching pulses.
                    // Push LHS pulse first if this is the first pulse in the group:
                    if buf.is_empty() {
                        buf.push((lhs.1.offset, Some(lhs.0)));
                    }
                    // Push any filler pulses if it is a multi-interval gap:
                    PulsePicker::fill_in(buf, lhs.1.offset, rhs.1.offset, count);
                    // Push the matched RHS pulse:
                    buf.push((rhs.1.offset, Some(rhs.0)));
                    // Update parameters, LHS, and misfit counter:
                    self.update(delta as f64 / count as f64, rhs.1.level);

                    // NEW rate drift limiter: 2025-08-29
                    if (self.rate - ini_rate).abs() > 0.5 * ini_rate {
                        log::warn!("WARNING rate drift limiter exceeds...");
                        //break
                    }

                    lhs = rhs;
                    misfits = 0;
                } else {
                    if misfits >= self.max_misfits {
                        break
                    }
                    misfits += 1;
                }
            }
        }
        !buf.is_empty()
    }


    // Re-run over a fitted group in reverse -- may remove some bad fits in front
    // TODO would be cool if it could also extend group in front???
    fn verify_fit(&mut self, buf: &[(usize, Option<usize>)], flanks: &[Flank]) -> usize {
        let mut iter = buf.iter().rev().enumerate().peekable();
        while let Some((i, rhs)) = iter.next() {
            if let Some((_, lhs)) = iter.peek() {
                assert!(rhs.0 > lhs.0);
                let delta = rhs.0 - lhs.0;                    
                if let Some(count) = self.test(delta)
                    && count == 1 {
                        // all ok for this pulse, update rate if matched flank
                        if let Some(flank) = lhs.1 {
                            self.update(delta as f64, flanks[flank].level);
                        }
                        continue
                    }
                // if we got here, there was no match
                return i
            }
        }
        0
    }



    #[must_use] pub fn check_level(&self, flank: &Flank) -> bool {
        let level = f64::from(flank.level);
        level > self.level * Self::CUTOFF_LEVEL_FACT
    }


    // new: decrease convergence rate:
    // 0.8 0.4 0.2 0.1 <- as a table indexed via fit_count???

    // call this whenever a fit got accepted
    pub fn update(&mut self, rate: f64, level: i32) {
        fn get_beta(count: usize) -> f64 {
            const CONV: [f64; 3] = [0.5, 0.7, 0.8];
            let index = std::cmp::min(count, 2);
            CONV[index]
        }

        // 0.5 0.7 0.8
        // 0.8 0.4 0.2 0.1
        // 0.2 0.6 0.8 0.9

        let level = f64::from(level).min(self.level * 1.5); // limit to reduce influence of outliers (minute marks!)

        // NEW:
        let beta = get_beta(self.fit_count);
        self.rate = self.rate * beta + rate * (1.0 - beta);
        self.level = self.level * beta + level * (1.0 - beta);

        self.tolerance = self.tolerance * Self::LEVEL_CONV + self.min_tolerance * (1.0 - Self::LEVEL_CONV);
        self.fit_count += 1;
    }

    // returns how many intervals fit within a given number of samples
    #[must_use] pub fn test(&self, delta: usize) -> Option<usize> {
        let ticks = delta as f64 / self.rate;
        let ticks_int = usize::from_f64(ticks.round()).unwrap();
        let ticks_rem = (ticks - ticks_int as f64).abs();
        if ticks_int == 0 || ticks_int > Self::MAX_TICKS || ticks_rem > self.tolerance {
            return None;
        }
        Some(ticks_int)
    }







}


// =======================================

pub struct MinuteMarkScanner {
    style: MinuteMarkStyle,
    buf: Vec<Option<i32>>
}

impl MinuteMarkScanner {
    fn new(style: MinuteMarkStyle) -> MinuteMarkScanner {
        MinuteMarkScanner {
            style,
            buf: Vec::new()
        }
    }

    fn find_phase(&mut self, pulses: &[Pulse]) -> Option<usize> {
        self.buf.clear();

        //let mut weight_sum = 0;
        //let mut weight_count = 0;
        self.buf.push(None); // to sync //????
        for i in 0 .. pulses.len() {
            let weight = super::filter(self.style, &pulses[i ..]);
            let weight = weight.map(|w| std::cmp::max(w.0, w.1));
            self.buf.push(weight);
            /*if let Some(weight) = weight {
                weight_sum += weight;
                weight_count += 1;
            }*/
        }

//            let _avg_weight = weight_sum / weight_count; // perhaps add rounding or ceil?
        //println!("PHASE STAT: {avg_weight:6} {weight_count:4}");

        let mut max = (0, -10000, 0, 0); // FIXME start value
        for phase in 0..60 {
            let mut sum_filtered_weight = 0;
            let mut marker_count = 0;

            let mut nonfit_sum = 0;
            let mut nonfit_count = 0;

            for (x, &filtered_weight) in self.buf.iter().enumerate() {
                if let Some(weight) = filtered_weight {
                    if x % 60 == phase {
                        sum_filtered_weight += weight;
                        marker_count += 1;
                    } else {
                        nonfit_sum += weight;
                        nonfit_count += 1;
                    }
                } // TODO sub all others?
            }

            if nonfit_count == 0 || marker_count == 0 {
                return None
            }

            let nonfit_avg = nonfit_sum / nonfit_count; // if latter > 0 !! FIXME !!

            //let overall_fitness = (sum_filtered_weight * nonfit_count) / (nonfit_sum * marker_count);
            let overall_fitness = sum_filtered_weight;

            let shift = 60 - super::delay(self.style);
            if max.1 < overall_fitness {  // is q_n even needed? should be same in all runs?!
                max.0 = (phase + shift) % 60; // filter length!?!!
                max.1 = overall_fitness;
                max.2 = marker_count;
                max.3 = nonfit_avg;
            }
            /*if max.1 < sum_filtered_weight {  // is q_n even needed? should be same in all runs?!
                max.0 = phase;
                max.1 = sum_filtered_weight;
                max.2 = marker_count;
                max.3 = nonfit_avg;
            }*/
        }

        Some(max.0)// FIXME
/*
        // HMM:
        let avg_peak = if max.2 > 0 { max.1 / max.2 } else { 0 };


        //let fitness = if second_to_max > 0 {
        //    max.1 as f64 / second_to_max as f64
        //} else { 0.0 };
        let fitness = 2.0; // HACK FIXME
        let fitness2 = f64::from(avg_peak) / f64::from(max.3).abs();
        let ok = /*second_to_max > 0 &&*/ fitness2 > 3.0 && fitness > 1.5;
        let ok = max.2 > 0;
        //let okok = ["--", "OK"][usize::from(ok)];
        //println!("PHASE INFO: {:02} {:6} {:6} {:4} [{avg_weight:6} {weight_count:6}] {:5.1} {:5.1} {okok}",
        //    max.0, avg_peak, max.3, max.2, fitness2, fitness);
        // Adjust for integral_neg effect: // EXPERIMENTAL!!!!
        /*if max.2 > max.3 / 2 { // didn't really work well...(?)
            max.0 = (max.0 - 1) % 60;
        }*/
        if ok {
            Some(max.0) // phase adjustment?! -- return the count!!
        } else {
            None
        }
*/
}



}
