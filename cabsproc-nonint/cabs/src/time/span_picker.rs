//! Functionality for assempling detected minutes in the time signal into
//! continuous spans and for estimating each span's start time based on
//! time stamps found within its minutes.

use super::{Span, SpanPicks};
use super::{Minute, MinutePicks};
use super::epoch::Epoch;
use std::io::{Write, Result};

use super::MergePoint; // should this be inside Minute??

use crate::meta::Hint;
use crate::meta::Tear;
use crate::meta::Clock;

use super::Timescale;
use super::span_time::SpanTime;

/// A reusable work buffer for picking spans.
pub struct SpanPicker {
    /// List of picked spans.
    pub spans: Vec<Span>,
    /// List of time decoding hints to handle timing errors.
    pub hint: Vec<Hint>,
    pub tears: Vec<Tear>,

    timescale: Timescale,

    /// NEW end position, i.e. length of input file in samples
    pub end_position: Option<usize> 
}


impl SpanPicker {
    pub fn set_end_position(&mut self, end_position: usize) {
        self.end_position = Some(end_position);
    }

    pub fn timescale(&self) -> &Timescale {
        &self.timescale
    }

    /// Creates a new `SpanPicker` initialized with and `Epoch`
    /// and optionally with a list of decoding hints.
    #[must_use] pub fn new(epoch: Epoch, clock: &Clock, hint: Vec<Hint>, tears: Vec<Tear>) -> SpanPicker {
        SpanPicker {
            spans: Vec::new(),
            hint,
            tears,
            timescale: Timescale::new(clock, &epoch),
            end_position: None
        }
    }

    /// Remove any isolated spans that have a length of `threshold` minutes or less.
    pub fn prune_spans(&mut self, threshold: usize) {
        self.spans.retain(|span| span.minutes.len() > threshold);
    }

    

    /// Discard spans if instructed to do so via hint
    pub fn apply_discard_hints(&mut self) {
        log::debug!("Checking hints for discard instructions");

    	self.spans.retain(|span| {
            for hint in &self.hint {
                if span.lookup_position(hint.position).is_some()
                    && hint.discard.unwrap_or_default() {
                        log::debug!("Discarding span");
                        return false
                    }
            }
            true
        });
    }


    /// Fixup time stamps based on supplied hints.
    ///
    /// TODO: could this method take hints as a parameter instead of keeping it in a field?
    pub fn apply_hints(&mut self, prune: bool) {
        let timescale = &self.timescale;
        log::debug!("Applying {} hints.", self.hint.len());
        for (i, span) in self.spans.iter_mut().enumerate() {
            let mut discard = false;
            for hint in &self.hint {
                if let Some(index) = span.lookup_position(hint.position) {
                    let before = span.start.display_at_index(timescale, index);

                    if hint.discard.unwrap_or_default() {
                        discard = true;
                    }

                    if let Some(day) = hint.day {
                        span.start.update_day(index, u32::from(day));
                    }

                    if let Some(cycle) = hint.cycle {
                        span.start.update_cycle(index, cycle as u32);
                    }

                    if let Some(hour) = hint.hour {
                        span.start.update_hour(index, u32::from(hour));
                        // TODO test range?
                    }

                    if let Some(minute) = hint.minute {
                        span.start.update_minute(index, u32::from(minute));
                        // TODO test range?
                    }

                    // TODO print this only if something changed?
                    let after = span.start.display_at_index(timescale, index);
                    let status = if before == after { "  REDUNDANT" } else { "" };
                    log::debug!("Hint application at {i:04}.{index:05}:  {before}  =>  {after}{status}");

                    if prune { // HACK to avoid duplication of pruning step - come up with bettwe way!
                        // TODO removing bad spans completely may be also useful
                        // Uh oh, pruning may be applied multiple times!!!
                        if let Some(prune) = hint.prune {
                            log::debug!("Hint application at {i:04}.{index:05}:  pruning {prune} minutes off end of span");
                            for _ in 0..prune { span.minutes.pop(); }
                        }
                    }
                }
                if discard {
                    span.start = SpanTime::default(); // FIXME
                }
            }
        }
    }


    // REFINE THIS!!!!::::
    /// NEW 2024-12-12
    /// Another, hopefully final, pass added to remove unnecessary gaps.
    pub fn reduce_gaps(&mut self) {
        let timescale = &self.timescale;

        let try_merge = |next: &mut Span, prev: &mut Span| {
            /*fn test_gap(size: usize, spm: usize) -> (usize, usize) {
                let (mut div, mut rem) = (size / spm, size % spm);
                if rem * 2 > spm { // integer rounding (TODO make better!!!)
                    div += 1; rem = spm - rem; // rem guaranteed positive
                }
                (div, rem)
            }*/


            fn test_more(next: &Span, prev: &Span, prev_len: usize) -> Option<usize> {
                let prev_last = prev.minutes[prev_len - 1];
                let next_first = next.minutes[0];
                log::debug!("try_merge: {:08} {:08}", prev_last.end_position(), next_first.position());
                assert!(prev_last.end_position() < next_first.position());

                let gap_size = next_first.position() - prev_last.end_position();
                // calculate average samples/minute from lengths of bounding minutes
                // spm calculation could perhaps be made more robust by using two minutes on each side?
                let spm = prev_last.sample_count().midpoint(next_first.sample_count());
                // following could be a util function:
                //let (div, rem) = test_gap(gap_size, spm);

                // NEW test TWO potential fits:
                let (div_a, rem_a) = (gap_size / spm, gap_size % spm);
                let (div_b, rem_b) = (div_a + 1, spm - rem_a);

                // TODO may tweak this test
//                let test_1 = div > 0 && div < 60 && rem / div < spm / 10; // up to 10% error (6 seconds!) allowed?!?!
                //let test_1 = div > 0 && div < 20 && rem / div < spm / 10; // up to 10% error (6 seconds!) allowed?!?!
//                println!("REDUCE GAPS: {gap_size:8}/{spm:4} {div:3} +/- {:3}% {test_1}", 100 * rem / spm);
                let test_a1 = div_a > 0; // && rem_a / div_a < spm / 10;
                let test_b1 = div_b > 0; // && rem_b / div_b < spm / 10;

                let offset = u32::try_from(prev_len + div_a).unwrap();
                let test_a2 = prev.start.test_continuity(next.start, offset);
                let offset = u32::try_from(prev_len + div_b).unwrap();
                let test_b2 = prev.start.test_continuity(next.start, offset);

                let test_a = test_a1 && test_a2;
                let test_b = test_b1 && test_b2;


                let rrem_a = rem_a * 100 / spm;
                let rrem_b = rem_b * 100 / spm;

                log::debug!("REDUCE GAPS: {test_a1:5} {test_a2:5} // {test_b1:5} {test_b2:5} -- {rrem_a:3} {rrem_b:3}");

                if test_a && test_b {
                    panic!("how can both of these fit!?!?!");
                }

                if test_a {
                    Some(div_a)
                } else if test_b {
                    Some(div_b)
                } else {
                    log::debug!("TEST {div_a} {div_b}");
                    // none of them fit... MERGE THEM ANYWAY IF NEAT FIT??? TESTTESTTEST
                    //if test_a1 && rrem_a < 10 { Some(div_a) }
                    //else if test_b1 && rrem_b < 10 { Some(div_b) }
                    //else { None }
                    None // for phase2 stability!!! TODO TODO TODO
                }
/*                // TODO perhaps test two different divs...

                let test_result = test_1 && test_2;
                println!("REDUCE GAPS: {test_1} {test_2} -> {test_result}");
                if test_result {
                    Some(div)
                } else {
                    None
                }*/
            }

            // TEST:
            //let prev_last_minute = prev.minutes.pop(); // remove last minute from previous span

            fn append_minutes(next: &Span, prev: &mut Span, prev_len: usize, div: usize) {
                // shorten prev.minutes if applicable:
                while prev_len < prev.minutes.len() {
                    prev.minutes.pop();
                }

                // We got a match! Let's merge:
                let prev_last = prev.minutes[prev_len - 1];
                let next_first = next.minutes[0];

                // Step 1: fill in interpolated minutes
                let gap_start = prev_last.end_position();
                let gap_end = next_first.position();
                let gap_size = gap_end - gap_start;
                let mut start = gap_start;
                for i in 1 .. div {
                    let end = gap_start + gap_size * i / div;
                    prev.minutes.push(Minute::filler(start, end, None));
                    start = end;
                }
                prev.minutes.push(Minute::filler(start, gap_end, None));

                // Step 2: apped minutes from next Span
                prev.minutes.extend_from_slice(&next.minutes);
            }

            let prev_len = prev.minutes.len();
            if let Some(div) = test_more(next, prev, prev_len) {
                append_minutes(next, prev, prev_len, div);
                prev.start = timescale.est_start(&prev.minutes);
                return true
            }

            // test 2:
            let prev_len = prev.minutes.len() - 1; // TODO minutes should never be just one long
            if let Some(div) = test_more(next, prev, prev_len) {
                append_minutes(next, prev, prev_len, div);
                prev.start = timescale.est_start(&prev.minutes);
                return true
            }

            // merging has failed
            false
        };

        self.spans.dedup_by(try_merge);
    }


    // Attempt to (partially) append a slice of minutes to the end of the last
    // picked span.
    // TODO pass in Epoch? make span-matcher sub-object
    fn simple_merge(span: &mut Span, minutes: &[Minute]) -> Option<usize> {
        let lhs = span.minutes.last().expect("unexpected empty span");
        assert!(!minutes.is_empty());

        let mut merge_point = None;
//        let mut prune_point = None;
        let mut minutes_to_prune = 0;
        for (i, rhs) in minutes.iter().enumerate() {
            match MergePoint::try_merge(lhs, rhs) {
                MergePoint::Overlap => {
//                    prune_point = Some(i); // update prune point and keep searching
                    minutes_to_prune += 1;
                    continue
                },
                MergePoint::Gap => {
                    // non-mergeable gap detected -> break loop and return
                    // prune point, which may be ALL of it?!??
                    //println!("M0 gap detected: {i:3} {prune_point:?}");
//                    if prune_point.is_none() {
//                        prune_point = Some(0)   // FIXME simplify prune_point!!!
//                    }
//                    return prune_point
                    return Some(minutes_to_prune)
                },
                MergePoint::Merge(new_start) => {
                    // new minutes can be merged to existing span
                    merge_point = Some((i, new_start));
                    break
                }
            }
        }

        // if we get here... we found a Merge (TODO reorg code structure)
        if let Some((i, new_start)) = merge_point {
            // special handling for first minute, as its start point may require minor tweak
            let mut rhs = minutes[i];
            assert!(Minute::consistency_check_slice(minutes));
            rhs.set_position(new_start);
            assert!(Minute::consistency_check_slice(minutes));
            span.minutes.push(rhs);
            // just concat the rest
            let rhs = &minutes[i + 1 ..]; // +1 because 1st minute was just handled specially
            assert!(Minute::consistency_check_slice(&span.minutes));
            span.minutes.extend_from_slice(rhs);
            assert!(Minute::consistency_check_slice(&span.minutes));
        } else {
            // new slice was entirely redundant
        }
        None
    }


    // internal: simply add a new span (not trying to merge)
    fn add_span(&mut self, minutes: &[Minute]) { // return of last Span is optional (debug temporary)

        if let Some(last) = self.spans.last() {
            let prev = last.end_position();
            let next = minutes[0].position();
            log::debug!("Adding spans: {:08} {:08}", prev, next);
            assert!(prev < next);
        }


        let start = self.timescale.est_start(minutes); // not updated after merges??
        let span = Span::new(start, minutes);
        assert!(Minute::consistency_check_slice(&span.minutes));
        self.spans.push(span);

        let len = self.spans.len();
        let start = start.display(&self.timescale);
        log::debug!("Added span: {len:04} {start}");
    }


    /// The primary span picking method:
    /// Attempt to append freshly picked minutes to the list of picked spans.
    pub fn append_minutes(&mut self, picks: &MinutePicks) {
        for minutes in picks.group_iter() {
            //assert!(!minutes.is_empty());
            if minutes.is_empty() {
                continue
            }; // FIXME should these even still exist at this stage? may be filtered out by iterator?

            // check for overlap here first...
            if let Some(last_span) = self.spans.last_mut() {
                // need to do a lot of tests here first to check if minutes is continuous etc
                if let Some(minutes_to_prune) = Self::simple_merge(last_span, minutes) {
                    // no merge between spans: add a new span, pruning off any potentially
                    // overlapping minutes at the start of the new span
                    assert!(minutes_to_prune < minutes.len());
                    let subset = &minutes[minutes_to_prune ..];
                    self.add_span(subset);
                } else {
                    // spans did get merged: no need to add a new span
                    // Update start time
                    let timescale = &self.timescale;
                    let before = last_span.start.display(timescale);
                    last_span.start = self.timescale.est_start(&last_span.minutes);
                    let after = last_span.start.display(timescale);
                    log::debug!("Updated span: {before} -> {after}");
                }
            } else {
                // first span. simply add it:
                self.add_span(minutes);
            }
        }
    }


    /// Print a list of spans for diagnostics.
    pub fn list_spans(&self, w: &mut impl Write) -> Result<()> {
        for (i, span) in self.spans.iter().enumerate() {
            writeln!(w, "-------------------------------- Span #{i:04}")?;
            span.list(w, &self.timescale)?;
        }
        Ok(())
    }





    /// Print a list of spans for diagnostics.
    pub fn list_spans_new(&self, w: &mut impl Write) -> Result<()> {
        let mut prev_end_position = 0;
        let mut prev_rate = None;
        for (i, span) in self.spans.iter().enumerate() {
            let rate = span.first().sample_count();
            let gap_size = span.position() - prev_end_position;            
            let avg_rate = if let Some(prev_rate) = prev_rate {
                (prev_rate + rate) / 2
            } else { rate };
            let count = gap_size * 10 / avg_rate;

            writeln!(w, "    Gap: {gap_size} samples (~{}.{} minutes)", count / 10, count % 10)?;

            writeln!(w, "-------------------------------- Span #{i:04}")?;
            span.list_stat(w)?;

            span.list(w, &self.timescale)?;

            prev_end_position = span.end_position();
            prev_rate = Some(span.last().sample_count());
        }
        if let (Some(end_position), Some(prev_rate)) = (self.end_position, prev_rate) {
            let gap_size = end_position - prev_end_position;
            let count = gap_size * 10 / prev_rate;
            writeln!(w, "    Gap: {gap_size} samples (~{}.{} minutes)", count / 10, count % 10)?;
        }

        Ok(())
    }



    pub fn picks(&self) -> SpanPicks {
        SpanPicks {
            spans: self.spans.clone(),
            end_position: self.end_position.unwrap(), // TODO
            timescale: self.timescale.clone()
        }
    }

    /// Return end position of last successfully decoded minute.
    #[must_use] pub fn end_position(&self) -> Option<usize> {
        if let Some(span) = self.spans.last()
            && let Some(minute) = span.minutes.last() {
                return Some(minute.end_position())
            }
        None
    }

}
