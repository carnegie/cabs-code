//! Time channel decoding and interpretation.
//!
//! Each Carnegie Analog Broadband Seismograph (CABS) tape has one time
//! channel recorded onto tape track number five. The time channel's signal
//! primarily consists of a sequence of second pulses; their duration and
//! amplitude varied to add minute marks and BCD encoded time stamps for every
//! minute. In addition, two different large amplitude sine waves are
//! superimposed onto sections of the signal to indicate the starts of hours
//! and days.
//!
//! The unusual combination of digital and analog aspects of the time code
//! format, along with the fact that this signal is often less-than perfectly
//! recorded, makes for some interesting decoding challenges. This library
//! approaches this problem by by processing the signal in multiple steps:
//!
//! 1. Identify flank-candidates.
//!
//!    The raw (time derivated) signal is scanned for spikes, which might
//!    correspond to rising or falling pulse flanks in the original
//!    (integrated) signal. This is done in multiple sub-steps:
//!
//!    1. First a moving Savitsky-Golay filter is applied, which smoothes and
//!       derivates the signal. (Looking at the 2nd derivative now.) Optimum
//!       filter coefficients were found through trial-and-error; the exact
//!       filter behavior does not matter as long the filter is strictly
//!       acausal and its output more-or-less corresponds to the first
//!       derivative of the raw signal, i.e. the 2nd derivative of the
//!       original signal.
//!
//!       The locations of pulse flanks in the original signal should show up
//!       as zero crossings in this filtered signal. The algorithm makes note
//!       of all candidate zero crossings along with their immediate previous
//!       and following maxima; the latter may be used to characterize the
//!       polarity and significance of each zero crossing.
//!
//! 2. Select rising second pulse flanks and determine effective sampling
//!    rate.
//!
//!    1. ...
//!
//!    2. also noted
//!
//!       of which hopefully most will correspond to extrema in the raw
//!       signal.
//!
//!    This is done by first applying a smoothing and differentiating filter
//!    to the signal, then picking all zero-crossings in this derived signal.
//!
//! 2. Identify and characterize second pulses.
//!
//! 3. Identify and characterize minutes.
//!
//! 4. Group minutes into continuous time spans and estimate their start
//!    times.

//pub mod span_picks2; // EXPERIMENTAL
mod rate_est;
pub use rate_est::RateEst;

mod flank_picker;
mod flank_picks;

mod pulse_filter;
mod pulse_picker;
mod pulse_picks;

mod minute_picker;
mod minute_picks;
mod minute_stamp;
mod minute_stamper;

mod span_picker;
mod span_picks;
mod span_time;

mod timescale;
pub use timescale::TapeTimescale;

pub use flank_picker::FlankPicker;
pub use flank_picks::{Flank, FlankParam, FlankPicks};
pub use minute_picker::MinutePicker;
pub use minute_picks::{MergePoint, Minute, MinutePicks}; // TODO: MergePoint inside minute_picks??
pub use minute_stamp::Stamp;
pub use minute_stamper::MinuteStamper;
pub use pulse_filter::{delay, filter};
pub use pulse_picker::PulsePicker;
pub use pulse_picks::{Pulse, PulseGroup, PulsePicks, PulseWeight};
pub use span_picker::SpanPicker;
pub use span_picks::{Span, SpanPicks};

use crate::config::Hint;
use crate::config::Tear;

/// Internal constant: Target rate for preliminary resampling.
///
/// Note: Pick a rate close to or higher than the expected effective sampling rate
/// to avoid potential aliasing; on the other hand, slight aliasing won't be disastrous
/// here, as this the output of the resampling is only used temporarily to estimate some
/// rather crude stats - this is independent of the final resampling that may happen at
/// a different rate.
///
/// TODO: this could be changed from a hardwired value to a tweakable parameter.
/// Also, a higher value may be beneficial to reduce the risk of aliasing.
const RESAMPLING_RATE: usize = 100;

/// Internal constant: Assumed 'boundary' location between adjacent second pulses
/// within the preliminarily resampled time signal.
///
/// This is set to a fraction of the `RESAMPLING_RATE` corresponding to the distance
/// from the start of a second-pulse, where this pulse has likely ended, but its
/// following pulse has not yet started. Via trial-and-error, a boundary placement
/// at 4/5th of second-pulse spacing, i.e. the `RESAMPLING_RATE`, was found to
/// deliver robust results.
const PULSE_BOUNDARY: usize = RESAMPLING_RATE * 4 / 5;

pub struct PickBuf<'a, 't> {
    pub flank_picker: FlankPicker<'a>,
    pub pulse_picker: PulsePicker<'a>,
    pub minute_picker: MinutePicker<'a>,
    pub span_picker: SpanPicker<'a, 't>,
}

impl<'a, 't> PickBuf<'a, 't> {
    pub fn new(timescale: &'a TapeTimescale<'t>, hint: Vec<Hint>, tears: Vec<Tear>) -> Self {
        let clock = &timescale.clock;
        PickBuf {
            flank_picker: FlankPicker::new(clock),
            pulse_picker: PulsePicker::new(clock),
            minute_picker: MinutePicker::new(clock),
            span_picker: SpanPicker::new(timescale, hint, tears),
        }
    }

    pub fn set_log_status(&mut self, log_active: Option<usize>) {
        self.flank_picker.set_log_status(log_active);
        self.pulse_picker.set_log_status(log_active);
        self.minute_picker.set_log_status(log_active);
    }

    pub fn picks(self) -> SpanPicks<'t> {
        self.span_picker.picks()
    }
}
