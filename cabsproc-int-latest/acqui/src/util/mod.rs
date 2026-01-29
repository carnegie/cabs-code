//! General purpose utility functionality.
//!
//! Stuff, that might one day be moved to individual crates.

pub mod finite;
pub mod unit;

pub mod strings;
pub mod vectors;

mod readbuf;
pub use self::readbuf::ReadBuf;


mod leapsecs;
pub mod time;
pub mod duration;
pub mod rate;
pub use self::time::Time;
pub use self::rate::Rate;

pub mod crc16_ibm;
pub mod log;
pub mod hexdump;
pub mod bin;

pub mod dir;

mod bufvec;
pub use self::bufvec::{Source, BufVec};


mod error;

pub mod byteorder;
pub use self::byteorder::{ByteOrder, Msb, Lsb};
pub use self::byteorder::Msb as BE;

pub mod get;
pub use self::get::TextDec;
pub mod put;

pub use self::error::DecError;
