use super::super::meta::Format;
use crate::encoding::Encode;


/// Subset of SEED formats for which encoders are implemented.
pub enum WritableFormat {
    /// 32-bit integers
    Int32,
    /// Steim (2) Compression
    Steim2,
}


impl WritableFormat {
    /// Returns general SEED format equivalent of this writeable format.
    pub fn format(&self) -> Format {
        use WritableFormat::*;
        match *self {
            Int32 => Format::Int32,
            Steim2 => Format::Steim2,
        }
    }

    /// Returns the encoder for this writable format.
    pub fn encoder(&self) -> &'static dyn Encode<i32> {
        use WritableFormat::*;
        use crate::encoding::{steim, int};
        // FIXME Int32Encoder2 [why 2???]
        use crate::util::byteorder::Msb;

        static INT32: int::Int32Encoder2<Msb> = int::Int32Encoder2 {
            _byte_order: ::std::marker::PhantomData
        };  // FIXME
        static STEIM2: steim::Steim2Encoder = steim::Steim2Encoder;

        match *self {
            Int32 => &INT32,
            Steim2 => &STEIM2,
        }
    }

    /// Attempts to select a standard SEED format, given a brief textual description.
    ///
    /// This method is intended for selecting an output format according to a parameter
    /// passed in through a command line argument.
    pub fn from_name(name: &str) -> Option<WritableFormat> {
        use WritableFormat::*;
        match name.to_lowercase().trim() {
            //"16" | "i16" | "int16" | "int-16" => WritableFormat::Int16,
            //"24" | "i24" | "int24" | "int-24" => WritableFormat::Int24,
            "32" | "i32" | "int32" | "int-32" => Some(Int32),
            //"float" | "f32" | "float32" | "float-32" => WritableFormat::Float32,
            //"double" | "f64" | "float64" | "float-64" => WritableFormat::Float64,
            //"steim1" | "steim-1" => WritableFormat::Steim1,
            "steim2" | "steim-2" => Some(Steim2),
            _ => None,
        }
    }
}
