//! SEED data blockettes.
//!
//! These are blockettes that may appear within SEED data records. Some of these
//! blockettes augment basic meta-data 'forgotten' to be included in the data
//! record's fixed header structure, while others add optional meta-data about
//! interesting events that happened during a record's covered timespan.
//!
//! By their basic function and usage, these blockettes may be grouped into the
//! following sections:
//!
//! * **Basic meta-data** blockettes provide additional meta-data applying to the
//!   entire data record. Some of this is quite fundamental information 'forgotten' to
//!   be included in the data record's fixed header specification; other is of
//!   a more optional nature. In either case, it makes sense to have only up to
//!   one of each of these blockettes per data record. (If there are duplicates,
//!   they must not contradict each other.)
//!   - Sample rate blockette (100)
//!   - Data only SEED blockette (1000)
//!   - Data extension blockette (1001)
//!
//! * **Event detection** blockettes provide optional meta-data about events
//!   detected during the timespan covered by the data record.
//!   - Generic event detection blockette (200)
//!   - Murdock event detection blockette (201)
//!   - Log-Z event detection blockette (202)
//!
//! * **Calibration** blockettes provide optional meta-data about calibrations
//!   that were ongoing during the timespan covered by the data record.
//!   - Step calibration blockette (300)
//!   - Sine calibration blockette (310)
//!   - Pseudo-random calibration blockette (320)
//!   - Generic calibration blockette (390)
//!   - Calibration abort blockette (395)
//!
//! * **Beam forming** blockettes describe how a channel's data was beam formed
//!   from other channels; specifically, what delays were used in the process.
//!   - Beam blockette (400)
//!   - Beam delay blockette (405)
//!
//! * **Timing** blockettes contain timing related state-of-health information.
//!   Some digitizers output a separate channel consisting of only these blockettes
//!   to log their clock status.
//!   - Timing blockette (500)
//!
//! * **Opaque** blockettes function as a catch-all to add arbitrary
//!   proprietary data. Some digitizers stream out a separate channel of only these
//!   blockettes to log vendor-specific configuration or state-of-health data.
//!   But opaque blockettes could also be used for any other purpose.
//!   - Variable length opaque blockette (2000)


use super::endianess::Endianess;
use super::Format;


/// Sample Rate Blockette (100).

#[derive(Debug, PartialEq)]
pub struct B0100 {
    pub rate: f64, // actually, just f32? - and that's it!
}

impl B0100 {
    pub fn dump(&self) {
        println!("  Blockette 0100");
        println!("    Actual sample rate: {}", self.rate);
    }
}


/// Data Only SEED Blockette (1000).

#[derive(Debug, PartialEq)]
pub struct B1000 {
    pub format: Format,
    pub endianess: Endianess,
    pub rec_len: u8
}


impl B1000 {
    pub fn dump(&self) {
        println!("  Blockette 1000");
        println!("    Format: {} ({})", self.format.desc(), self.format.code());
        println!("    Endianess: {}", self.endianess.description());
        println!("    Record length: {}^2 = {} bytes", self.rec_len, 1 << self.rec_len);
    }
}


/// Data Extension Blockette (1001).

#[derive(Debug, PartialEq)]
pub struct B1001 {
    pub quality: u8,
    pub us: i8,
    pub frame_count: u8
}


impl B1001 {
    pub fn dump(&self) {
        println!("  Blockette 1001");
        println!("    Clock quality: {}%", self.quality);
        println!("    usec: {}", self.us);
        println!("    Frame count: {}", self.frame_count);
    }
}


/// Binary blockette kind.

#[derive(Clone, Copy, PartialEq)]
pub enum BlktKind {
    /// Sample rate blockette (100)
    B0100,
    /// Generic event detection blockette (200)
    B0200,
    /// Murdock event detection blockette (201)
    B0201,
    /// Log-Z event detection blockette (202, reserved)
    B0202,
    /// Step calibration blockette (300)
    B0300,
    /// Sine calibration blockette (310)
    B0310,
    /// Pseudo-random calibration blockette (320)
    B0320,
    /// Generic calibration blockette (390)
    B0390,
    /// Calibration abort blockette (395)
    B0395,
    /// Beam blockette (400)
    B0400,
    /// Beam delay blockette (405)
    B0405,
    /// Timing blockette (500)
    B0500,
    /// Data only SEED blockette (1000)
    B1000,
    /// Data extension blockette (1001)
    B1001,
    /// Variable length opaque blockette (2000)
    B2000,
    /// Unrecognized blockette (blockette code number)
    Unrecognized(u16),
}


impl BlktKind {
    /// Selects binary blockette kind from given code number.
    pub fn from_code(code: u16) -> BlktKind {
        use self::BlktKind::*;
        match code {
            100 => B0100,
            200 => B0200,
            201 => B0201,
            202 => B0202,
            300 => B0300,
            310 => B0310,
            320 => B0320,
            390 => B0390,
            395 => B0395,
            400 => B0400,
            405 => B0405,
            500 => B0500,
            1000 => B1000,
            1001 => B1001,
            2000 => B2000,
            code => Unrecognized(code)
        }
    }


    /// Returns minimum blockette length in bytes, including header.
    ///
    /// Blockettes of most kinds have a fixed length, in which case that
    /// length is returned. Exceptions are blockettes of kinds 202 and 2000,
    /// as well as any blockettes of unrecognized kind: Variable length
    /// opaque data blockettes (2000) have their full length encoded in
    /// their first payload field, so without further parsing only their
    /// minimum length of 15 bytes can be specified. Nothing at all is
    /// known about the length of any unrecognized blockette, or of any
    /// blockette of kind 202 (which as of SEED v2.4 never got fully
    /// specified), other than that it must be at least 4 bytes to cover
    /// the blockette header.
    pub fn min_len(self) -> u16 {
        use self::BlktKind::*;
        match self {
            B0100 => 12,
            B0200 => 52,
            B0201 => 60,
            //B0202 => 4, // header only, payload undefined as of SEED v2.4
            B0300 | B0310 => 60,
            B0320 => 64,
            B0390 => 28,
            B0395 | B0400 => 16,
            B0405 => 6,
            B0500 => 200,
            B1000 | B1001 => 8,
            B2000 => 15, // minimum size, full size in extended header
            _ => 4, // header only, payload of unknown format and size
        }
    }
}
