//! Carnegie Analog Broadband Seismograph (CABS) data processing library.

#![allow(clippy::cast_precision_loss)]
#![allow(clippy::comparison_chain)]
#![allow(clippy::must_use_candidate)]

pub mod meta;
pub mod wtmseed;
pub mod chunk;
pub mod time;
pub mod interpol;

pub mod integrator;

pub mod input;
pub use self::input::U16Reader;
pub use acqui::util::Source;

pub mod util;
pub use self::util::Interpolate;

pub mod report;