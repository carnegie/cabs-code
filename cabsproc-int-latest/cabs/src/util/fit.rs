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



// ==========================


#[derive(Clone, Debug)]
pub struct Fit2<P: std::fmt::Debug, D: std::fmt::Debug> {
    parameter: P,
    stats: D,
    unique: bool
}

impl<P: std::fmt::Debug, S: std::fmt::Debug + Default> Fit2<P, S> {
    pub fn new(parameter: P) -> Fit2<P, S> {
        Fit2 {
            parameter,
            stats: S::default(),
            unique: true
        }
    }

    pub fn parameter(self) -> P {
        self.parameter
    }

    pub fn stats_mut(&mut self) -> &mut S {
        &mut self.stats
    }

    pub fn stats(&self) -> &S {
        &self.stats
    }

    pub fn unique(&self) -> bool {
        self.unique
    }

    // use this fit to try to improve other fit:
    pub fn improve_best(self, best: &mut Option<Self>, f: impl Fn(&S) -> isize) {
        if let Some(best) = best {
            let this_metric = f(&self.stats);
            let best_metric = f(&best.stats);
            if this_metric == best_metric {
                best.unique = false;
                return
            }
            println!("CMPFIT: {this_metric} {best_metric}");
            if this_metric > best_metric {
                return
            }
        }
        *best = Some(self);
    }
}
