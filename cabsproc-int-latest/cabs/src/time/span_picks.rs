//! Representation of continuos time spans decoded from the time signal.

use super::Minute;
use super::TapeTimescale;
use super::span_time::TapeTime;
use crate::time::timescale::est_threshold;
use std::io::{Result, Write};

/// Representation of a continuous time span decoded from the time signal.
#[derive(Clone)]
pub struct Span<'t> {
    /// Estimated start time of this span.
    pub start: TapeTime<'t>,
    /// Hour discriminator level threshold.
    pub level_threshold: f32,
    /// All the minutes included in this span. (this vector should not be empty)
    pub minutes: Vec<Minute>,
    // minutes optionally added to the start and end:
    //pub head: Vec<Minute>, // allow empty vecs here???
    //pub tail: Vec<Minute>,
}

impl<'t> Span<'t> {
    // TODO move elsewhere?
    pub fn append(
        &mut self,
        next: &Span<'t>,
        trunc_to_len: usize,
        div: usize,
        timescale: &TapeTimescale<'t>,
    ) {
        // first, shorten this span if truncation is requested
        self.minutes.truncate(trunc_to_len);

        // PANICS: one minute MUST be left in vector
        // both cannot be empty!!!
        // We got a match! Let's merge:
        let prev_last = self.minutes[trunc_to_len - 1];
        let next_first = next.minutes[0];

        // Step 1: fill in interpolated minutes
        let gap_start = prev_last.end_position();
        let gap_end = next_first.position();
        let gap_size = gap_end - gap_start;
        let mut start = gap_start;
        for i in 1..div {
            let end = gap_start + gap_size * i / div;
            self.minutes.push(Minute::filler(start, end, false));
            start = end;
        }
        self.minutes.push(Minute::filler(start, gap_end, false));

        // Step 2: apped minutes from next Span
        self.minutes.extend_from_slice(&next.minutes);

        // Step 3: update start time and threshold estimates
        let threshold = est_threshold(&self.minutes);
        let start = timescale.est_start(&self.minutes, threshold);
        self.start = start;
        self.level_threshold = threshold;
    }

    // EXPERIMENTAL:
    /// Recalculate start time based off a new threshold
    pub fn recalc_start(&mut self, timescale: &TapeTimescale<'t>, threshold: f32) {
        let start = timescale.est_start(&self.minutes, threshold);
        self.level_threshold = threshold;
        self.start = start;
    }

    /// Creates a new `Span` from a `start` time and a non-empty `minutes` slice.
    ///
    /// # Panics
    ///
    /// Panics if the minutes slice is empty. Valid `Span` objects must contain
    /// at least one minute.
    #[must_use]
    pub fn new(start: TapeTime<'t>, level_threshold: f32, minutes: &[Minute]) -> Span<'t> {
        assert!(!minutes.is_empty()); // do not allow construction of empty spans
        Span {
            start,
            level_threshold,
            minutes: Vec::from(minutes),
        }
    }

    /// Print all the minutes within this `Span` for diagnostics.
    pub fn list(&self, w: &mut impl Write, timescale: &TapeTimescale<'t>) -> Result<()> {
        for (index, minute) in (0u32..).zip(self.minutes.iter()) {
            let position = minute.position();
            let time = self.start.display_at_index(timescale, index);
            let level_threshold = self.level_threshold;
            let ticks_interpolated = if minute.ticks_interpolated {
                "Int"
            } else {
                "Dec"
            };
            let mark = if minute.mark { "Mark" } else { "" };

            let stamp_display = minute.stamp.display(level_threshold);
            writeln!(
                w,
                "{position:09}  {time}  {stamp_display} {ticks_interpolated}  {mark}"
            )?;
        }
        Ok(())
    }

    /// Returns first minute in the span.
    #[must_use]
    pub fn first(&self) -> &Minute {
        // Constructor guarantees that `self.minutes` is never empty.
        #[allow(clippy::missing_panics_doc)]
        self.minutes.first().unwrap()
    }
    /// Returns last minute in the span.
    #[must_use]
    pub fn last(&self) -> &Minute {
        // Constructor guarantees that `self.minutes` is never empty.
        #[allow(clippy::missing_panics_doc)]
        self.minutes.last().unwrap()
    }
    // TODO following two methods are just convenience functions
    /// Returns start position of first minute of span.
    #[must_use]
    pub fn position(&self) -> usize {
        self.first().position()
    }

    /// Return end position of last minute of span.
    #[must_use]
    pub fn end_position(&self) -> usize {
        self.last().end_position()
    }

    /// Test if a given `position` is covered by this `Span`; if it does,
    /// return the index of the minute that `position` falls into.
    #[must_use]
    pub fn lookup_position(&self, position: usize) -> Option<u32> {
        // Test if position is covered by this span:
        if self.position() < position || self.end_position() >= position {
            // Find index of minute that position falls into:
            for (index, minute) in (0u32..).zip(&self.minutes) {
                if minute.position() <= position && minute.end_position() > position {
                    return Some(index);
                }
            }
        }
        None
    }

    /// Returns optional start time of this span.
    #[must_use]
    pub fn start(&self) -> TapeTime<'t> {
        self.start
    }

    /// Returns optional end time of this span.
    #[must_use]
    pub fn end(&self) -> TapeTime<'t> {
        self.start.add_minutes(self.minutes.len() as u32)
        //        self.start.map(|start| start.add_minutes(self.minutes.len() as u32))
    }

    /// Sets a new start time for this span.
    pub fn set_start(&mut self, start: TapeTime<'t>) {
        self.start = start;
    }
}

// =================

pub struct SpanPicks<'t> {
    pub spans: Vec<Span<'t>>,
    pub end_position: usize,
    //    pub timescale: TapeTimescale<'t>
}

impl<'t> SpanPicks<'t> {
    pub fn new(/*timescale: TapeTimescale<'t>*/) -> Self {
        Self {
            //            timescale,
            spans: Vec::new(),
            end_position: 0,
        }
    }

    /// Print a list of spans for diagnostics.
    pub fn list(&self, timescale: &TapeTimescale<'t>, w: &mut impl Write) -> Result<()> {
        let mut prev_end_position = 0;
        let mut prev_rate = None;
        for (i, span) in self.spans.iter().enumerate() {
            let rate = span.first().sample_count();
            let gap_size = span.position() - prev_end_position;
            let avg_rate = if let Some(prev_rate) = prev_rate {
                (prev_rate + rate) / 2
            } else {
                rate
            };

            let count = gap_size * 10 / avg_rate;
            let deci_days = gap_size / 144 / avg_rate;
            writeln!(
                w,
                "    Gap: {gap_size} samples (~{}.{} minutes = {}.{} days)",
                count / 10,
                count % 10,
                deci_days / 10,
                deci_days % 10
            )?;

            let len = span.minutes.len();
            let deci_days = len / 144;
            writeln!(
                w,
                "-------------------------------- Span #{i:04} \
                        -- {len} minutes ({}.{} days)",
                deci_days / 10,
                deci_days % 10
            )?;
            span.list(w, timescale)?;

            prev_end_position = span.end_position();
            prev_rate = Some(span.last().sample_count());
        }
        if let Some(prev_rate) = prev_rate {
            let gap_size = self.end_position - prev_end_position;
            let count = gap_size * 10 / prev_rate;
            writeln!(
                w,
                "    Gap: {gap_size} samples (~{}.{} minutes)",
                count / 10,
                count % 10
            )?;
        }
        Ok(())
    }
}
