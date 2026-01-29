//! Representation of continuos time spans decoded from the time signal.

use super::Minute;
use super::Timescale;
use std::io::{Write, Result};
use super::span_time::SpanTime;


/// Representation of a continuous time span decoded from the time signal.
#[derive(Clone)]
pub struct Span {
    /// Estimated start time of this span.
    pub start: SpanTime,
    /// All the minutes included in this span. (this vector should not be empty)
    pub minutes: Vec<Minute>,

    // minutes optionally added to the start and end:
    //pub head: Vec<Minute>, // allow empty vecs here???
    //pub tail: Vec<Minute>,
}


impl Span {
    /// Creates a new `Span` from a `start` time and a non-empty `minutes` slice.
    ///
    /// # Panics
    ///
    /// Panics if the minutes slice is empty. Valid `Span` objects must contain
    /// at least one minute.
    #[must_use] pub fn new(start: SpanTime, minutes: &[Minute]) -> Span {
        assert!(!minutes.is_empty()); // do not allow construction of empty spans
        Span {
            start,
            minutes: Vec::from(minutes)
        }
    }


    pub fn list_stat(&self, w: &mut impl Write) -> Result<()> {
        let mut sum = 0f64;
        for minute in self.minutes.iter() {
            sum += f64::from(minute.stamp.discriminator());
        }
        let avg = sum / f64::from(u32::try_from(self.minutes.len()).unwrap());
        writeln!(w, "avg discriminator: {avg}")
    }




    /// Print all the minutes within this `Span` for diagnostics.
    pub fn list(&self, w: &mut impl Write, timescale: &Timescale) -> Result<()> {
        for (index, minute) in (0u32..).zip(self.minutes.iter()) {
            let position = minute.position();
            let time = self.start.display_at_index(timescale, index);
            let stamp = minute.stamp;
            let mark = minute.mark;
            writeln!(w, "{position:09}  {time}  {stamp} {mark}")?; // DEBUG
        }
        Ok(())
    }

    /// Returns first minute in the span.
    #[must_use] pub fn first(&self) -> &Minute {
        // Constructor guarantees that `self.minutes` is never empty.
        #[allow(clippy::missing_panics_doc)]
        self.minutes.first().unwrap()
    }
    /// Returns last minute in the span.
    #[must_use] pub fn last(&self) -> &Minute {
        // Constructor guarantees that `self.minutes` is never empty.
        #[allow(clippy::missing_panics_doc)]
        self.minutes.last().unwrap()
    }
    // TODO following two methods are just convenience functions
    /// Returns start position of first minute of span.
    #[must_use] pub fn position(&self) -> usize {
        self.first().position()
    }

    /// Return end position of last minute of span.
    #[must_use] pub fn end_position(&self) -> usize {
        self.last().end_position()
    }

    /// Test if a given `position` is covered by this `Span`; if it does,
    /// return the index of the minute that `position` falls into.
    #[must_use] pub fn lookup_position(&self, position: usize) -> Option<u32> {
        // Test if position is covered by this span:
        if self.position() < position || self.end_position() >= position {
            // Find index of minute that position falls into:
            for (index, minute) in (0u32..).zip(&self.minutes) {
                if minute.position() <= position && minute.end_position() > position {
                    return Some(index)
                }
            }
        }
        None
    }

    /// Returns optional start time of this span.
    #[must_use] pub fn start(&self) -> SpanTime {
        self.start
    }

    /// Returns optional end time of this span.
    #[must_use] pub fn end(&self) -> SpanTime {
        self.start.add_minutes(self.minutes.len() as u32)
//        self.start.map(|start| start.add_minutes(self.minutes.len() as u32))
    }

    /// Sets a new start time for this span.
    pub fn set_start(&mut self, start: SpanTime) {
        self.start = start;
    }
}




// =================

pub struct SpanPicks {
    pub spans: Vec<Span>,
    pub end_position: usize,
    pub timescale: Timescale
}

impl SpanPicks {
    pub fn new(timescale: Timescale) -> Self {
        Self {
            timescale,
            spans: Vec::new(),
            end_position: 0
        }
    }

    /// Print a list of spans for diagnostics.
    pub fn list(&self, w: &mut impl Write) -> Result<()> {
        let mut prev_end_position = 0;
        let mut prev_rate = None;
        for (i, span) in self.spans.iter().enumerate() {
            let rate = span.first().sample_count();
            let gap_size = span.position() - prev_end_position;            
            let avg_rate = if let Some(prev_rate) = prev_rate {
                (prev_rate + rate) / 2
            } else { rate };
            let count = gap_size / avg_rate;

            writeln!(w, "    Gap: {gap_size} samples (~{count} minutes)")?;

            writeln!(w, "-------------------------------- Span #{i:04}")?;
            span.list(w, &self.timescale)?;

            prev_end_position = span.end_position();
            prev_rate = Some(span.last().sample_count());
        }
        if let Some(prev_rate) = prev_rate {
            let gap_size = self.end_position - prev_end_position;
            let count = gap_size / prev_rate;
            writeln!(w, "    Gap: {gap_size} samples (~{count} minutes)")?;
        }
        Ok(())
    }
    
}

