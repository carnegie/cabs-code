use crate::encoding::Decode;


/// Standard SEED data encoding format.
///
/// This selection of standard formats and associated identifier codes is in accordance with
/// the list given in the SEED Manual's Blockette 1000 description. Note, that encoders and
/// decoders may be implemented for just a small subset of these formats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Format {
    /// ASCII text
    Log,
    /// 16-bit integers
    Int16,
    /// 24-bit integers
    Int24,
    /// 32-bit integers
    Int32,
    /// IEEE floating point
    Float32,
    /// IEEE double precision floating point
    Float64,
    /// Steim (1) Compression
    Steim1,
    /// Steim (2) Compression
    Steim2,
    /// GEOSCOPE Multiplexed Format 24 bit integers
    Geo24,
    /// GEOSCOPE Multiplexed Format 16 bit gain ranged, 3 bit exponent
    Geo16e3,
    /// GEOSCOPE Multiplexed Format 16 bit gain ranged, 4 bit exponent
    Geo16e4,
    /// US National Network compression
    USNSN,
    /// CDSN 16 bit gain ranged
    CDSN,
    /// Graefenberg 16 bit gain ranged
    Graefenberg,
    /// IPG - Strasbourg 16 bit gain ranged
    IPG,
    /// STEIM (3) Compression
    Steim3,
    /// SRO Format
    SRO,
    /// HGLP Format
    HGLP,
    /// DWWSSN Gain Ranged Format
    DWWSSN,
    /// RSTN 16 bit gain ranged
    RSTN,
    /// Unrecognized format code
    Unrecognized(u8)
}


use crate::encoding::steim::{Steim1Decoder, Steim2Decoder};


impl Format {
    /// Returns whether this is a status format, i.e. not a time-series
    /// format, and hence not requiring any sample rate.
    pub fn is_status_format(&self) -> bool {
        matches!(*self, Self::Log)
    }

    /// Returns whether this is a time-series format, i.e. a format that
    /// requires any stream using it to have a sample rate defined.
    pub fn is_series_format(&self) -> bool {
        !matches!(*self, Self::Log | Self::Unrecognized(_))
    }


    /// Returns a decoder for this format if implemented.
    pub fn decoder(&self) -> Option<&'static dyn Decode> {
        static STEIM1: Steim1Decoder = Steim1Decoder;
        static STEIM2: Steim2Decoder = Steim2Decoder;

        use self::Format::*;
        match *self {
            Steim1 => Some(&STEIM1),
            Steim2 => Some(&STEIM2),
            _ => None
        }
    }


    /// Returns `Format` associated with numeric (blockette 1000) format code.
    pub fn from_code(code: u8) -> Format {
        use self::Format::*;
        match code {
            0 => Log,
            1 => Int16,
            2 => Int24,
            3 => Int32,
            4 => Float32,
            5 => Float64,
            10 => Steim1,
            11 => Steim2,
            12 => Geo24,
            13 => Geo16e3,
            14 => Geo16e4,
            15 => USNSN,
            16 => CDSN,
            17 => Graefenberg,
            18 => IPG,
            19 => Steim3,
            30 => SRO,
            31 => HGLP,
            32 => DWWSSN,
            33 => RSTN,
            _ => Unrecognized(code)
        }
    }


    /// Returns associated numeric (blockette 1000) format code.
    pub fn code(&self) -> u8 {
        use self::Format::*;
        match *self {
            Log => 0,
            Int16 => 1,
            Int24 => 2,
            Int32 => 3,
            Float32 => 4,
            Float64 => 5,
            Steim1 => 10,
            Steim2 => 11,
            Geo24 => 12,
            Geo16e3 => 13,
            Geo16e4 => 14,
            USNSN => 15,
            CDSN => 16,
            Graefenberg => 17,
            IPG => 18,
            Steim3 => 19,
            SRO => 30,
            HGLP => 31,
            DWWSSN => 32,
            RSTN => 33,
            Unrecognized(code) => code
        }
    }


    /// Returns a textual description of this SEED format.
    pub fn desc(&self) -> &'static str {
        use self::Format::*;
        match *self {
            Log => "ASCII text",
            Int16 => "16-bit integer",
            Int24 => "24-bit integer",
            Int32 => "32-bit integer",
            Float32 => "IEEE floating point",
            Float64 => "IEEE double precision floating point",
            Steim1 => "Steim-1 compression",
            Steim2 => "Steim-2 compression",
            Geo24 => "GEOSCOPE Multiplexed Format 24-bit integers",
            Geo16e3 => "GEOSCOPE Multiplexed Format 16-bit gain ranged, 3-bit exponent",
            Geo16e4 => "GEOSCOPE Multiplexed Format 16-bit gain ranged, 4-bit exponent",
            USNSN => "US National Network compression",
            CDSN => "CDSN 16-bit gain ranged",
            Graefenberg => "Graefengerg 16-bit gain ranged",
            IPG => "IPG-Strasbourg 16-bit gain ranged",
            Steim3 => "Steim-3 compression",
            SRO => "SRO",
            HGLP => "HGLP",
            DWWSSN => "DWWSSN gain ranged",
            RSTN => "RSTN 16-bit gain ranged",
            Unrecognized(_) => "Unrecognized format"
        }
    }
}
