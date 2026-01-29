use super::span_picks::*;


pub struct SpanPicks {
    pub spans: Vec<(Break, Span)>,
    pub remainder: Break
}

impl SpanPicks {

    pub fn new2(len: usize) -> Self {
        Self {
            spans: Vec::new(),
            remainder: Break {
                position: 0,
                len
            }
        }
    }


    // Ooooh complex:
    pub fn add_span(&mut self, span: Span) {
        let len = span.position() - self.remainder.position; // TODO checked sub!
        let rem_len = self.remainder.position + self.remainder.len - span.end_position(); // TODO checked sub!
        let gap = Break {
            position: self.remainder.position,
            len
        };
        self.remainder.position = span.end_position();
        self.remainder.len = rem_len;
        self.spans.push((gap, span));
    }


}





// alternate between "good" and "bad" spans...

/* Want to be able to plot something like this:

041064857  296 17:39  259:17:39 -
041071937  296 17:40  259:17:40 -
-------------------------------- Gap  #0001
gap size on tape: 816414 samples (~117.5 minutes)
gap clock jump: +25 minutes      [this line only printed if clock decoded before and after]
-------------------------------- Span #0001
041889351  296 18:05  259:18:05 +
041896393  296 18:06  259:18:06 +
041903421  296 18:07  259:18:07 +
-------------------------------- Gap  #0002
gap size on tape: 816414 samples (~117.5 minutes)   [need to save total # samples!!!]


===
for hinting, gaps would also need to be addressed by sample number
[[hint.gap]]
position = 41880000
handle = fill_interpolated  // okay to merge surrounding spans via interpolation 
       = split_at_position .. something like this.. perhaps
       = append_to_preceding_span // # minutes to extend each span (?)
       = prepend_to_succeeding_span

also, way to write out gap stuff beforehand?

any gaps that remain should be written out RAW (?) for review
*/



/*
pub enum Span2 {
    Decoded(DecodedSpan),
    UndecodedSpan // how to split this?
}

// OR:
pub struct Span3 {
    pred: Option<Gap>, // parts added at beginning (hmm)
    decoded_span: Span, //the actual span data....
    succ: Option<Gap> // parts added at end (hmm)
    // butbut... could still have actual gaps inbetween.
}

// Jump? Discontinuity ? BREAK!
pub struct Gap {   // not truly a Gap but rather an UnstampedSpan
    position: usize,
    len: usize, // or end position or such... AAAND...that's pretty much it
    rate: Option<EffectiveRate>,
    // may be able to assign stuff here too???
}
*/



pub struct Break {   // Break is a better word than gap since there may be data in it
    position: usize,
    len: usize
}
