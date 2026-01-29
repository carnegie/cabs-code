//! Definition of type `Minute` to represent a minute decoded from the time signal.

use super::Stamp;
use super::Pulse;


/// Experimental type for classifying merge points
pub enum MergePoint {  // MergeResult
    /// lhs minute ends at start of rhs minute
    Merge(usize),
    /// lhs minute is later or identical to rhs minute
    Overlap,
    /// lhs minute ends before start of rhs minute
    Gap
}

impl MergePoint {
    const TOLERANCE_FRAC: usize = 5; // 1/5th of sample rate as tolerance

    /// Test if two minutes are continuous.
    #[must_use] pub fn try_merge(lhs: &Minute, rhs: &Minute) -> MergePoint {
        // TODO only uses rhs first tick to calculate tolerance
        // - may expand to average over rhs and lhs ticks?
        let tol = rhs.ticks[0] as usize / Self::TOLERANCE_FRAC;
        
        let lhs_end = lhs.end_position();
        let rhs_start = rhs.position();

        if lhs_end + tol < rhs_start {
            Self::Gap
        } else if rhs_start + tol < lhs_end {
            Self::Overlap
        } else {
            let merge_point = lhs_end;
            Self::Merge(merge_point)
        }
    }
}

// ----------------

type MinuteTick = u32; // FIXME!!!


/// A picked minute.
#[derive(Clone, Copy)]
pub struct Minute {
    /// Sample number corresponding to the start (0th second mark) of this minute.
    position: usize,
    /// The minute's timestamp, if available.
    pub stamp: Stamp,
    /// Sample numbers for seconds within the minute, counted relative to the
    /// start of the minute. The '0th' second at the start of the minute is
    /// not included, as it would always have the value 0. However, the
    /// '60th' second, i.e. the '0th' second of the following minute, is included
    /// to provide full information in case this is the last minute of a continuous
    /// segment, and also to provide some redundancy for internal consistency checks.
    ticks: [MinuteTick; 60],
    /// Flag to indicate whether the seconds of this minute are based entirely
    /// on interpolation. (could perhaps also be encoded inside the stamp instead?)
    /// FIXME not used anymore??? (merged into mark?)
    pub ticks_interpolated: bool,
    pub mark: bool // DEBUG
}



impl Minute {

    /// Returns ticks of this minute. -- only used in interpolator
    #[must_use] pub fn ticks(&self) -> &[MinuteTick] {
        &self.ticks[..]
    }


    /// Equality test with tolerances
    /// Used to identify overlapping minutes when transforming groups into spans.
    /// FIXME: currently it's actually requiring EXACT match without any tolerance
    #[must_use] pub fn nearly_eq(&self, other: &Minute) -> bool {
        self.position == other.position && self.ticks == other.ticks
        // no need to check filler? stamp?
    }


    /// Set start position of a minute without changing posiiton of its other tick marks.
    ///
    /// TODO: this should not be necessary!! Or if it is, it may require some
    /// consistency checking.
    pub fn set_position(&mut self, position: usize) {
        log::debug!("Set position {} -> {}", self.position, position);
        for tick in &mut self.ticks {
            // FIXME variable conversions in here are messy
            let new_tick = self.position + usize::try_from(*tick).unwrap() - position;
            *tick = MinuteTick::try_from(new_tick).unwrap();
        }
        self.position = position;
    }


    /// Returns start position of minute.
    #[must_use] pub fn position(&self) -> usize {
        self.position
    }

    /// Returns end position of minute. (TODO perhaps rename to `end_position`?)
    #[must_use] pub fn end_position(&self) -> usize {
        self.position + self.sample_count()
    }

    /// Returns length of a minute in samples
    #[must_use] pub fn sample_count(&self) -> usize {
        // FIXME conversion
        usize::try_from(self.ticks[59]).unwrap()
    }

    /// Build a minute from a number of seconds.
    #[must_use] pub fn from_marks(marks: &[Pulse], stamp: Stamp, position: usize) -> Minute {
        assert!(marks.len() > 60);

        let start_offset = marks[0].offset;

        let mut minute = Minute {
            position: position + start_offset,            // FIXME what is this offset doing here WED1
            stamp,  // TODO make selectable!
            ticks: [0; 60],
            ticks_interpolated: false,
            mark: false // DEBUG
        };

        for (tick, mark) in minute.ticks.iter_mut().zip(marks.iter().skip(1)) {
            let val = mark.offset - start_offset; // may check against underflow?
            if val > usize::from(u16::MAX) {
                println!("{start_offset} {val} exceeds max value {}", mark.offset);
                minute.mark = true;
            }
            *tick = MinuteTick::try_from(val).unwrap();
        }

        /*for (i, tick) in minute.ticks.iter_mut().enumerate() {
            let offset = marks[i + 1].offset;
            // FIXME conversion
            *tick = MinuteTick::try_from(offset - start_offset).unwrap(); // let program crash if this doesn't fit?!
        }*/
        assert!(minute.is_consistent());
        minute
    }


    /// Creates a filler minute from a start and end sample,
    /// filling internal seconds via linear interpolation.
    #[must_use] pub fn filler(position: usize, end_position: usize, is_marker: bool) -> Minute {
        // FIXME HACK:
        let stamp = if is_marker {
            Stamp::from_markers(is_marker, false)
            // true or false?
        } else {
            Stamp::INVALID
        };

        let mut minute = Minute {
            position,
            stamp,
            ticks: [0; 60],
            ticks_interpolated: true,
            mark: false // DEBUG
        };
        // TODO turn following into integer arithmetic
        let scale = (end_position - position) as f64 / 60.0;
        for (i, tick) in minute.ticks.iter_mut().enumerate() {
            // FIXME conversion - needs to include TEST
            *tick = (scale * (i + 1) as f64).round() as MinuteTick;
        }
        assert!(minute.is_consistent());
        minute
    }


    /// Return sample offset corresponding to the requested second.
    #[must_use] pub fn second_offset(&self, second: usize) -> usize {
        // make subroutine: get tick?
        assert!(second <= 60);
        let tick = if second == 0 { 0 } else { self.ticks[second - 1] };
        // FIXME conversion
        self.position + usize::try_from(tick).unwrap()
    }


    // TODO: make internal and assert on all minute creations
    #[must_use]
    fn is_consistent(&self) -> bool {
        // add check against rate range???
        for t in self.ticks.windows(2) {
            if t[0] >= t[1] {
                return false
            }
        }
        true
    }

    /// Perform a consistency check on all minutes within a slice.
    #[must_use]
    pub fn consistency_check_slice(minutes: &[Minute]) -> bool {
        // add inner check??
        for w in minutes.windows(2) {
            let (lhs, rhs) = (&w[0], &w[1]);
            if lhs.position + lhs.sample_count() != rhs.position {
                return false
            }
        }
        true
    }

}



/*impl fmt::Display for Minute {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // what is the following???:   FIXME FIXME FIXME
        //let test = (23, 1);
        //let test_result = self.stamp.test_hour(test.0, test.1);
        let test_result = 0; // HACK FIXME

        let filler = if self.filler { " <" } else { "" };

        write!(f, "{:08} # {} {:?}{}", self.position, self.stamp, test_result, filler)
        //write!(f, "{:08} # {}", self.start, self.stamp)
    }
}*/



// ===================================

/// Result of a `MinutePicker::pick` run: An immutable view onto the picked
/// minutes held inside of the `MinutePicker` work buffer.
pub struct MinutePicks<'a> {
    pub minutes: &'a [Minute],
    pub groups: &'a [std::ops::Range<usize>]
}

impl MinutePicks<'_> {
    /// Returns an iterator over picked minute groups.
    #[must_use] pub fn group_iter(&self) -> MinuteGroupIter<'_> {
        MinuteGroupIter {
            minutes: self.minutes,
            groups: self.groups,
            index: 0
        }
    }
}

/// Iterator over picked minute groups.
pub struct MinuteGroupIter<'a> {
    minutes: &'a [Minute],
    groups: &'a [std::ops::Range<usize>],
    index: usize,
}

impl<'a> Iterator for MinuteGroupIter<'a> {
    type Item = &'a [Minute];
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.groups.len() {
            return None
        }        
        self.index += 1;
        Some(&self.minutes[self.groups[self.index - 1].clone()])
    }
}
