//! Generic instrument status related meta-data
//!
//! * System boots
//! * Clock (re-)synchronization events
//! * Clock status entries
//!   Anything that gives information on whether a clock was locked... etc.
//!   - Guralp "Clock check" entries
//!   - REF TEK "DISCREPANCY" entries
//!


use crate::util::time::Time;
use crate::util::duration::Difference;


/// A Clock relevant event.
///
/// This may be an actual clock related event, such as a clock re-synchronization, or a more
/// general event which influences the system clock's accuracy, such as a reboot event.
pub trait ClockEvent {
    /// Return the (new) time at which this event has been recorded.
    fn time(&self) -> Time;
    /// For events that change system time, return the time of the event according to
    /// the (old) clock before it has been changed.
    fn old_time(&self) -> Time {
        self.time()
    }
    /// returns difference between old and new time if any
    fn difference(&self) -> Difference {
        Difference::from_times(&self.old_time(), &self.time())
    }

    /// Return whether this event indicates that the (new) time may be considered reliable.
    fn reliable(&self) -> bool {
        false
    }
}
