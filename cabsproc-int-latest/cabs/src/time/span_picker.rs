//! Functionality for assempling detected minutes in the time signal into
//! continuous spans and for estimating each span's start time based on
//! time stamps found within its minutes.

use super::{Minute, MinutePicks};
use super::{Span, SpanPicks};

use super::MergePoint; // should this be inside Minute??

use crate::config::Hint;
use crate::config::Tear;

use super::TapeTimescale;
use super::span_time::TapeTime;

use crate::time::timescale::est_threshold;

/// A reusable work buffer for picking spans.
pub struct SpanPicker<'a, 't> {
    /// List of picked spans.
    pub spans: Vec<Span<'t>>,
    /// List of time decoding hints to handle timing errors.
    pub hint: Vec<Hint>,
    pub tears: Vec<Tear>,

    timescale: &'a TapeTimescale<'t>,

    /// NEW end position, i.e. length of input file in samples
    pub end_position: Option<usize>,
}

impl<'t> SpanPicker<'_, 't> {
    pub fn set_end_position(&mut self, end_position: usize) {
        self.end_position = Some(end_position);
    }

    pub fn timescale(&self) -> &TapeTimescale<'t> {
        &self.timescale
    }

    /// Creates a new `SpanPicker` initialized with a `TimeScale`
    /// and optionally with a list of decoding hints.
    #[must_use]
    pub fn new<'a>(
        timescale: &'a TapeTimescale<'t>,
        hint: Vec<Hint>,
        tears: Vec<Tear>,
    ) -> SpanPicker<'a, 't> {
        SpanPicker {
            spans: Vec::new(),
            hint,
            tears,
            timescale,
            end_position: None,
        }
    }

    /// Remove any isolated spans that have a length of `threshold` minutes or less.
    pub fn prune_spans(&mut self, threshold: usize) {
        use crate::time::span_time::Completeness;
        self.spans.retain(|span|
            span.start.is_complete(Completeness::Minutes) || span.minutes.len() >= threshold
        );
    }

    /// Discard spans if instructed to do so via hint
    pub fn apply_discard_hints(&mut self) {
        log::debug!("Checking hints for discard instructions");

        self.spans.retain(|span| {
            for hint in &self.hint {
                if span.lookup_position(hint.position).is_some() && hint.discard.unwrap_or_default()
                {
                    log::debug!("Discarding span");
                    return false;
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
                        // this works!
                        span.start.update_hour(index, u32::from(hour));
                        // TODO test range?
                    }

                    if let Some(minute) = hint.minute {
                        // not doing anything???
                        span.start.update_minute(index, u32::from(minute));
                        // TODO test range?
                    }

                    // TODO print this only if something changed?
                    let after = span.start.display_at_index(timescale, index);
                    let status = if before == after { "  REDUNDANT" } else { "" };
                    log::debug!(
                        "Hint application at {i:04}.{index:05}:  {before}  =>  {after}{status}  {:?}",
                        hint.minute
                    );

                    if prune {
                        // HACK to avoid duplication of pruning step - come up with bettwe way!
                        // TODO removing bad spans completely may be also useful
                        // Uh oh, pruning may be applied multiple times!!!
                        if let Some(prune) = hint.prune {
                            log::debug!(
                                "Hint application at {i:04}.{index:05}:  pruning {prune} minutes off end of span"
                            );
                            for _ in 0..prune {
                                span.minutes.pop();
                            }
                        }
                    }
                }
                if discard {
                    span.start = TapeTime::new(); // FIXME?
                }
            }
        }
    }

    // REFINE THIS!!!!::::
    /// NEW 2024-12-12
    /// Another, hopefully final, pass added to remove unnecessary gaps.
    pub fn reduce_gaps(&mut self) {
        let timescale = &self.timescale;

        // THIS MEGA TEST ROUTINE SHOULD GET RELAXED FOR PHASE1?
        fn test_strict(next: &Span, prev: &Span, prev_len: usize) -> Option<usize> {
            let prev_last = prev.minutes[prev_len - 1];
            let next_first = next.minutes[0];
            log::debug!(
                "try_merge: {:08} {:08}",
                prev_last.end_position(),
                next_first.position()
            );
            assert!(prev_last.end_position() < next_first.position());

            let gap_size = next_first.position() - prev_last.end_position();

            // calculate average samples/minute from lengths of bounding minutes
            // spm calculation could perhaps be made more robust by using two minutes on each side?
            let spm = prev_last.sample_count().midpoint(next_first.sample_count());

            // Test TWO potential fits, closest and 2nd closest:
            let (quot0, rem0) = (gap_size / spm, gap_size % spm);
            let (quot1, rem1) = (quot0 + 1, spm - rem0);

            //                println!("REDUCE GAPS: {gap_size:8}/{spm:4} {div:3} +/- {:3}% {test_1}", 100 * rem / spm);
            let test_a0 = quot0 > 0; // && rem_a / div_a < spm / 10;
            let test_a1 = quot1 > 0; // && rem_b / div_b < spm / 10;

            let percent_rem0 = rem0 * 100 / spm;
            let percent_rem1 = rem1 * 100 / spm;

            let offset = u32::try_from(prev_len + quot0).unwrap();
            let test_b0 = prev.start.test_continuity(next.start, offset);
            let offset = u32::try_from(prev_len + quot1).unwrap();
            let test_b1 = prev.start.test_continuity(next.start, offset);

            let test_c0 = prev.start.test_continuity_relaxed(next.start, offset);
            let test_c1 = prev.start.test_continuity_relaxed(next.start, offset);

            let test0 = test_a0 && test_b0.unwrap_or_default();
            let test1 = test_a1 && test_b1.unwrap_or_default();

            log::debug!(
                "REDUCE GAPS: {test_a0:5} {test_b0:5?} // {test_a1:5} {test_b1:5?} -- {percent_rem0:3} {percent_rem1:3}"
            );

            if test0 && test1 {
                panic!("how can both of these fit!?!?!");
            }
            if test0 {
                // Exact match
                Some(quot0)
            } else if test1 {
                // Exact macth after expanding gap
                Some(quot1)
            } else if test_a0 && test_c0 {
                // EXPERIMENTAL additions
                // Match within +/- 1 minute
                Some(quot0)
            } else if test_a1 && test_c1 {
                // Match within +/- 1 minute after expanding gap
                Some(quot1)
            } else {
                log::debug!("TEST {quot0} {quot1}");
                // none of them fit... MERGE THEM ANYWAY IF NEAT FIT??? TESTTESTTEST
                //if test_a1 && rrem_a < 10 { Some(div_a) }
                //else if test_b1 && rrem_b < 10 { Some(div_b) }
                //else { None }
                None // for phase2 stability!!! TODO TODO TODO
            }
        }

        let try_merge_strict = |next: &mut Span<'t>, prev: &mut Span<'t>| {
            let prev_len = prev.minutes.len();
            // FIXME test_more
            if let Some(div) = test_strict(next, prev, prev_len) {
                prev.append(next, prev_len, div, timescale);
                return true;
            }

            // test 2:
            let prev_len = prev.minutes.len() - 1; // TODO minutes should never be just one long
            // FIXME test_more
            if let Some(div) = test_strict(next, prev, prev_len) {
                prev.append(next, prev_len, div, timescale);
                return true;
            }

            // merging has failed
            false
        };

        // ----------------
        // NEW: USE THIS ONLY FOR GEN1

        // If one span has timing information and the other lacks it, we do
        // allow a merge as long the gap isn't too big (80 minutes) and
        // the alignment error as less than a rather generous 20%.

        fn test_relaxed(next: &Span, prev: &Span, prev_len: usize) -> Option<usize> {
            fn is_count_acceptable(count: usize) -> bool {
                count > 0 && count < 80
            }
            fn is_error_acceptable(error: usize) -> bool {
                error < 20
            }

            // only merge if one span has time and the other hasn't
            use crate::time::span_time::Completeness;
            if prev.start.is_complete(Completeness::Minutes)
                == next.start.is_complete(Completeness::Minutes)
            {
                return None;
            }

            let prev_last = prev.minutes[prev_len - 1];
            let next_first = next.minutes[0];
            log::debug!(
                "test_relaxed: {:08} {:08}",
                prev_last.end_position(),
                next_first.position()
            );
            assert!(prev_last.end_position() < next_first.position());

            let gap_size = next_first.position() - prev_last.end_position();

            // calculate average samples/minute from lengths of bounding minutes
            // spm calculation could perhaps be made more robust by using two minutes on each side?
            let spm = prev_last.sample_count().midpoint(next_first.sample_count());

            // Test TWO potential fits, closest and 2nd closest:
            let (count_a, error_a) = (gap_size / spm, gap_size % spm);
            let (count_b, error_b) = (count_a + 1, spm.strict_sub(error_a));
            let error_a = error_a * 100 / spm;
            let error_b = error_b * 100 / spm;

            //                println!("REDUCE GAPS: {gap_size:8}/{spm:4} {div:3} +/- {:3}% {test_1}", 100 * rem / spm);
            let count_test_a = is_count_acceptable(count_a);
            let count_test_b = is_count_acceptable(count_b);
            let error_test_a = is_error_acceptable(error_a);
            let error_test_b = is_error_acceptable(error_b);

            //log::debug! FIXME
            println!(
                "RED.GAP: \
                        {count_a:5} {error_a:3} -> {count_test_a:5} {error_test_a:5} // \
                        {count_b:5} {error_b:3} -> {count_test_b:5} {error_test_b:5}"
            );
            //            log::debug!("REDUCE GAPS: {count_test_a:5} // {count_test_b:5} -- {error_a:3} {error_b:3}");

            if count_test_a && error_test_a && error_a < error_b {
                Some(count_a)
            } else if count_test_b && error_test_b && error_b < error_a {
                Some(count_b)
            } else {
                None
            }
        }

        let try_merge_relaxed = |next: &mut Span<'t>, prev: &mut Span<'t>| {
            let prev_len = prev.minutes.len();

            // Try to merge both spans as they are
            if let Some(count) = test_relaxed(next, prev, prev_len) {
                prev.append(next, prev_len, count, timescale);
                return true;
            }

            // Try to merge both spans after removing last minute from first span
            let prev_len = prev.minutes.len() - 1;
            if let Some(count) = test_relaxed(next, prev, prev_len) {
                prev.append(next, prev_len, count, timescale);
                return true;
            }

            // merging has failed
            false
        };

        // ---------------------------
        // NEW: USE THIS ONLY FOR GEN1
        // Optional/experimental:
        // If two adjacent spans have no timing information whatsoever, we may still merge them,
        // but only if they align very well to within 10%.
        fn test_relaxed2(next: &Span, prev: &Span, prev_len: usize) -> Option<usize> {
            fn is_count_acceptable(count: usize) -> bool {
                count > 0 && count < 30
            }
            fn is_error_acceptable(error: usize) -> bool {
                error < 10
            }

            // only merge spans that don't have any timestamp at all
            use crate::time::span_time::Completeness;
            if prev.start.is_complete(Completeness::Minutes)
                || next.start.is_complete(Completeness::Minutes)
            {
                return None;
            }

            let prev_last = prev.minutes[prev_len - 1];
            let next_first = next.minutes[0];
            log::debug!(
                "test_relaxed: {:08} {:08}",
                prev_last.end_position(),
                next_first.position()
            );
            assert!(prev_last.end_position() < next_first.position());

            let gap_size = next_first.position() - prev_last.end_position();

            // calculate average samples/minute from lengths of bounding minutes
            // spm calculation could perhaps be made more robust by using two minutes on each side?
            let spm = prev_last.sample_count().midpoint(next_first.sample_count());

            // Test TWO potential fits, closest and 2nd closest:
            let (count_a, error_a) = (gap_size / spm, gap_size % spm);
            let (count_b, error_b) = (count_a + 1, spm.strict_sub(error_a));
            let error_a = error_a * 100 / spm;
            let error_b = error_b * 100 / spm;

            //                println!("REDUCE GAPS: {gap_size:8}/{spm:4} {div:3} +/- {:3}% {test_1}", 100 * rem / spm);
            let count_test_a = is_count_acceptable(count_a);
            let count_test_b = is_count_acceptable(count_b);
            let error_test_a = is_error_acceptable(error_a);
            let error_test_b = is_error_acceptable(error_b);

            //log::debug! FIXME
            println!(
                "RED.GAP: \
                        {count_a:5} {error_a:3} -> {count_test_a:5} {error_test_a:5} // \
                        {count_b:5} {error_b:3} -> {count_test_b:5} {error_test_b:5}"
            );
            //            log::debug!("REDUCE GAPS: {count_test_a:5} // {count_test_b:5} -- {error_a:3} {error_b:3}");

            if count_test_a && error_test_a && error_a < error_b {
                Some(count_a)
            } else if count_test_b && error_test_b && error_b < error_a {
                Some(count_b)
            } else {
                None
            }
        }

        let try_merge_relaxed2 = |next: &mut Span<'t>, prev: &mut Span<'t>| {
            let prev_len = prev.minutes.len();

            // Try to merge both spans as they are
            if let Some(count) = test_relaxed2(next, prev, prev_len) {
                prev.append(next, prev_len, count, timescale);
                return true;
            }

            // Try to merge both spans after removing last minute from first span
            let prev_len = prev.minutes.len() - 1;
            if let Some(count) = test_relaxed2(next, prev, prev_len) {
                prev.append(next, prev_len, count, timescale);
                return true;
            }

            // merging has failed
            false
        };

        // ---------------------------

        if self.timescale.has_24h_clock() {
            println!("reduce_gaps - 24h case");
            let prior_len = self.spans.len();
            self.spans.dedup_by(try_merge_strict);
            let reduction = prior_len.strict_sub(self.spans.len());
            println!("Span reduction (strict): {reduction}");
        } else {
            println!("reduce_gaps - 12h case");
            let mut threshold = 20;
            loop {
                let prior_len = self.spans.len();
                //self.normalize_thresholds_and_recalc_start_times(); // NEW
                self.spans.dedup_by(try_merge_strict); // TEST: skip dedup
                self.spans.dedup_by(try_merge_relaxed);
                self.spans.dedup_by(try_merge_relaxed2);
                self.prune_spans(threshold); // remove very short spans after first pass
                threshold += 20;
                // TODO remove spans only if no timestamp...

                self.apply_hints(false); // NEW
                println!("Reduction: {prior_len} {}", self.spans.len());
                if self.spans.len() == prior_len {
                    break;
                }
            }
        }
    }

    fn normalize_thresholds_and_recalc_start_times(&mut self) {
        let mut sum = 0.0;
        for span in &self.spans {
            sum += span.level_threshold;
        }
        let avg_threshold = sum / self.spans.len() as f32; // FIXME conversion

        for span in &mut self.spans {
            span.recalc_start(&self.timescale, avg_threshold);
        }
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
                    continue;
                }
                MergePoint::Gap => {
                    // non-mergeable gap detected -> break loop and return
                    // prune point, which may be ALL of it?!??
                    //println!("M0 gap detected: {i:3} {prune_point:?}");
                    //                    if prune_point.is_none() {
                    //                        prune_point = Some(0)   // FIXME simplify prune_point!!!
                    //                    }
                    //                    return prune_point
                    return Some(minutes_to_prune);
                }
                MergePoint::Merge(new_start) => {
                    // new minutes can be merged to existing span
                    merge_point = Some((i, new_start));
                    break;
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
            let rhs = &minutes[i + 1..]; // +1 because 1st minute was just handled specially
            assert!(Minute::consistency_check_slice(&span.minutes));
            span.minutes.extend_from_slice(rhs);
            assert!(Minute::consistency_check_slice(&span.minutes));
        } else {
            // new slice was entirely redundant
        }
        None
    }

    // internal: simply add a new span (not trying to merge)
    fn add_span(&mut self, minutes: &[Minute]) {
        // return of last Span is optional (debug temporary)

        if let Some(last) = self.spans.last() {
            let prev = last.end_position();
            let next = minutes[0].position();
            log::debug!("Adding spans: {:08} {:08}", prev, next);
            assert!(prev < next);
        }

        let threshold = est_threshold(minutes);
        let start = self.timescale.est_start(minutes, threshold);
        let span = Span::new(start, threshold, minutes);
        assert!(Minute::consistency_check_slice(&span.minutes));
        self.spans.push(span);

        // FIXME
        //let len = self.spans.len();
        //let start = start.display(&self.timescale);
        //log::debug!("Added span: {len:04} {start}");
    }

    /// The primary span picking method:
    /// Attempt to append freshly picked minutes to the list of picked spans.
    pub fn append_minutes(&mut self, picks: &MinutePicks) {
        for minutes in picks.group_iter() {
            //assert!(!minutes.is_empty());
            if minutes.is_empty() {
                continue;
            }; // FIXME should these even still exist at this stage? may be filtered out by iterator?

            // check for overlap here first...
            if let Some(last_span) = self.spans.last_mut() {
                // need to do a lot of tests here first to check if minutes is continuous etc
                if let Some(minutes_to_prune) = Self::simple_merge(last_span, minutes) {
                    // no merge between spans: add a new span, pruning off any potentially
                    // overlapping minutes at the start of the new span
                    assert!(minutes_to_prune < minutes.len());
                    let subset = &minutes[minutes_to_prune..];
                    self.add_span(subset);
                } else {
                    // spans did get merged: no need to add a new span
                    // Update start time
                    //let timescale = &self.timescale;
                    //let before = last_span.start.display(timescale);
                    let threshold = est_threshold(&last_span.minutes);
                    let start = self.timescale.est_start(&last_span.minutes, threshold);
                    last_span.start = start;
                    last_span.level_threshold = threshold;
                }
            } else {
                self.add_span(minutes);
            }
        }
    }

    pub fn picks(self) -> SpanPicks<'t> {
        SpanPicks {
            spans: self.spans.clone(),
            end_position: self.end_position.unwrap(), // TODO
                                                      //timescale: self.timescale.clone()
        }
    }

    /// Return end position of last successfully decoded minute.
    #[must_use]
    pub fn end_position(&self) -> Option<usize> {
        if let Some(span) = self.spans.last()
            && let Some(minute) = span.minutes.last()
        {
            return Some(minute.end_position());
        }
        None
    }
}
