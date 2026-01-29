//! Functionality for identifying and classifying minutes from detected pulse groups.

use std::io::Write;
use std::io;

use crate::meta::Clock;
use super::{Pulse, PulsePicks};

use super::Stamp;
use super::{Minute, MinutePicks};
use crate::chunk::Chunk;
use super::MinuteStamper;

// TODO: move all constants into param module

/// Threshold parameter for detection of the 4-second hour/day markers.
/// 
/// The detection routine inside `MinutePicker::proc` estimates harmonic coefficients
/// at 1-second and 4-second periods of the preliminarily resampled time signal within
/// a minute under investigation; it then uses the amplitude ratio between the 1-second
/// and 4-second coefficients to test for the presence of a significant 4-second harmonic
/// signal with the always more-or-less present 1-second signal as a reference amplitude.
/// 
/// Through trial and error the following range was found to be useful:
/// 
/// Thresholds between 1.0 and 4.0 seem highly useful with relatively little difference
/// between them. At 1.0 there are few false positives and practically never a false negative.
/// At 4.0 the number of false positives is slightly reduced with no obvious rise in false negatives.
/// At 8.0 and above, there's an unacceptable rise of false negatives.
/// 
/// 4.0 seems to be a good value - perhaps a little higher could be tested.
/// For subsequent analysis steps, false positives seem more damaging than false negatives.
const _THRESHOLD_1_TO_4_SECOND_AMPLITUDE_RATIO: f64 = 4.0; // formerly 1.0

// TODO alternative: instead of using a threshold to turn this ratio into a bit,
// could simply store that ratio in the stamp and then determine avergates etc later
// during span-time fitting procedure.



/// Reusable buffer for picking minutes from pulses.
pub struct MinutePicker<'a> {
    minutes: Vec<Minute>,
    groups: Vec<std::ops::Range<usize>>,

    minute_picks_log: Option<&'a mut dyn Write>,   // set for plotting
    display_scale: f64,   // for plotting only
    log_active: Option<usize>,
    // Flag to ignore BCD time stamps even if present; useful for testing.
    disable_bcd: bool,

    // resampling buffer:
    offset: usize,          // offset from position! FIXME update for this to be true!

    stamper: MinuteStamper
}



impl<'a> MinutePicker<'a> {
    pub fn new(clock: &Clock) -> Self {
        Self {
            minutes: Vec::new(),
            groups: Vec::new(),

            minute_picks_log: None,
            display_scale: 1.0, // FIXME what's this?
            log_active: None,
            offset: 0,    // FIXME needed?

            disable_bcd: false,

            stamper: MinuteStamper::new(clock)
        }
    }


    /// Set output for writing optional plottable diagnostics.
    pub fn log_minute_picks(&mut self, minute_picks_log: &'a mut dyn Write) {
        self.minute_picks_log = Some(minute_picks_log);
    }

    /// Enable or disable optional plottable diagnostics.
    /// Helpful for writing diagnostics only for a subset of data.
    pub fn set_log_status(&mut self, log_active: Option<usize>) {
        self.log_active = log_active;
    }

    /// Set whether BCD time stamps shall be ignored for testing purposes.
    /// By default BCD time stamps, if present, will not be ignored.
    pub fn disable_bcd(&mut self, disable_bcd: bool) {
        self.disable_bcd = disable_bcd;
    }


    // TODO decent function name:
    fn proc(&mut self, count_marker: usize, offset: usize, x_scale: f64) -> Stamp {
        //let resampled = &self.resampled[..];
        //let clock = &self.clock_model;

        let (stamp, median) = self.stamper.proc(count_marker);
        if let Some(offset1) = self.log_active {
            let offset = offset + offset1; // TODO UGLY
            if let Some(w) = &mut self.minute_picks_log {
                let _ = self.stamper.plot(w, offset, median, x_scale);
            }
        }
        stamp
    }

    /// Experimental: Write plottable diagnostics.
    #[allow(dead_code)]
    pub fn plot_minute<W: Write>(&self, mut w: W, data: &[f64]) -> io::Result<()> {
        for (i, y) in data.iter().enumerate() {
            let y = { *y };
            let x = (i as f64 * self.display_scale) as usize;
            writeln!(w, "{} {}", self.offset + x, y)?;
        }
        Ok(())
    }


    // examine minutes within a group of pulses:
    fn examine_minutes(&mut self, pulses: &[Pulse], phase: usize, chunk: &Chunk) {
        assert!(!pulses.is_empty());
        let max = pulses.len() - 1; // need this -1 ???

        //let mut pushed = 0;
        // start and end of 0th minute:
        let (mut start, mut end) = (0, if phase == 0 { 60 } else { phase });
        end = std::cmp::min(end, max);

        while start < end {
            if end == start + 60 { // only complete minutes
                // NEW: RESAMPLING
                let mut temp = Vec::new();
                let mut count_marker = 0;
                for pulse in &pulses[start..=end] {
                    temp.push(pulse.offset);
                    if pulse.weight.is_none() { count_marker += 1; }// FIXME HACK
                }
                //self.load_resampled(chunk, &temp, pulses[start].offset);
                // different resampled...
                self.stamper.load_resampled(chunk.samples, &temp, pulses[start].offset);


                let offset = pulses[start].offset;
                let x_scale = (pulses[end].offset - offset) as f64 / 6000.0;
                let stamp = self.proc(count_marker, offset, x_scale);
                let pulses = &pulses[start..=end];
                let minute = Minute::from_marks(pulses, stamp, chunk.position);
                self.minutes.push(minute);
            }

            start = end; // setup start for next minute
            end += 60;
            end = std::cmp::min(end, max);
        }
    }


    // private - may turn into internal function inside of pick:
    fn insert_placeholder(&mut self, start: usize) {
        // only push it if there is already something in there:
        if let Some(last) = self.groups.last() {
            // only push it if last entry is not already a gap:
            if last.start != last.end {
                self.groups.push(start..start);
            }
        }
    }


    /// Test whether an inserted placeolder minute represents an hour-mark.
    ///
    /// The first pass of the minute picker algorithm fails to decode hour-pulses, 
    /// as the 5 Hz signal present during the first minute of every hour swamps the
    /// underlying second-pulses; therefore, the first decoding pass just inserts
    /// interpolated placeholder minutes at hour-pulses, the same way it does upon
    /// encountering other short sections of undecodable time signal.
    ///
    /// This function reexamines placeholder minutes to determine whether they
    /// represent hour-pulses. It does so by searching through the original pulse picks
    /// for groups of 5 Hz pulses that fall within this placeholder minute. The number
    /// of pulses within all matching groups is added up to provide a total count
    /// of 5 Hz pulses detected within the minute under reexamination.
    ///
    /// A 2nd generation 'perfect' hour-mark is expected to consist of 300 5 Hz pulses,
    /// though in practice rarely all of them are detected. On the other hand, an
    /// unusually noisy section of the time signal may also lead to the false detection
    /// of sequences of 5Hz pulses, though generally far fewer than in the presence of
    /// a genuine hour-mark. Via trial-and-error, a detection theshold of 200,
    /// i.e. 2/3rds of the expected value for an hour-mark, was found to provide
    /// robust discimination between genuine hour-pulses and noisy signal sections.
    pub fn test_placholder_for_marker(picks: &PulsePicks, start: usize, end: usize) -> bool {
        use std::cmp;
//        let mut flank_count = 0;
        let position = picks.chunk.position;

        let mut overlap = 0;
        for group in picks.groups {
            if group.is_marker() { // may add test for minimum size?
                // following lines could be made method of group:
//                let group_start = position + group.start(picks.pulses).offset;
//                let group_end = position + group.end(picks.pulses).offset;
//                let midpoint = (group_start + group_end) / 2;
//                if midpoint > start && midpoint < end {
//                    flank_count += group.flank_count(picks.pulses);
//                }

                let marker_start = position + group.start(picks.pulses).offset;
                let marker_end = position + group.end(picks.pulses).offset;

                // step1: overlap check:
                if marker_start < end && marker_end > start {
                    // calculate how much overlap:
                    let o_start = cmp::max(marker_start, start);
                    let o_end = cmp::min(marker_end, end);
                    assert!(o_end > o_start);
                    overlap += o_end - o_start;
                }
            }
        }
        let percentage = 100 * overlap / (end - start);
        percentage > 10 // TODO review arbitrary cutoff
    }


    /// Run the picker.
    pub fn pick(&mut self, picks: &PulsePicks) -> MinutePicks<'_> {
        self.minutes.clear();
        self.groups.clear();

        // PASS 1: Collect all continuos whole minutes into groups,
        // inserting empty placeholders for gaps that match in size to whole minutes.
        for group in picks.groups {
            let start = self.minutes.len();
            if !group.is_marker() {  // only do this for 1Hz groups
                let pulses = group.pulses(picks.pulses);
                if let Some(phase) = group.phase() {
                    self.examine_minutes(pulses, phase, picks.chunk); //samples, picks.chunk.position);
                    if start + 1 < self.minutes.len() { // at least one minute got added -> let's add a group
                        if !self.groups.is_empty() {
                            self.insert_placeholder(start); // between any adjacent groups
                        }
                        self.groups.push(start..self.minutes.len());
                        //continue
                    }
                    // if nothing got added then do nothing
                } else {
                    println!("Group without phase information!");
                    //unimplemented!();
                    //just skip it for now
                }
            }
        }

        // PASS 2: Reexamine inserted placeholder minutes.
        let mut prev_minute: Option<Minute> = None;
        let mut i = self.groups.iter_mut().peekable();
        while let Some(group) = i.next() {
            if group.start == group.end {
                assert!(prev_minute.is_some());
                if let (Some(prev_minute), Some(next_group)) = (prev_minute, i.peek()) {
                    // const TOLERANCE: f64 = 0.8;
                    // let tolerance = TOLERANCE * (gap_size_int + 2) as f64; // 2024-09-04 edit
                    const TOLERANCE: f64 = 0.2;

                    let next_minute = self.minutes[next_group.start];
                    let avg_spm = (prev_minute.sample_count() + next_minute.sample_count()) / 2;
                    // TODO this whole section here should be changed to only use integers
                    let rate = f64::from(u32::try_from(avg_spm).unwrap()) / 60.0;
                    let prev_end = prev_minute.end_position();
                    let next_start = next_minute.position();
                    let gap_size = (next_start - prev_end) as f64 / (rate * 60.0);

                    let gap_size_int = gap_size.round() as usize;
                    let gap_size_rem = (gap_size - gap_size_int as f64) * 60.0; // in seconds

                    let tolerance = TOLERANCE * (gap_size_int + 6) as f64; // 2024-09-04 edit

                    if gap_size_int > 0 && gap_size_int < 10 && gap_size_rem.abs() < tolerance {
                        let group_start = self.minutes.len();
                        let mut start = prev_end;
                        for n in 1..gap_size_int { // skip if gap_size_int == 1
                            let end = prev_end + (rate * n as f64 * 60.0).round() as usize;

                            // NEW:
                            let is_marker = Some(Self::test_placholder_for_marker(picks, start, end));
                            self.minutes.push(Minute::filler(start, end, is_marker));
                            start = end;
                        }
                        let is_marker = Some(Self::test_placholder_for_marker(picks, start, next_start));
                        self.minutes.push(Minute::filler(start, next_start, is_marker));
                        *group = group_start..self.minutes.len();
                    } else {
                        //println!("MERGE FAIL: {prev_end} {next_start} {gap_size_int} {gap_size_rem:5.2} {tolerance:4.2}");
                    }
                }
            } else {
                prev_minute = Some(self.minutes[group.end - 1]);
            }
        }        

        MinutePicks {
            minutes: &self.minutes,
            groups: &self.groups,
        }
    }
}
