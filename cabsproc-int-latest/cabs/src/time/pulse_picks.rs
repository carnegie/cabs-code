//! Representation of pulses detected within the time signal, which
//! likely represent either second or minute pulses, or the individual cycles
//! of a 5 Hz sine as found within hour pulses. Each pulse corresponds to
//! one rising flank detected by the previous processing step. Pulses are
//! grouped into continuos sections of approximately equidistant pulses of
//! the same kind.

use std::ops::Range;
use std::io;
use crate::chunk::Chunk;

use super::Flank;


//use super::MARKER_FREQ;

/// A picked marker (TODO: rename to "Pulse"?)
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    /// TODO position-number (change to position)
    pub offset: usize,
    /// index to a rising flank associated with this marker
    pub rise: Option<Flank>,  // WED1 formerly usize
    // was this mark filled in as opposed to picked (perhaps redundant - rise=None should fit?)
    //pub filled_in: bool,

    pub weight: Option<PulseWeight>
}

impl Pulse {
    // /// Pulses may be found either in one-second intervals, or, within the first
    // /// minute of each hour, only 1/5th of a second apart. Either way, their spacing
    // /// should fall on a multiple of "ticks" defined as 1/5th of a second.
    //pub const TICKS_PER_SECOND: usize = 5;
    //pub const TICKS_PER_SECOND: usize = MARKER_FREQ;

    /// Create a new `Pulse`.
    /// Set `rise` to `None` to mark an interpolated pulse.
    /// Set `weight` to `None` to mark a pulse buried under an hour start marker,
    /// or close to a group edge (?). TODO do I need separate hour marker flag?
    // TODO create multiple streamlined new functions instead of this one
    #[must_use] pub fn new(offset: usize, rise: Option<Flank>, weight: Option<PulseWeight>) -> Self {
        Pulse {
            offset, rise, weight
        }
    }
    
    /// Write diagnostic information in a plottable format.
    /// TODO: move this into PulseGroup?
    pub fn dump<W: io::Write>(&self, w: &mut W, offset: usize, j: usize, is_marker: bool) -> io::Result<()> {
        const SCALE: i32 = 1000;
        let y = j as i32;
        let x = self.offset + offset;
        let amp = if self.rise.is_some() {
            SCALE
        } else {
            -SCALE
        };
        let amp = if is_marker { -amp } else { amp };
        writeln!(w, "{x} {y}")?;
        writeln!(w, "{x} {}", y + amp)?;
        writeln!(w, "{x} {y}")?;
        Ok(())
    }


    /// Perform a consistency check: Returns whether all pulses within a slice
    /// have positions in strictly ascending order.
    #[must_use] pub fn consistency_check_slice(pulses: &[Pulse]) -> bool {
        for w in pulses.windows(2) {
            if w[0].offset >= w[1].offset {
                eprintln!("MARK SLICE CONSISTENCY CHECK FAILED: {} {}", w[0].offset, w[1].offset);
                return false
            }
        }
        pulses.len() > 1
    }
}


// =========================

#[derive(Clone, Copy, Debug)]
pub struct PulseWeight {
    pub pos_weight: i32,
    pub neg_weight: i32
}

impl PulseWeight {
    pub fn try_new(samples: &[i32], offset: usize, rate: usize) -> Option<Self> {
        // new version: simply integrate around a point
        // reaching slightly more than halfway around each second...
        let prev = rate * 2 / 3;
        let post = rate * 2 / 3;
        // handle edge effects:
        if offset < prev || samples.len() < offset + post {
            return None
        }

        let window = &samples[offset - prev .. offset + post];

        // This is awkwardly complex: do I really need the medain here?
        /*let mut vec = Vec::new();
        vec.extend_from_slice(window);
        vec.sort();
        let median = vec[vec.len() / 2];*/

        // EXPERIMENTAL: remove trend first
        let a = window[0] as f64;
        let b = (window[window.len() - 1] - window[0]) as f64 / window.len() as f64;


        // Algorithm 2: actually integrate: (twice!!)
        let mut sum_pos = 0; // hmm somehow remove mean from integration contant???
        let mut sum_neg = 0;
        let mut max_pos = 0;
        let mut min_neg = 0;

        for (i, &sample) in window.iter().enumerate() {
            let _pos = i as i32 - prev as i32;

            let trend = (a + b * i as f64) as i32;
            let reduced_sample = sample - trend;
            //let reduced_sample = sample - median;

            if reduced_sample > 0 { sum_pos += reduced_sample; }
            if reduced_sample < 0 { sum_neg += reduced_sample; }
            if max_pos < reduced_sample { max_pos = reduced_sample; }
            if min_neg > reduced_sample { min_neg = reduced_sample; }
        }

        let (_, _) = (sum_pos, sum_neg);
        let pos_weight = max_pos;
        let neg_weight = min_neg;

        //let max_weight = 1; //(2*rate as i32 - max_pos.abs()) / rate as i32;
        //let integral_pos = max_weight * integral_pos;
        Some(Self {
            pos_weight,
            neg_weight
        })
    }
}



// ========================

/// A group of pulses that appear to form part of a continuous span.
///
/// This is primarily a range pointing into an array of pulses.
/// But it also carries some other group-specific metadata, specifically:
/// * Whether this is a group second or marker pulses.
/// * The minute "phase" of the group if any was estimated.
#[derive(Debug, Clone)]
pub struct PulseGroup {
    pulses: Range<usize>,
    is_marker: bool,
    phase: Option<usize>
}


impl PulseGroup {
    pub fn pulse_count(&self) -> usize {
        self.pulses.len()
    }


    /// Create a new group from a slice of pulses.
    #[must_use] pub fn new(range: Range<usize>, is_marker: bool, pulses: &[Pulse]) -> PulseGroup {
        assert!(Pulse::consistency_check_slice(&pulses[range.clone()]));
        PulseGroup {
            pulses: range,
            is_marker,
            phase: None
        }
    }

    /// Extend a group with a slice of additional pulses.
    #[must_use] pub fn extend(&self, count: usize, pulses: &[Pulse]) -> PulseGroup {
        let range = self.pulses.start..count; // TODO count or rather "end"?
        assert!(Pulse::consistency_check_slice(&pulses[range.clone()]));
        PulseGroup {
            pulses: self.pulses.start..count,
            is_marker: self.is_marker,
            phase: self.phase // NEW 2025-01-02 keep this ?!?!
        }
    }


    /// Explicitely set the "phase" of this group of marker.
    /// TODO: why do that?
    pub fn set_phase(&mut self, phase: Option<usize>) {
        self.phase = phase;
    }

    /// Return the estimated "phase" of this group of markers.
    #[must_use] pub fn phase(&self) -> Option<usize> {
        self.phase
    }

    /// Return whether this is a group of marker pulses as opposed to second pulses.
    #[must_use] pub fn is_marker(&self) -> bool {
        self.is_marker
    }


    /// Returns a list of contained pulses.
    #[must_use] pub fn pulses<'a>(&self, pulses: &'a [Pulse]) -> &'a [Pulse] {
        &pulses[self.pulses.clone()]
    }

    /// Returns the first pulse in the group.
    #[must_use] pub fn start(&self, pulses: &[Pulse]) -> Pulse {
        pulses[self.pulses.start]
    }

    /// Returns the last pulse in the group.
    #[must_use] pub fn end(&self, pulses: &[Pulse]) -> Pulse {
        pulses[self.pulses.end - 1]
    }

    /// Returns count of intervals between pulses.
    #[must_use] pub fn interval_count(&self) -> usize {
        assert!(self.pulses.len() > 1);
        self.pulses.len() - 1
    }

    /// Returns WHAT??? TODO FIXME -- shouldn't this be a constant?
    // OK this is probabaly broken FIXME FIXME FIXME
    #[must_use] pub fn ticks_per_interval(&self) -> usize {
        1 + usize::from(!self.is_marker) * 4
    }

    /// Returns length of samples.
    #[must_use] pub fn sample_count(&self, pulses: &[Pulse]) -> usize {
        let start = pulses[self.pulses.start].offset;
        let end = pulses[self.pulses.end - 1].offset;
        assert!(start < end);
        end - start
    }

    /// Calculates the number of samples within the first `intervals` of this group.
    /// This may be used to estimate the average sampling rate near the start of the group.
    #[must_use] pub fn start_samples(&self, pulses: &[Pulse], intervals: usize) -> Option<(usize, usize)> {
        if self.pulses.len() > intervals + 1 { // FIXME
            let start = self.pulses.start + 1; // FIXME
            let end = start + intervals;
            let samples = pulses[end].offset - pulses[start].offset;
            Some((samples, pulses[start].offset))
        } else {
            None
        }
    }

    /// Calculates the number of samples within the first `intervals` of this group.
    /// This may be used to estimate the average sampling rate near the start of the group.
    #[must_use] pub fn end_samples(&self, pulses: &[Pulse], intervals: usize) -> Option<(usize, usize)> {
        if self.pulses.len() > intervals + 1 { // FIXME
            let end = self.pulses.end - 1 - 1; // FIXME
            let start = end - intervals;
            let samples = pulses[end].offset - pulses[start].offset;
            Some((samples, pulses[end].offset))
        } else {
            None
        }
    }

    /// Returns the length of a `PulseGroup` measured in "ticks" (1/5th second intervals).
    // FIXME is this still necessary?
    #[must_use] pub fn tick_count(&self) -> usize {
        let interval_count = self.pulses.len() - 1;
        let ticks_per_interval = self.ticks_per_interval();
        interval_count * ticks_per_interval
    }

    // internal
    fn avg_samples_per_interval(&self, pulses: &[Pulse]) -> f64 {
        assert!(self.pulses.len() > 1);
        let start = pulses[self.pulses.start].offset;
        let end = pulses[self.pulses.end - 1].offset;
        assert!(start < end);
        (end - start) as f64 / (self.pulses.len() - 1) as f64
    }

    /// Estimate the variance of the offset rate within the group.
    /// A useful measure to compare groups based on goodness of fit.
    #[must_use] pub fn rate_variance(&self, pulses: &[Pulse]) -> f64 {
        let rate = self.avg_samples_per_interval(pulses);
        let pulses = self.pulses(pulses);
        let mut sum_delta_width = 0.0;
        let mut count = 0;

        for span in pulses.windows(2) {
            let width = (span[1].offset - span[0].offset) as f64;
            let delta = width - rate;
            sum_delta_width += delta * delta;
            count += 1;
        }
        sum_delta_width / f64::from(count)
    } 

    /// Returns the number of marked up (i.e. not interpolated) flanks.
    /// A useful measure for comparing groups based on quality of fit.
    /// TODO performance gain by memoization possible
    #[must_use] pub fn flank_count(&self, pulses: &[Pulse]) -> usize {
        let pulses = self.pulses(pulses);
        let mut count = 0;
        for mark in pulses {
            if mark.rise.is_some() {
                count += 1;
            }
        }
        count
    } 
}


// ================================================================


/// The result of a `PulsePicker::pick` run.
/// Implemented as a view inside the `PulsePicker` object.
pub struct PulsePicks<'a> {
    pub chunk: &'a Chunk<'a>,
    pub pulses: &'a [Pulse],
    pub groups: &'a [PulseGroup],
}


impl PulsePicks<'_> {
    pub fn dump<W: io::Write>(&self, w: &mut W, offset: usize) -> io::Result<()> {
        for (j, group) in self.groups.iter().enumerate() {
            if j > 0 {
                writeln!(w)?;
            }
            writeln!(w, "# New group ({j}):")?;
            for s in group.pulses(self.pulses) {
                s.dump(w, offset, j%10 * 100, group.is_marker())?;
            }
        }
        Ok(())
    }
}
