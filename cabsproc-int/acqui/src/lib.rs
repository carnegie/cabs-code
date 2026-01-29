//! # Acqui - Core API Documentation
//!
//! Acqui is a library to write geophysical data acquisition software.
//! It is primarily targeted at easing common processing tasks related to
//! seismological field data, such as reformatting, time-correction,
//! and archival. But some components may also be useful for controlling
//! aspects of the data acquisition process itself.
//!
//! This library, and a number of tools based on it, grew out of a rewrite of
//! an earlier software collection named AcquiTools, which was first released
//! in 2010 as a set of command line tools that had been originally developed
//! for in-house processing needs at the Carnegie Institution of Washington.
//! That older software was entirely written in C. Although it served its
//! purpose initially very well, temporary neglect and some sub-optimal design
//! decisions led to a gradual loss of maintainability over the years. This led
//! in early 2016 to the decision to start a rewrite, this time in Rust.
//!
//! ## Libraries
//!
//! Acqui's functionality is split into multiple crates:
//!
//! 1. Core - The core library, simply named acqui. You are currently reading
//!    its documentation. All other Acqui libraries and applications
//!    depend on it.
//! 2. [Seed](/acqui_seed) - Support for reading and writing data in the
//!    FDSN (Mini)SEED format.
//! 3. [Reftek](/acqui_reftek) - Support for reading data from REF TEK data
//!    acquisition systems, specifically RT72A and RT130 series instruments.
//! 4. [Guralp](/acqui_guralp) - Support for reading data from Guralp data
//!    loggers, specifically instruments writing to the GCF format.
//! 5. and lots of others TODO...

pub mod fdsn;
pub mod util;
pub mod seed;
pub mod encoding;
pub mod meta;
