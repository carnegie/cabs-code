use crate::util::Time;
use crate::util::rate::Rate;
use crate::util::duration::Duration;

use std::borrow::Borrow;  // XXX NEW

/// Fragment like object.
///
/// Objects implementing this trait behave like time series fragments.
pub trait Fragmentlike: Serieslike + Ord + Eq + Clone + Borrow<Time> {
}


/// Time series like object.
///
/// Objects that implement this trait have a start time and a number of evenly
/// spaced samples. The trait provides some default convenience functions that,
/// based on this information plus an externally provided sampling rate,
/// calculate the duration of the time series, as well as its mid and end times.
pub trait Serieslike {
    fn start(&self) -> Time;
    fn samples(&self) -> usize;

    #[inline]
    fn end(&self, rate: Rate) -> Time {
        Duration::from_samples(rate, self.samples()).add_to_time(&self.start())
    }

    #[inline]
    fn mid(&self, rate: Rate) -> Time {
        Duration::from_samples(rate, self.samples() / 2).add_to_time(&self.start())
    }

    #[inline]
    fn duration(&self, rate: Rate) -> Duration {
        Duration::from_samples(rate, self.samples())
    }

    fn get_data(&self, buf: &mut Vec<f64>, start: Time, samples: usize, rate: Rate);
//    fn get_data2(&self, buf: &mut [f64], start: Time, rate: Rate);
}
