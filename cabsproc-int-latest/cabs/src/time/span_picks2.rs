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


pub struct Break {   // Break is a better word than gap since there may be data in it
    position: usize,
    len: usize
}
