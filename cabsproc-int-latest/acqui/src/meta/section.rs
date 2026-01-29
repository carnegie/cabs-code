use super::{Serieslike, Fragmentlike};

use crate::util::duration::Difference;
use crate::util::{Time, Rate};
use std::rc::Rc;
use std::collections::BTreeSet;
use std::collections::BTreeMap;  // why? -> for section?!


/// A continuous section of a time series.
///
/// `Fragment` may be also a good name for fragment/Chunk!
/// A `Segment` may be composed of multiple `Fragment`s, meaning that it may
/// refer to data distributed over multiple sources, be it different parts of a single input file,
/// multiple input files, or even multiple input files in different formats. The only defining characteristic
/// of a `Segment` is that it forms a single, *continuous* time series.
#[derive(Debug, Clone)]
pub struct Segment<S: Fragmentlike> {
    pub start: Time,
    pub samples: usize, // keeping track of total size!
    pub fragments: BTreeSet<Rc<S>>, // really Rc, or own them?
}

impl<S: Fragmentlike> Serieslike for Segment<S> {
    fn start(&self) -> Time {
        self.start
    }

    fn samples(&self) -> usize {
        self.samples
    }

    fn get_data(&self, buf: &mut Vec<f64>, start: Time, samples: usize, rate: Rate) {
        // NAIVE: linear search
        for f in self.fragments.iter() {
            f.get_data(buf, start, samples, rate);
        }
    }
}

// ===================================================

impl<S: Fragmentlike> Segment<S> {
    pub fn first(&self) -> &S {
        let first = self.fragments.iter().next();
        first.unwrap().as_ref()     // having no fragments at all is an error
    }

    /// Attempt to append a `Fragment` to this `Segment`.
    ///
    /// A `Fragment` is only accepted for appending, if its start time is continuos with this
    /// `Segment`s end time. The return value indicates whether appending was successful.
    pub fn push(&mut self, rate: Rate, fragment: &Rc<S>) -> bool {
        if fragment.start() == self.end(rate) {
            self.fragments.insert(fragment.clone());
            self.samples += fragment.samples();
            return true;
        }
        false
    }

    /// Create a new `Segment` with one initial `Fragment`.
    pub fn from_fragment(fragment: &Rc<S>) -> Segment<S> {
        let mut segment = Segment {
            start: fragment.start(),
            samples: fragment.samples(),
            fragments: BTreeSet::new(),
        };
        segment.fragments.insert(fragment.clone());
        segment
    }

    /// Create an entire set of Segments from a set of Fragments.
    pub fn build(rate: Rate, fragments: &BTreeSet<Rc<S>>) -> BTreeMap<Time, Segment<S>> {
        let mut segments = BTreeMap::<Time, Segment<S>>::new();
        'outer: for fragment in fragments.iter() {
            for segment in segments.values_mut() {
                if segment.push(rate, fragment) {
                    // test, if a merger might be possible?
                    continue 'outer;
                }
            }
            segments.insert(fragment.start(), Segment::from_fragment(fragment));
        }
        segments
    }


    pub fn check_for_leap(rate: Rate, segments: &mut BTreeMap<Time, Segment<S>>) {
        let mut prev: Option<Time> = None;

        for s in segments.iter_mut() {
            if let Some(t0) = prev {
                let t1 = s.1.start;  // following start time
                let delta = Difference::from_times(&t0, &t1);

                println!("DELTA: {t0} -> {t1} => {delta}");
                // HACK:
                if delta == Difference::from_s(0) {
                    s.1.start = t0; // really make it zero?!
                }
                println!("DELTZ: {t0} -> {t1} => {delta}");
            }
            prev = Some(s.1.end(rate));
        }
    }


    pub fn check_for_overlaps(rate: Rate, segments: &BTreeMap<Time, Segment<S>>) {
        let mut prev: Option<(&Time, &Segment<S>)> = None;

        for s in segments.iter() {
            if let Some(p) = prev {
                let t0 = p.1.end(rate);  // prev end time
                let t1 = s.1.start;  // following start time

                println!("section cmp: {t0} <? {t1}");
                if t0 == t1 {    // this should never happen!
                    println!("    section cmp: MATCH!");
                    println!("           {} -> {t0}", p.1.start);
                    println!("        vs {t1} -> {}", s.1.end(rate));
                }
                if t0 > t1 {     // this can happen before clock correction, should not happen afterwards
                    println!("    section cmp: OVERLAP!");
                    println!("           {} -> {t0}", p.1.start);
                    println!("        vs {t1} -> {}", s.1.end(rate));
                }
            }
            prev = Some(s);
        }
    }


    pub fn remove_overlaps_rev(rate: Rate, segments: &BTreeMap<Time, Segment<S>>) -> BTreeMap<Time, Segment<S>> {
        let mut cleaned = BTreeMap::<Time, Segment<S>>::new();
        println!("REV");
        let mut last: Option<(&Time, &Segment<S>)> = None;
        for this in segments.iter().rev() {
            if let Some(ref mut last) = last {
                let t0 = this.1.end(rate);  // this one's end time
                let t1 = last.1.start;  // last one's start time

                println!("    cons: {} -- {}", this.1.start, this.1.end(rate));

                // println!("section cmp: {} <? {}", t0, t1);
                use std::cmp::Ordering;
                match t0.cmp(&t1) {
                    Ordering::Greater => {
                        // this can happen before clock correction, should not happen afterwards
                        println!("    section cmp: OVERLAP!");
                        println!("           {} -> {}", this.1.start, t0);
                        println!("        vs {} -> {}", t1, last.1.end(rate));
                    },
                    Ordering::Less => {
                        println!("ins: {} -- {}", this.1.start, this.1.end(rate));
                        cleaned.insert(this.1.start, this.1.clone());
                        *last = this;
                    },
                    Ordering::Equal => {
                        // this should never happen!
                        println!("    section cmp: MATCH!");
                        println!("           {} -> {}", this.1.start, t0);
                        println!("        vs {} -> {}", t1, last.1.end(rate));
                    }           
                }
            } else {
                println!("ins: {} -- {}", this.1.start, this.1.end(rate));
                cleaned.insert(this.1.start, this.1.clone());
                last = Some(this);
            }
        }
        cleaned
    }



    pub fn remove_overlaps_nt(rate: Rate, segments: &BTreeMap<Time, Segment<S>>) -> BTreeMap<Time, Segment<S>> {
        // new approach: sort from largest to smallest
        // for each: test whether it overlaps with any already copied out
        // of not: copy it
        use std::cmp::{min, max};

        let mut temp = BTreeMap::<usize, Segment<S>>::new();
        for (_, segment) in segments.iter() {
            let len = segment.samples;
            temp.insert(len, segment.clone());
        }

        let mut cleaned = BTreeMap::<Time, Segment<S>>::new();

        println!("REMOVE-OVERLAPS-NT");
        for this in temp.iter().rev() {

            // overlap test
            let t = (this.1.start, this.1.end(rate));
            let mut overlaps = false;
            'test: for (_, that) in cleaned.iter() {
                let s = (that.start, that.end(rate));
                if max(t.0, s.0) <= min(t.1, s.1) {
                    overlaps = true;
                    break 'test
                }
            }

            // no overlap: good to insert
            if !overlaps {
                cleaned.insert(this.1.start, this.1.clone());
            } else {
                // report that we kicked one segment out
                println!("Removed overlapping segment {} -- {}",
                         this.1.start, this.1.end(rate));
            }
        }
        cleaned
    }








    pub fn remove_overlaps_fwd(rate: Rate, segments: &BTreeMap<Time, Segment<S>>) -> BTreeMap<Time, Segment<S>> {
        let mut cleaned = BTreeMap::<Time, Segment<S>>::new();

        let mut prev: Option<(&Time, &Segment<S>)> = None;
        for this in segments.iter() {
            if let Some(ref mut prev) = prev {
                let t0 = prev.1.end(rate);  // this one's end time
                let t1 = this.1.start;  // last one's start time

                println!("section cmp: {t0} <? {t1}");

                use std::cmp::Ordering;
                match t0.cmp(&t1) {
                    Ordering::Greater => {
                        // this can happen before clock correction, should not happen afterwards
                        println!("    section cmp: OVERLAP!");
                        println!("           {} -> {}", prev.1.start, t0);
                        println!("        vs {} -> {}", t1, this.1.end(rate));
                    },
                    Ordering::Less => {
                        cleaned.insert(*prev.0, prev.1.clone());
                        *prev = this;    
                    },
                    Ordering::Equal => {
                        // this should never happen!
                        println!("    section cmp: MATCH!");
                        println!("           {} -> {}", prev.1.start, t0);
                        println!("        vs {} -> {}", t1, this.1.end(rate));
                    }
                }
            } else {
                prev = Some(this);
            }
        }
        if let Some(prev) = prev {
            cleaned.insert(*prev.0, prev.1.clone()); // to insert last segment
        }

        cleaned
    }
}


// ==============================================================================================


/// A continuous section of a time series.
///
/// A `Section` may be composed of multiple `Fragment`s, meaning that it may refer to data
/// distributed over multiple sources, be it different parts of a single input file, multiple input
/// files, or even multiple input files in different formats. The only defining characteristic of a
/// `Section` is that it forms a single, *continuous* time series.
#[derive(Debug, Clone)]
pub struct Section<F: Fragmentlike> {
    pub start: Time,
    pub samples: usize, // keeping track of total size!
    pub segments: BTreeMap<Time, Rc<Segment<F>>>, // really Rc, or own them?
}

impl<F: Fragmentlike> Serieslike for Section<F> {
    fn start(&self) -> Time {
        self.start
    }

    fn samples(&self) -> usize {
        self.samples
    }

    // HACK:
    fn get_data(&self, buf: &mut Vec<f64>, start: Time, samples: usize, rate: Rate) {
        // NAIVE: linear search
        for (_, s) in self.segments.iter() {
            s.get_data(buf, start, samples, rate);
        }
    }
}

impl<F: Fragmentlike> Section<F> {
    // pub fn first(&self) -> &S {
    // let first = self.fragments.iter().next();
    // first.unwrap().as_ref()     // having no fragments at all is an error
    // }
    //

    pub fn push(&mut self, rate: Rate, segment: &Rc<Segment<F>>) -> bool {
        if segment.start() == self.end(rate) {
            self.segments.insert(segment.start(), segment.clone());
            self.samples += segment.samples();
            return true;
        }
        false
    }

    pub fn from_segment(segment: &Rc<Segment<F>>) -> Section<F> {
        let mut section = Section {
            start: segment.start(),
            samples: segment.samples(),
            segments: BTreeMap::new(),
        };
        section.segments.insert(segment.start(), segment.clone());
        section
    }
}
