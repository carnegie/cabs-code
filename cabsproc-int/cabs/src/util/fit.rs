// ------------------------------------------------

// P can be just about anything - it's just carried around by Fit.
// generalising misfit may be more complicated:
// misfit must to be comparable (PartialOrd may be sufficient),
// provide either Add or AddAssign, and provide for a zero element (Default sufficient?)
// finally, for count, any generalization may not be meaningful, u32 or usize are
// the only things that make sense here

#[derive(Clone, Debug)]
pub struct Fit<P: std::fmt::Debug> {
    pub parameter: P,
    pub misfit: u32,
    pub count: u32,   // count of data points used to calculate misfit
    // if a 'best' fit, is this result duplicate, or one of multiple equally good results?
    pub duplicate: usize
}

impl<P: std::fmt::Debug> Fit<P> {
    pub fn new(parameter: P) -> Fit<P> {
        Fit { parameter, misfit: 0, count: 0, duplicate: 0 }
    }

    pub fn add_misfit(&mut self, misfit: Option<u32>) {
        if let Some(misfit) = misfit {
            self.misfit += misfit;
            self.count += 1;    
        }
    }

    pub fn try_to_improve(self, other: &mut Option<Self>) {
        //println!("{self:?} {other:?}");
        if self.count == 0 {
            return
        }
        if let Some(other) = other {
            assert_eq!(other.count, self.count);
            if other.misfit < self.misfit {
                return // optimize for lowest misfit first
            } else if other.misfit == self.misfit {
                other.duplicate += 1; // indicate non-unique misfit value
                /*if other.count > self.count {
                    return // tie breaker for equal misfit: optimize for highest count
                } else if other.count == self.count {
                    other.duplicate += 1;
                    return    
                }*/
            }
        }
        *other = Some(self);
    }
}
