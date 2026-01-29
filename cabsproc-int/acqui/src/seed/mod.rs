//! SEED Format Support.
//!
//! This module provides support for the **Standard for the Exchange of Earthquake
//! Data (SEED)** format. It allows building an index of SEED meta-data in-memory, and to use
//! this meta-data to write out time series data to MiniSEED formatted files.
//!
//! ### References
//! * [SEED Reference Manual, SEED Format Version 2.4, Incorporated Research Institutions
//!   for Seismology (IRIS), August, 2012][1]
//!
//! [1]: https://www.fdsn.org/seed_manual/SEEDManual_V2.4.pdf


pub mod reclen;
pub mod meta2;   // FIXME OLD
pub mod base;
pub mod stream;
pub mod writer;
pub mod log;

mod internal;
pub mod volume;

// -----------
//pub mod reader;

pub mod meta;


pub mod error; // for legacy stuff...