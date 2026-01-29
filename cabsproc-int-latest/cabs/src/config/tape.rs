// Time zone offset
//
// Most Carnegie Broadband Seismograph station clocks were set to UTC, but
// there are a number of exceptions, where station clocks were set to local
// civil time instead - either on a permanent, per station basis, or
// temporarily due to operator error. Therefore, a tape's applicable time
// offset must be provided as meta-data for proper time code interpretation.
//
// A time offset is defined as "an amount of time subtracted from or added to
// Coordinated Universal Time (UTC) time to get the current civil time,
// whether it is standard time or daylight saving time (DST)" (Wikipedia).
// This means that to get from civil time back to UTC, one needs to *subtract*
// the time offset from the civil time.
//
// Note that time offset removal just represents a remapping of station time
// stamps into another time zone; it does not yet represent a station clock
// correction, as the resulting time stamps are still one-to-one tied to the
// raw station clock readings.

// Time offsets, one may encounter with this dataset:
// Peru (CUS, TRU)          -05:00 (no DST, except in 1986/87)
// Chile, continental (TCC) -04:00 (varying DST rules, in most years)
// Papua New Guinea (PMG)   +10:00 (no DST)
// Iceland (AKU)            +00:00 (no DST)
// Japan (KMU, MAT, SWU)    +09:00 (no DST)
// US, eastern (DTM)        -05:00 (DST rules all the time)

use serde::Deserialize;
use serde::Serialize;
use super::Clock;
use super::Epoch;

/// Metadata configuration
///
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Digitization {
    /// Playback head used. Used to populate location code.
    #[serde(alias = "head")]
    pub playback_head: String,
    /// Layout specification
    #[serde(alias = "layout")]
    pub channel_layout: String,
    /// Location of tape raw data
    #[serde(alias = "source")]
    pub raw_data: Option<String>
}


/// Tape description
///
/// This is tape-specific meta-data that cannot be derived from the tape's
/// content, but should be found written on its label.
#[derive(Clone, Deserialize, Debug)]
pub struct Tape {
    /// Catalog number
    pub catalog_number: u16,
    /// Station code
    pub station_code: String,
    /// Reel number
    pub reel_number: u16,
    /// Clock configuration (hardware generation and signal shape parameters)
    pub clock: Clock,
    /// Epoch information (start year, start month, optional utc_offset)
    pub epoch: Epoch,
}


/// Time decoding hint
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Hint {
    pub position: usize,
    pub day: Option<u16>,
    pub cycle: Option<Cycle>,
    pub hour: Option<u16>,
    pub minute: Option<u16>,
    pub prune: Option<u32>,
    pub discard: Option<bool>
}

/// Known tear
#[derive(Clone, Deserialize, Serialize, Debug)]
pub struct Tear {
    pub position: usize,
}



#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[repr(u32)]
pub enum Cycle {
    AM = 0, PM = 1
}


// ===================

